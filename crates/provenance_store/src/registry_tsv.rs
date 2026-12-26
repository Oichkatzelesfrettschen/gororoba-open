// SPDX-License-Identifier: GPL-2.0-or-later

//! Tab-separated registry files for the claims and lacunae lanes.
//!
//! `<lane>.tsv` holds the rows that still wait on a verdict and
//! `<lane>_resolved.tsv` holds the rows that carry one. Both files are exports,
//! so a row whose status changes moves on the next export. In memory a lane stays
//! the TOML document every consumer already parses; only the files are tabular.
//!
//! Row one is the header. A cell escapes tab, newline, carriage return and
//! backslash as `\t`, `\n`, `\r` and `\\`. An empty cell is an empty text in a
//! column every row carries and an absent field in every other column. Rows come
//! back in id order, and tables beside the row array are not part of a pair.

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail, ensure};
use toml::{Table, Value};

use super::{compat_render::write_text, registry_toml, toml_helpers::load_text};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Text,
    OptionalText,
    /// A JSON array, written unescaped because JSON admits no raw control byte.
    List,
    /// Every field without a column of its own, as one JSON object.
    Detail,
}

struct Lane {
    file_stem: &'static str,
    array_key: &'static str,
    columns: &'static [(&'static str, Cell)],
    is_resolved: fn(&str) -> bool,
}

const CLAIMS: Lane = Lane {
    file_stem: "claims",
    array_key: "claim",
    columns: &[
        ("id", Cell::Text),
        ("status", Cell::Text),
        ("last_verified", Cell::Text),
        ("statement", Cell::Text),
        ("where_stated", Cell::Text),
        ("formal_proof", Cell::OptionalText),
        ("status_note", Cell::OptionalText),
        ("detail", Cell::Detail),
    ],
    is_resolved: claim_is_resolved,
};

const LACUNAE: Lane = Lane {
    file_stem: "lacunae",
    array_key: "lacuna",
    columns: &[
        ("id", Cell::Text),
        ("status", Cell::Text),
        ("priority", Cell::Text),
        ("origin", Cell::Text),
        ("area", Cell::Text),
        ("title", Cell::Text),
        ("description", Cell::Text),
        ("claim_refs", Cell::List),
        ("source_refs", Cell::List),
        ("related_marker_ids", Cell::List),
        ("historical_marker_ids", Cell::List),
    ],
    is_resolved: lacuna_is_resolved,
};

/// A status outside this list keeps its row in the open file, so a new status
/// stays visible until someone decides that it closes a claim.
pub(super) fn claim_is_resolved(status: &str) -> bool {
    matches!(
        status,
        "Verified" | "Established" | "Refuted" | "Superseded"
    ) || status.starts_with("Closed/")
}

fn lacuna_is_resolved(status: &str) -> bool {
    status == "resolved"
}

fn is_tsv(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "tsv")
}

fn lane_for(path: &Path) -> Result<&'static Lane> {
    let stem = path.file_stem().and_then(|stem| stem.to_str());
    [&CLAIMS, &LACUNAE]
        .into_iter()
        .find(|lane| stem == Some(lane.file_stem))
        .with_context(|| {
            format!(
                "{} names no tabular registry lane; expected claims.tsv or lacunae.tsv",
                path.display()
            )
        })
}

fn resolved_path(open: &Path, lane: &Lane) -> PathBuf {
    open.with_file_name(format!("{}_resolved.tsv", lane.file_stem))
}

fn resolved_toml_path(open: &Path, lane: &registry_toml::TomlLane) -> PathBuf {
    open.with_file_name(format!("{}_resolved.toml", lane.file_stem))
}

/// The files a registry path stands for: the open file and its resolved partner
/// for a `.tsv` lane or a split TOML registry, the path itself otherwise.
pub fn registry_paths(path: &Path) -> Result<Vec<PathBuf>> {
    if let Some(lane) = registry_toml::lane_for(path) {
        return Ok(vec![path.to_path_buf(), resolved_toml_path(path, lane)]);
    }
    if !is_tsv(path) {
        return Ok(vec![path.to_path_buf()]);
    }
    Ok(vec![
        path.to_path_buf(),
        resolved_path(path, lane_for(path)?),
    ])
}

