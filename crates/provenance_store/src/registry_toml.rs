// SPDX-License-Identifier: GPL-2.0-or-later

//! TOML registries split into open and resolved rows.
//!
//! `<lane>.toml` holds the header, every table beside the row array and the rows
//! that still wait on work. `<lane>_resolved.toml` holds the finished rows and
//! nothing else. A split moves whole row blocks, so a row keeps its bytes.

use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail, ensure};
use toml::{Table, Value};

use super::{registry_tsv::claim_is_resolved, toml_helpers::load_text};

pub(super) struct TomlLane {
    pub(super) file_stem: &'static str,
    array_key: &'static str,
    id_key: &'static str,
    status_key: &'static str,
    is_resolved: fn(&str) -> bool,
}

const LANES: &[TomlLane] = &[
    TomlLane {
        file_stem: "claims_atoms",
        array_key: "atom",
        id_key: "claim_id",
        status_key: "status_detail",
        is_resolved: claim_is_resolved,
    },
    TomlLane {
        file_stem: "claims_tasks",
        array_key: "task",
        id_key: "id",
        status_key: "status_token",
        is_resolved: work_is_finished,
    },
    TomlLane {
        file_stem: "insights",
        array_key: "insight",
        id_key: "id",
        status_key: "status",
        is_resolved: insight_is_settled,
    },
    TomlLane {
        file_stem: "claim_tickets",
        array_key: "ticket",
        id_key: "id",
        status_key: "status_token",
        is_resolved: work_is_finished,
    },
];

/// Any other token, the empty one included, keeps its row in the open file.
fn work_is_finished(status: &str) -> bool {
    matches!(status, "DONE" | "REFUTED")
}

/// An insight without a status stays open beside the open and partial ones.
fn insight_is_settled(status: &str) -> bool {
    matches!(
        status,
        "verified" | "superseded" | "cross-validation-complete"
    )
}

pub(super) fn lane_for(path: &Path) -> Option<&'static TomlLane> {
    if path.extension()? != "toml" {
        return None;
    }
    let stem = path.file_stem()?.to_str()?;
    LANES.iter().find(|lane| lane.file_stem == stem)
}

/// The open file of the pair whose resolved file is `path`.
pub(super) fn open_partner(path: &Path) -> Option<PathBuf> {
    let stem = path.file_stem()?.to_str()?.strip_suffix("_resolved")?;
    let open = path.with_file_name(format!("{stem}.toml"));
    (path.extension()? == "toml" && lane_for(&open).is_some()).then_some(open)
}

/// Both files as one document, rows in id order.
pub(super) fn read_pair(lane: &TomlLane, open: &Path, resolved: &Path) -> Result<String> {
    let mut document = parse(open)?;
    let mut partner = parse(resolved)?;
    let mut rows = take_rows(lane, open, &mut document, false)?;
    rows.extend(take_rows(lane, resolved, &mut partner, true)?);
    if let Some(key) = partner.keys().next() {
        bail!(
            "{} holds {key} beside its {} rows",
            resolved.display(),
            lane.array_key
        );
    }
    rows.sort_by(|a, b| text(a, lane.id_key).cmp(text(b, lane.id_key)));
    let mut seen = BTreeSet::new();
    for row in &rows {
        let id = text(row, lane.id_key);
        ensure!(
            seen.insert(id),
            "{} row {id} appears twice across {} and its resolved file",
            lane.array_key,
            open.display()
        );
    }
    document.insert(
        lane.array_key.to_string(),
        Value::Array(rows.into_iter().map(Value::Table).collect()),
    );
    toml::to_string(&document).with_context(|| format!("render {} as TOML", open.display()))
}

/// Where the comment lines directly above the next row start in `block`. A blank
/// line below a comment leaves it with the row before.
fn trailing_comment(block: &str) -> usize {
    let mut start = block.len();
    let mut offset = block.len();
    for line in block.split_inclusive('\n').rev() {
        offset -= line.len();
        if !line.trim_start().starts_with('#') {
            break;
        }
        start = offset;
    }
    start
}