fn staged_path(target: &Path) -> PathBuf {
    let mut stage = target.to_path_buf().into_os_string();
    stage.push(".staged");
    PathBuf::from(stage)
}

/// A write that stopped between its two renames leaves a staged file, and a row
/// that changes files may then stand in neither registry file.
fn refuse_stopped_write(files: &[PathBuf]) -> Result<()> {
    if files.len() < 2 {
        return Ok(());
    }
    for target in files {
        let stage = staged_path(target);
        ensure!(
            !stage.exists(),
            "{} is left from a write that stopped, so a row may stand in neither file; restore the \
             registry files from git, delete the staged files and write again",
            stage.display()
        );
    }
    Ok(())
}

/// Whether the registry at `path` is on disk. Half a pair is an error, because a
/// caller that took it for an absent registry would drop the other half's rows.
pub fn registry_present(path: &Path) -> Result<bool> {
    if let Some(open) = registry_toml::open_partner(path) {
        return registry_present(&open);
    }
    let files = registry_paths(path)?;
    refuse_stopped_write(&files)?;
    let (present, missing): (Vec<PathBuf>, Vec<PathBuf>) =
        files.into_iter().partition(|file| file.exists());
    if let (Some(present), Some(missing)) = (present.first(), missing.first()) {
        bail!(
            "{} exists without its partner {}",
            present.display(),
            missing.display()
        );
    }
    Ok(!present.is_empty())
}

/// Reads a registry file as TOML text. A `.tsv` path or a split TOML registry
/// reads the open file and its resolved partner as one document; any other path
/// returns the file's own text, for a resolved TOML file after its pair passed.
pub fn read_registry_text(path: &Path) -> Result<String> {
    if let Some(open) = registry_toml::open_partner(path) {
        read_registry_text(&open)?;
        return load_text(path);
    }
    refuse_stopped_write(&registry_paths(path)?)?;
    if let Some(lane) = registry_toml::lane_for(path) {
        return registry_toml::read_pair(lane, path, &resolved_toml_path(path, lane));
    }
    if !is_tsv(path) {
        return load_text(path);
    }
    let lane = lane_for(path)?;
    let mut rows = parse_rows(lane, path, false)?;
    rows.extend(parse_rows(lane, &resolved_path(path, lane), true)?);
    rows.sort_by(|a, b| row_text(a, "id").cmp(row_text(b, "id")));
    let mut seen = BTreeSet::new();
    for row in &rows {
        let id = row_text(row, "id");
        ensure!(
            seen.insert(id),
            "{} row {id} appears twice across {} and its resolved file",
            lane.array_key,
            path.display()
        );
    }
    let mut document = Table::new();
    document.insert(
        lane.array_key.to_string(),
        Value::Array(rows.into_iter().map(Value::Table).collect()),
    );
    toml::to_string(&document).with_context(|| format!("render {} as TOML", path.display()))
}

/// Writes registry TOML text to `path`, split into the open and resolved files
/// when the path is a `.tsv` lane or a split TOML registry.
///
/// Both files of a pair are written beside their targets first and renamed after
/// that, so a full disk or a refused write leaves the old pair whole. A stop
/// between the two renames leaves a staged file, which every reader refuses.
pub fn write_registry_text(path: &Path, toml_text: &str) -> Result<()> {
    let files = registry_files(path, toml_text)?;
    if let [(target, body)] = files.as_slice() {
        return write_text(target, body);
    }
    let mut staged = Vec::with_capacity(files.len());
    for (target, body) in &files {
        let stage = staged_path(target);
        staged.push((stage, target));
        if let Err(error) = write_text(&staged[staged.len() - 1].0, body) {
            for (stage, _) in &staged {
                let _ = fs::remove_file(stage);
            }
            return Err(error);
        }
    }
    for (stage, target) in staged {
        fs::rename(stage, target).with_context(|| format!("replace {}", target.display()))?;
    }
    Ok(())
}