/// The open and the resolved text of a whole registry.
pub(super) fn split(lane: &TomlLane, registry: &str) -> Result<(String, String)> {
    let marker = format!("[[{}]]", lane.array_key);
    let mut header = String::new();
    let mut blocks: Vec<String> = Vec::new();
    for line in registry.split_inclusive('\n') {
        if line.trim_end() == marker {
            let comment = match blocks.last_mut() {
                Some(previous) => previous.split_off(trailing_comment(previous)),
                // Comments that open the file describe the registry, not its first row.
                None => match trailing_comment(&header) {
                    0 => String::new(),
                    start => header.split_off(start),
                },
            };
            blocks.push(comment);
        }
        blocks.last_mut().unwrap_or(&mut header).push_str(line);
    }
    let head: Table = toml::from_str(&header)
        .with_context(|| format!("parse the text before the first {} row", lane.array_key))?;
    let rows_in_head = match head.get(lane.array_key) {
        None => false,
        // The serializer writes a registry without rows as an empty array.
        Some(Value::Array(rows)) => !rows.is_empty() || !blocks.is_empty(),
        Some(_) => true,
    };
    ensure!(
        !rows_in_head,
        "a {} row starts with a line other than {marker}",
        lane.array_key
    );
    let mut open = vec![header.trim_end()];
    // The leading comments say how the registry is generated or edited, which
    // holds for both files.
    let mut resolved_header: String = header
        .split_inclusive('\n')
        .take_while(|line| line.starts_with('#'))
        .collect();
    resolved_header.push_str(&format!(
        "# Resolved rows of {}.toml; the two files are one registry.",
        lane.file_stem
    ));
    let mut resolved = vec![resolved_header.as_str()];
    let mut seen = BTreeSet::new();
    for block in &blocks {
        let mut parsed: Table =
            toml::from_str(block).with_context(|| format!("parse one {} block", lane.array_key))?;
        let row = match parsed.remove(lane.array_key) {
            Some(Value::Array(mut rows)) if rows.len() == 1 => rows.remove(0),
            _ => bail!("a {} block holds no single row", lane.array_key),
        };
        if let Some(key) = parsed.keys().next() {
            bail!("{key} follows the first {} row", lane.array_key);
        }
        let id = row
            .get(lane.id_key)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        ensure!(
            !id.is_empty(),
            "a {} row has no {}",
            lane.array_key,
            lane.id_key
        );
        if (lane.is_resolved)(status_of(lane, &row)?) {
            resolved.push(block.trim_end());
        } else {
            open.push(block.trim_end());
        }
        ensure!(
            seen.insert(id.clone()),
            "{} row {id} appears twice",
            lane.array_key
        );
    }
    Ok((
        format!("{}\n", open.join("\n\n")),
        format!("{}\n", resolved.join("\n\n")),
    ))
}

fn parse(path: &Path) -> Result<Table> {
    toml::from_str(&load_text(path)?).with_context(|| format!("parse TOML {}", path.display()))
}

fn text<'a>(row: &'a Table, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or("")
}

/// The status that files a row; a row without one stays open.
fn status_of<'a>(lane: &TomlLane, row: &'a Value) -> Result<&'a str> {
    let status = match row.get(lane.status_key) {
        None => "",
        Some(Value::String(status)) => status,
        Some(other) => bail!("{} holds a {}", lane.status_key, other.type_str()),
    };
    ensure!(
        status == status.trim(),
        "{} {status:?} has blank space around it",
        lane.status_key
    );
    Ok(status)
}

fn take_rows(
    lane: &TomlLane,
    path: &Path,
    document: &mut Table,
    resolved: bool,
) -> Result<Vec<Table>> {
    let rows = match document.remove(lane.array_key) {
        None => Vec::new(),
        Some(Value::Array(rows)) => rows,
        Some(other) => bail!(
            "{}: {} holds a {}",
            path.display(),
            lane.array_key,
            other.type_str()
        ),
    };
    rows.into_iter()
        .map(|row| {
            let resolves = status_of(lane, &row)
                .map(lane.is_resolved)
                .with_context(|| format!("{}: a {} row", path.display(), lane.array_key))?;
            let Value::Table(row) = row else {
                bail!(
                    "{}: a {} row is not a table",
                    path.display(),
                    lane.array_key
                );
            };
            let id = text(&row, lane.id_key);
            let status = text(&row, lane.status_key);
            ensure!(
                !id.is_empty(),
                "{}: a {} row has no {}",
                path.display(),
                lane.array_key,
                lane.id_key
            );
            ensure!(
                resolves == resolved,
                "{}: {id} has status {status:?}, which belongs in the other file",
                path.display()
            );
            Ok(row)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{
        super::registry_tsv::{tests::Fixture, *},
        *,
    };

    const TASKS: &str = "# Header.\n[claims_tasks]\ntask_count = 3\n\n[[section]]\nid = \"S\"\n\n\
        [[task]]\nid = \"T-1\"\nstatus_token = \"DONE\"\ntask = '''\nText.\n'''\n\n\
        [[task]]\nid = \"T-2\"\nstatus_token = \"TODO\"\n\n\
        [[task]]\nid = \"T-3\"\nstatus_token = \"REFUTED\"\n";

    #[test]
    fn a_split_moves_whole_blocks_and_reads_back_unchanged() {
        let directory = Fixture::new("toml-split");
        let open = directory.path().join("claims_tasks.toml");
        write_registry_text(&open, TASKS).unwrap();
        let open_text = fs::read_to_string(&open).unwrap();
        let resolved_text =
            fs::read_to_string(directory.path().join("claims_tasks_resolved.toml")).unwrap();
        assert!(open_text.starts_with("# Header.\n[claims_tasks]\n"));
        assert!(open_text.ends_with("[[task]]\nid = \"T-2\"\nstatus_token = \"TODO\"\n"));
        assert!(!open_text.contains("T-1") && !open_text.contains("T-3"));
        assert!(resolved_text.starts_with("# Header.\n# Resolved rows of claims_tasks.toml;"));
        assert!(resolved_text.contains("task = '''\nText.\n'''\n\n[[task]]\nid = \"T-3\""));
        let read: Value = toml::from_str(&read_registry_text(&open).unwrap()).unwrap();
        assert_eq!(read, toml::from_str(TASKS).unwrap());
    }

    #[test]
    fn a_reader_refuses_a_misfiled_row_a_repeated_id_and_a_missing_partner() {
        let directory = Fixture::new("toml-refusal");
        let open = directory.path().join("claims_tasks.toml");
        let resolved = directory.path().join("claims_tasks_resolved.toml");
        write_registry_text(&open, TASKS).unwrap();
        let open_text = fs::read_to_string(&open).unwrap();
        let resolved_text = fs::read_to_string(&resolved).unwrap();
        let refusal = || format!("{:#}", read_registry_text(&open).unwrap_err());

        fs::write(&open, open_text.replace("TODO", "DONE")).unwrap();
        assert!(refusal().contains("belongs in the other file"));
        fs::write(&open, open_text.replace("T-2", "T-1")).unwrap();
        assert!(refusal().contains("T-1 appears twice"));
        fs::write(&open, &open_text).unwrap();
        fs::write(
            &resolved,
            format!("{resolved_text}\n[[section]]\nid = \"X\"\n"),
        )
        .unwrap();
        assert!(refusal().contains("holds section beside its task rows"));
        fs::remove_file(&resolved).unwrap();
        assert!(read_registry_text(&open).is_err());
        assert!(registry_present(&open).is_err());
    }

    #[test]
    fn a_reader_refuses_the_pair_of_a_stopped_write() {
        let directory = Fixture::new("toml-stopped");
        let open = directory.path().join("claims_tasks.toml");
        let resolved = directory.path().join("claims_tasks_resolved.toml");
        write_registry_text(&open, TASKS).unwrap();
        // The first rename took T-2 out of the open file, the second never ran.
        let done = TASKS.replace("TODO", "DONE");
        let (open_text, resolved_text) = split(lane_for(&open).unwrap(), &done).unwrap();
        fs::write(&open, open_text).unwrap();
        fs::write(resolved.with_extension("toml.staged"), resolved_text).unwrap();
        for refusal in [
            read_registry_text(&open).unwrap_err(),
            read_registry_text(&resolved).unwrap_err(),
            registry_present(&open).unwrap_err(),
            registry_present(&resolved).unwrap_err(),
        ] {
            assert!(format!("{refusal:#}").contains("left from a write that stopped"));
        }
        write_registry_text(&open, &done).unwrap();
        assert!(read_registry_text(&open).unwrap().contains("T-2"));
    }

    #[test]
    fn the_resolved_file_reads_only_beside_a_valid_partner() {
        let directory = Fixture::new("toml-partner");
        let open = directory.path().join("claims_tasks.toml");
        let resolved = directory.path().join("claims_tasks_resolved.toml");
        write_registry_text(&open, TASKS).unwrap();
        let text = read_registry_text(&resolved).unwrap();
        assert!(text.contains("T-1") && !text.contains("T-2"));
        fs::remove_file(&open).unwrap();
        assert!(read_registry_text(&resolved).is_err());
    }

    #[test]
    fn a_comment_above_a_row_moves_with_that_row() {
        let lane = lane_for(Path::new("claims_tasks.toml")).unwrap();
        let commented = TASKS.replace(
            "[[task]]\nid = \"T-2\"",
            "# T-2 waits.\n[[task]]\nid = \"T-2\"",
        );
        let (open, resolved) = split(lane, &commented).unwrap();
        assert!(open.contains("\n\n# T-2 waits.\n[[task]]\nid = \"T-2\""));
        assert!(!resolved.contains("waits"));

        let first = TASKS.replacen("[[task]]", "  # T-1 is done.\n[[task]]", 1);
        let (open, resolved) = split(lane, &first).unwrap();
        assert!(resolved.contains("  # T-1 is done.\n[[task]]\nid = \"T-1\""));
        assert!(!open.contains("is done"));

        let after = TASKS.replacen("Text.\n'''\n", "Text.\n'''\n# T-1 closed.\n", 1);
        let (open, resolved) = split(lane, &after).unwrap();
        assert!(resolved.contains("closed") && !open.contains("closed"));
    }

    #[test]
    fn a_split_refuses_a_row_it_cannot_file() {
        let lane = lane_for(Path::new("claims_tasks.toml")).unwrap();
        let refusal = |text: String| format!("{:#}", split(lane, &text).unwrap_err());
        let annotated = TASKS.replacen("[[task]]", "[[task]] # first", 1);
        assert!(refusal(annotated).contains("starts with a line other than"));
        assert!(refusal(TASKS.replace("\"TODO\"", "true")).contains("holds a boolean"));
        assert!(refusal(TASKS.replace("\"DONE\"", "\" DONE\"")).contains("blank space"));
        assert!(refusal(TASKS.replace("Text.", "[[task]]")).contains("parse one task block"));
        assert!(refusal(TASKS.replace("T-3", "T-1")).contains("T-1 appears twice"));
        assert!(refusal(TASKS.replace("id = \"T-3\"\n", "")).contains("has no id"));
    }

    #[test]
    fn a_registry_without_rows_splits_and_reads_back() {
        let directory = Fixture::new("toml-empty");
        let open = directory.path().join("claims_tasks.toml");
        write_registry_text(&open, "task = []\n").unwrap();
        assert_eq!(read_registry_text(&open).unwrap(), "task = []\n");
    }

    #[test]
    fn a_split_refuses_a_table_after_the_rows() {
        let lane = lane_for(Path::new("claims_tasks.toml")).unwrap();
        let error = split(lane, &format!("{TASKS}\n[[section]]\nid = \"X\"\n")).unwrap_err();
        assert!(format!("{error:#}").contains("section follows the first task row"));
    }

    #[test]
    fn an_insight_without_a_verdict_stays_open() {
        for status in ["verified", "superseded", "cross-validation-complete"] {
            assert!(insight_is_settled(status), "{status}");
        }
        for status in ["open", "partial", ""] {
            assert!(!insight_is_settled(status), "{status}");
        }
    }

    #[test]
    fn only_done_and_refuted_work_is_finished() {
        assert!(work_is_finished("DONE") && work_is_finished("REFUTED"));
        for status in ["TODO", "PARTIAL", "BLOCKED", "IN_PROGRESS", "OPEN", ""] {
            assert!(!work_is_finished(status), "{status}");
        }
    }
}