/// The files `path` stands for, each with the text an export writes.
pub(crate) fn registry_files(path: &Path, toml_text: &str) -> Result<Vec<(PathBuf, String)>> {
    if let Some(lane) = registry_toml::lane_for(path) {
        let (open, resolved) = registry_toml::split(lane, toml_text)?;
        return Ok(vec![
            (path.to_path_buf(), open),
            (resolved_toml_path(path, lane), resolved),
        ]);
    }
    if !is_tsv(path) {
        return Ok(vec![(path.to_path_buf(), toml_text.to_string())]);
    }
    let lane = lane_for(path)?;
    let document: Table = toml::from_str(toml_text)
        .with_context(|| format!("parse the registry text for {}", path.display()))?;
    let rows: &[Value] = match document.get(lane.array_key) {
        None => &[],
        Some(Value::Array(rows)) => rows,
        Some(other) => bail!("{} holds a {}", lane.array_key, other.type_str()),
    };
    let mut open = header_line(lane);
    let mut resolved = open.clone();
    let mut seen = BTreeSet::new();
    for row in rows {
        let row = row
            .as_table()
            .with_context(|| format!("a {} row is not a table", lane.array_key))?;
        let id = row_text(row, "id");
        ensure!(seen.insert(id), "{} row {id} appears twice", lane.array_key);
        let target = if (lane.is_resolved)(row_text(row, "status")) {
            &mut resolved
        } else {
            &mut open
        };
        target.push_str(&render_row(lane, row)?);
    }
    Ok(vec![
        (path.to_path_buf(), open),
        (resolved_path(path, lane), resolved),
    ])
}

fn row_text<'a>(row: &'a Table, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or("")
}

fn header_line(lane: &Lane) -> String {
    let names: Vec<&str> = lane.columns.iter().map(|(name, _)| *name).collect();
    format!("{}\n", names.join("\t"))
}

fn render_row(lane: &Lane, row: &Table) -> Result<String> {
    let id = row_text(row, "id");
    ensure!(!id.is_empty(), "a {} row has no id", lane.array_key);
    let mut rest = row.clone();
    let mut cells = Vec::with_capacity(lane.columns.len());
    for (name, cell) in lane.columns {
        let text = match (cell, rest.remove(*name)) {
            (Cell::Detail, None) if rest.is_empty() => Ok(String::new()),
            (Cell::Detail, None) => canonical_json(&Value::Table(std::mem::take(&mut rest))),
            (_, None) => Ok(String::new()),
            (Cell::Text | Cell::OptionalText, Some(Value::String(value))) => Ok(escape(&value)),
            (Cell::List, Some(value @ Value::Array(_))) => canonical_json(&value),
            (_, Some(value)) => bail!(
                "{} {id}: field {name} holds a {}",
                lane.array_key,
                value.type_str()
            ),
        };
        cells.push(text.with_context(|| format!("render {} {id}", lane.array_key))?);
    }
    if let Some(key) = rest.keys().next() {
        bail!("{} {id}: field {key} has no column", lane.array_key);
    }
    Ok(format!("{}\n", cells.join("\t")))
}

/// JSON with sorted keys. Cargo features can switch the map types of `toml` and
/// `serde_json` to insertion order, and the exported bytes must not follow them.
fn canonical_json(value: &Value) -> Result<String> {
    Ok(match value {
        Value::String(text) => serde_json::to_string(text)?,
        Value::Integer(number) => number.to_string(),
        Value::Float(number) if number.is_finite() => serde_json::to_string(number)?,
        Value::Boolean(flag) => flag.to_string(),
        Value::Array(items) => {
            let items: Vec<String> = items.iter().map(canonical_json).collect::<Result<_>>()?;
            format!("[{}]", items.join(","))
        }
        Value::Table(table) => {
            let mut entries: Vec<(&String, &Value)> = table.iter().collect();
            entries.sort_by_key(|(key, _)| *key);
            let entries: Vec<String> = entries
                .into_iter()
                .map(|(key, value)| {
                    Ok(format!(
                        "{}:{}",
                        serde_json::to_string(key)?,
                        canonical_json(value)?
                    ))
                })
                .collect::<Result<_>>()?;
            format!("{{{}}}", entries.join(","))
        }
        Value::Float(_) | Value::Datetime(_) => {
            bail!("a {} has no JSON form", value.type_str())
        }
    })
}

fn parse_rows(lane: &Lane, path: &Path, resolved: bool) -> Result<Vec<Table>> {
    let text = load_text(path)?;
    let mut lines = text.split_terminator('\n');
    ensure!(
        lines.next() == Some(header_line(lane).trim_end_matches('\n')),
        "{} lacks the {} header",
        path.display(),
        lane.array_key
    );
    let mut rows = Vec::new();
    for (index, line) in lines.enumerate() {
        let row = parse_row(lane, line)
            .with_context(|| format!("{} line {}", path.display(), index + 2))?;
        let status = row_text(&row, "status");
        ensure!(
            (lane.is_resolved)(status) == resolved,
            "{} line {}: {} has status {status:?}, which belongs in the other file",
            path.display(),
            index + 2,
            row_text(&row, "id")
        );
        rows.push(row);
    }
    Ok(rows)
}

fn parse_row(lane: &Lane, line: &str) -> Result<Table> {
    let cells: Vec<&str> = line.split('\t').collect();
    ensure!(
        cells.len() == lane.columns.len(),
        "{} cells where the header names {}",
        cells.len(),
        lane.columns.len()
    );
    let mut row = Table::new();
    for ((name, cell), text) in lane.columns.iter().zip(cells) {
        if text.is_empty() && *cell != Cell::Text {
            continue;
        }
        match cell {
            Cell::Text | Cell::OptionalText => {
                row.insert((*name).to_string(), Value::String(unescape(text)?));
            }
            Cell::List => {
                let value: Value = serde_json::from_str(text)
                    .with_context(|| format!("column {name} is not JSON"))?;
                ensure!(value.is_array(), "column {name} is not a JSON array");
                row.insert((*name).to_string(), value);
            }
            Cell::Detail => {
                let rest: Table = serde_json::from_str(text)
                    .with_context(|| format!("column {name} is not a JSON object"))?;
                for (key, value) in rest {
                    ensure!(
                        !lane.columns.iter().any(|(column, _)| *column == key),
                        "the detail cell repeats column {key}"
                    );
                    row.insert(key, value);
                }
            }
        }
    }
    ensure!(!row_text(&row, "id").is_empty(), "the row has no id");
    Ok(row)
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out
}

fn unescape(cell: &str) -> Result<String> {
    let mut out = String::with_capacity(cell.len());
    let mut chars = cell.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('\\') => out.push('\\'),
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            other => bail!(
                "unknown escape \\{}",
                other.map(String::from).unwrap_or_default()
            ),
        }
    }
    Ok(out)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    const CLAIMS_TOML: &str = r#"
[[claim]]
id = "C-001"
last_verified = "2026-02-06"
statement = "A tab\there, a newline\nthere and a backslash \\ stay."
status = "Verified"
where_stated = "`crates/a.rs`"

[[claim]]
id = "C-002"
last_verified = "2026-02-07"
statement = "Open."
status = "Provisional"
where_stated = "docs"
intervening_map_count = 2
fitted_parameters = [{ branch = "detector", count = 1, names = ["b", "a"] }]

[claim.what_would_verify_refute]
verification_outcomes = ["verify"]
revision_outcomes = []

[[claim]]
id = "C-003"
last_verified = ""
statement = "Closed."
status = "Closed/Toy"
status_note = "note"
where_stated = "docs"
"#;

    pub(crate) struct Fixture(PathBuf);

    impl Fixture {
        pub(crate) fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "gororoba-registry-tsv-{name}-{}",
                std::process::id()
            ));
            std::fs::create_dir(&root).unwrap();
            Self(root)
        }

        pub(crate) fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn ids(path: &Path) -> Vec<String> {
        std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .skip(1)
            .map(|line| line.split('\t').next().unwrap().to_string())
            .collect()
    }

    #[test]
    fn claims_split_by_verdict_and_read_back_unchanged() {
        let directory = Fixture::new("split");
        let open = directory.path().join("claims.tsv");
        let resolved = directory.path().join("claims_resolved.tsv");
        write_registry_text(&open, CLAIMS_TOML).unwrap();
        assert_eq!(ids(&open), ["C-002"]);
        assert_eq!(ids(&resolved), ["C-001", "C-003"]);
        let read: Value = toml::from_str(&read_registry_text(&open).unwrap()).unwrap();
        let expected: Value = toml::from_str(CLAIMS_TOML).unwrap();
        assert_eq!(read, expected);
    }

    #[test]
    fn a_refused_write_leaves_the_old_pair() {
        let directory = Fixture::new("staged");
        let open = directory.path().join("claims.tsv");
        write_registry_text(&open, CLAIMS_TOML).unwrap();
        let before = read_registry_text(&open).unwrap();
        // A directory at the second staging path refuses the second write.
        let blocked = directory.path().join("claims_resolved.tsv.staged");
        std::fs::create_dir(&blocked).unwrap();
        let moved = CLAIMS_TOML.replace("Provisional", "Refuted");
        assert!(write_registry_text(&open, &moved).is_err());
        assert!(!directory.path().join("claims.tsv.staged").exists());
        std::fs::remove_dir(&blocked).unwrap();
        assert_eq!(read_registry_text(&open).unwrap(), before);
        write_registry_text(&open, &moved).unwrap();
        assert!(ids(&open).is_empty());
    }

    #[test]
    fn every_status_outside_the_resolved_set_stays_open() {
        for status in [
            "Verified",
            "Established",
            "Refuted",
            "Superseded",
            "Closed/Obstructed",
        ] {
            assert!(claim_is_resolved(status), "{status}");
        }
        for status in ["Provisional", "Partial", "Theoretical", "Closed", ""] {
            assert!(!claim_is_resolved(status), "{status}");
        }
        assert!(lacuna_is_resolved("resolved") && !lacuna_is_resolved("wont_fix"));
        for status in [
            "open",
            "deferred",
            "partially_resolved",
            "disclosed",
            "active",
        ] {
            assert!(!lacuna_is_resolved(status), "{status}");
        }
    }

    #[test]
    fn a_reader_refuses_a_missing_partner_a_misfiled_row_and_a_repeated_id() {
        let directory = Fixture::new("refusal");
        let open = directory.path().join("claims.tsv");
        let resolved = directory.path().join("claims_resolved.tsv");
        write_registry_text(&open, CLAIMS_TOML).unwrap();
        let open_text = std::fs::read_to_string(&open).unwrap();
        let resolved_text = std::fs::read_to_string(&resolved).unwrap();

        std::fs::write(&open, open_text.replace("Provisional", "Refuted")).unwrap();
        let error = format!("{:#}", read_registry_text(&open).unwrap_err());
        assert!(error.contains("belongs in the other file"), "{error}");

        std::fs::write(&open, open_text.replace("C-002", "C-001")).unwrap();
        let error = format!("{:#}", read_registry_text(&open).unwrap_err());
        assert!(error.contains("C-001 appears twice"), "{error}");

        std::fs::write(&open, &open_text).unwrap();
        std::fs::write(&resolved, resolved_text.replace("C-003\t", "C-003\t\t")).unwrap();
        let error = format!("{:#}", read_registry_text(&open).unwrap_err());
        assert!(
            error.contains("9 cells where the header names 8"),
            "{error}"
        );

        std::fs::remove_file(&resolved).unwrap();
        assert!(read_registry_text(&open).is_err());
        let error = registry_present(&open).unwrap_err().to_string();
        assert!(error.contains("without its partner"), "{error}");
        std::fs::remove_file(&open).unwrap();
        assert!(!registry_present(&open).unwrap());
    }

    #[test]
    fn a_writer_refuses_what_a_pair_cannot_hold() {
        let path = Path::new("lacunae.tsv");
        for (text, expected) in [
            (
                "[[lacuna]]\nid = \"L-1\"\nowner = \"x\"\n",
                "field owner has no column",
            ),
            (
                "[[lacuna]]\nid = \"L-1\"\ntitle = 3\n",
                "field title holds a integer",
            ),
            (
                "[[lacuna]]\nid = \"L-1\"\n[[lacuna]]\nid = \"L-1\"\n",
                "appears twice",
            ),
            ("lacuna = 3\n", "lacuna holds a integer"),
        ] {
            let error = format!("{:#}", registry_files(path, text).unwrap_err());
            assert!(error.contains(expected), "{error}");
        }
    }

    #[test]
    fn other_paths_keep_their_own_text() {
        let directory = Fixture::new("plain");
        let path = directory.path().join("claims.toml");
        write_registry_text(&path, "claim = []\n").unwrap();
        assert_eq!(read_registry_text(&path).unwrap(), "claim = []\n");
        assert!(write_registry_text(&directory.path().join("reviewed.tsv"), "").is_err());
    }
}
