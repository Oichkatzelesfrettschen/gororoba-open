// SPDX-License-Identifier: GPL-2.0-or-later
//
// Separates repository truth from per-host materialization for cited artifacts.

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    io::Write as _,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// User agent the repository's fetch binaries already present, so a recorded
/// retrieval_command reproduces the request that produced the bytes.
pub const RETRIEVAL_USER_AGENT: &str = "gororoba-provenance-fetch/0.1 (research)";

/// Git index membership establishes managed retention. Retention does not
/// establish host materialization or provider availability.
#[derive(Clone, Debug, Default)]
pub struct RetentionSet {
    paths: BTreeSet<String>,
}

impl RetentionSet {
    pub fn from_paths<I, S>(paths: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            paths: paths.into_iter().map(Into::into).collect(),
        }
    }

    /// Reads the git index. A checkout without git, or a path outside a work
    /// tree, yields an empty set, which classifies every artifact as
    /// per-host rather than inventing retention that git cannot confirm.
    pub fn from_git_index(repo_root: &Path) -> Self {
        let output = git_command(repo_root).args(["ls-files", "-z"]).output();
        let Ok(output) = output else {
            return Self::default();
        };
        if !output.status.success() {
            return Self::default();
        }
        let text = String::from_utf8_lossy(&output.stdout);
        Self::from_paths(
            text.split('\0')
                .filter(|entry| !entry.is_empty())
                .map(str::to_owned),
        )
    }

    pub fn contains(&self, repo_relative: &str) -> bool {
        self.paths.contains(&repo_relative.replace('\\', "/"))
    }

    /// Whether the index holds `repo_relative` as a file or holds any file
    /// below it as a directory.
    pub fn contains_tree(&self, repo_relative: &str) -> bool {
        let path = repo_relative.replace('\\', "/");
        let path = path.trim_end_matches('/');
        let below = format!("{path}/");
        self.paths.contains(path)
            || self
                .paths
                .range(below.clone()..)
                .next()
                .is_some_and(|entry| entry.starts_with(&below))
    }

    /// Whether the index holds a proper ancestor of `repo_relative` as an
    /// entry: a file, or the gitlink of a submodule, whose contents this
    /// index does not list.
    pub fn has_entry_above(&self, repo_relative: &str) -> bool {
        repo_relative
            .match_indices('/')
            .any(|(end, _)| self.paths.contains(&repo_relative[..end]))
    }

    pub fn len(&self) -> usize {
        self.paths.len()
    }

    pub fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }
}

/// A git command on `repo_root` that inherited `GIT_` variables cannot
/// redirect to another repository.
fn git_command(repo_root: &Path) -> Command {
    let mut command = Command::new("git");
    for (name, _) in std::env::vars_os() {
        if name.as_encoded_bytes().starts_with(b"GIT_") {
            command.env_remove(name);
        }
    }
    command.arg("-C").arg(repo_root);
    command
}

/// The subset of `paths` that a rule of a tracked `.gitignore` excludes. A path a
/// `!` rule re-admits is absent from the result. Rules from the user's excludes
/// file, from `$GIT_DIR/info/exclude` and from an untracked `.gitignore` do not
/// take part, and while any tracked `.gitignore` differs from its staged bytes
/// the result is empty, since none of them reaches another clone. A root below the top
/// of its work tree yields the empty set: there the rule sources and the
/// index paths are relative to different directories.
///
/// `git check-ignore` reads each path as a pathspec and has no literal mode,
/// so the caller passes no path that begins with `:`.
pub(super) fn ignored_paths(
    repo_root: &Path,
    paths: &[&str],
    retention: &RetentionSet,
) -> Result<BTreeSet<String>> {
    if paths.is_empty() {
        return Ok(BTreeSet::new());
    }
    let prefix = git_command(repo_root)
        .args(["rev-parse", "--show-prefix"])
        .output()
        .context("cannot run git rev-parse")?;
    ensure!(
        prefix.status.success(),
        "git rev-parse failed: {}",
        String::from_utf8_lossy(&prefix.stderr).trim()
    );
    if !prefix.stdout.iter().all(u8::is_ascii_whitespace) {
        return Ok(BTreeSet::new());
    }
    let mut child = git_command(repo_root)
        .args([
            "-c",
            "core.excludesFile=/dev/null",
            // The verdict is the same on a case-folding host.
            "-c",
            "core.ignoreCase=false",
            "check-ignore",
            "-v",
            "-z",
            "--stdin",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("cannot run git check-ignore")?;
    let mut input = Vec::new();
    for path in paths {
        input.extend_from_slice(path.as_bytes());
        input.push(0);
    }
    let mut stdin = child
        .stdin
        .take()
        .context("git check-ignore has no stdin")?;
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let output = child.wait_with_output()?;
    // Exit 1 means that no rule matches any path.
    ensure!(
        matches!(output.status.code(), Some(0 | 1)),
        "git check-ignore failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    ensure!(
        writer.join().is_ok_and(|written| written.is_ok()),
        "git check-ignore input failed"
    );
    // With -v and -z each match is four fields: rule source, line, pattern, path.
    let text = String::from_utf8_lossy(&output.stdout);
    let fields = text.split('\0').collect::<Vec<_>>();
    let matches = fields
        .chunks_exact(4)
        .filter(|record| {
            let source = record[0];
            Path::new(source)
                .file_name()
                .is_some_and(|name| name == ".gitignore")
                && !source.starts_with(':')
                && retention.contains(source)
                && !record[2].starts_with('!')
        })
        .collect::<Vec<_>>();
    if matches.is_empty() {
        return Ok(BTreeSet::new());
    }
    // Any ignore file that differs from its staged bytes, or is gone, can change
    // which rule wins, so then nothing is skipped. `ls-files -m` compares
    // content where the stat data differ and leaves the index unwritten.
    let edited = git_command(repo_root)
        .args(["ls-files", "-m", "-z"])
        .output()
        .context("cannot run git ls-files -m")?;
    ensure!(
        edited.status.success(),
        "git ls-files -m failed: {}",
        String::from_utf8_lossy(&edited.stderr).trim()
    );
    let rules_edited = String::from_utf8_lossy(&edited.stdout)
        .split('\0')
        .any(|path| {
            Path::new(path)
                .file_name()
                .is_some_and(|name| name == ".gitignore")
        });
    if rules_edited {
        return Ok(BTreeSet::new());
    }
    // An assume-unchanged or skip-worktree entry is left out of `ls-files -m`
    // whatever its bytes are. `ls-files -v` tags an ordinary cached entry `H`;
    // an ignore file under any other tag suspends every skip.
    let tagged = git_command(repo_root)
        .args(["ls-files", "-v", "-z"])
        .output()
        .context("cannot run git ls-files -v")?;
    ensure!(
        tagged.status.success(),
        "git ls-files -v failed: {}",
        String::from_utf8_lossy(&tagged.stderr).trim()
    );
    let rules_unverified = String::from_utf8_lossy(&tagged.stdout)
        .split('\0')
        .filter_map(|entry| entry.split_once(' '))
        .any(|(tag, path)| {
            tag != "H"
                && Path::new(path)
                    .file_name()
                    .is_some_and(|name| name == ".gitignore")
        });
    if rules_unverified {
        return Ok(BTreeSet::new());
    }
    Ok(matches.iter().map(|record| record[3].to_owned()).collect())
}

/// Content identity of one file as observed on the host running the export.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileIdentity {
    pub sha256: String,
    pub byte_length: u64,
}

/// Decode the three-field Git LFS v1 representation without treating it as payload bytes.
pub(super) fn lfs_pointer_identity(bytes: &[u8]) -> Result<Option<FileIdentity>> {
    if !bytes.starts_with(b"version https://git-lfs.github.com/spec/") {
        return Ok(None);
    }
    let text = std::str::from_utf8(bytes).context("LFS pointer is not UTF-8")?;
    let mut lines = text.lines();
    ensure!(
        lines.next() == Some("version https://git-lfs.github.com/spec/v1"),
        "unsupported LFS pointer version"
    );
    let sha256 = lines
        .next()
        .and_then(|line| line.strip_prefix("oid sha256:"))
        .context("LFS pointer requires SHA256 object identity")?;
    ensure!(
        sha256.len() == 64
            && sha256
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
        "invalid LFS pointer SHA256"
    );
    let size = lines
        .next()
        .and_then(|line| line.strip_prefix("size "))
        .context("LFS pointer requires object size")?;
    ensure!(
        !size.is_empty() && size.bytes().all(|byte| byte.is_ascii_digit()),
        "invalid LFS pointer size"
    );
    let byte_length = size.parse().context("LFS pointer size exceeds u64")?;
    ensure!(lines.next().is_none(), "unexpected LFS pointer fields");
    Ok(Some(FileIdentity {
        sha256: sha256.to_owned(),
        byte_length,
    }))
}

pub fn file_identity(path: &Path) -> Option<FileIdentity> {
    let bytes = fs::read(path).ok()?;
    if lfs_pointer_identity(&bytes).ok()?.is_some() {
        return None;
    }
    Some(identity_from_bytes(&bytes))
}

pub(super) fn identity_from_bytes(bytes: &[u8]) -> FileIdentity {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut sha256 = String::with_capacity(digest.len() * 2);
    for byte in digest {
        sha256.push_str(&format!("{byte:02x}"));
    }
    FileIdentity {
        sha256,
        byte_length: bytes.len() as u64,
    }
}

/// The command that re-fetches the artifact on a host that lacks it. An empty
/// URL yields an empty command rather than a plausible-looking line, because a
/// fabricated retrieval path is worse than a recorded gap.
pub fn retrieval_command(canonical_url: &str, target_path: &str) -> String {
    let url = canonical_url.trim();
    if url.is_empty() {
        return String::new();
    }
    let target = target_path.trim();
    if target.is_empty() {
        format!("curl -fSL -A '{RETRIEVAL_USER_AGENT}' '{url}'")
    } else {
        format!("curl -fSL -A '{RETRIEVAL_USER_AGENT}' -o '{target}' '{url}'")
    }
}

/// Rows of the gitignored per-host manifest.
#[derive(Clone, Debug)]
pub struct HostMaterializationRow {
    pub artifact_id: String,
    pub key: String,
    pub status: String,
    pub path: String,
    pub present: bool,
    pub sha256: String,
    pub byte_length: u64,
    pub git_tracked: bool,
}

pub fn observe_host_materialization(
    repo_root: &Path,
    retention: &RetentionSet,
    artifact_id: &str,
    key: &str,
    status: &str,
    path: &str,
) -> HostMaterializationRow {
    let absolute: PathBuf = repo_root.join(path);
    let identity = file_identity(&absolute);
    HostMaterializationRow {
        artifact_id: artifact_id.to_string(),
        key: key.to_string(),
        status: status.to_string(),
        path: path.to_string(),
        present: identity.is_some(),
        sha256: identity
            .as_ref()
            .map(|value| value.sha256.clone())
            .unwrap_or_default(),
        byte_length: identity.map(|value| value.byte_length).unwrap_or_default(),
        git_tracked: retention.contains(path),
    }
}

pub fn render_host_materialization(rows: &[HostMaterializationRow], generated_at: &str) -> String {
    let present = rows.iter().filter(|row| row.present).count();
    let tracked = rows.iter().filter(|row| row.git_tracked).count();
    let mut lines = vec![
        "# Per-host materialization manifest. Host state, not repository truth;".to_string(),
        "# gitignored on purpose. Regenerate with: provenance materialize-status".to_string(),
        String::new(),
        "[host_materialization]".to_string(),
        format!("generated_at = \"{generated_at}\""),
        format!("row_count = {}", rows.len()),
        format!("present_count = {present}"),
        format!("absent_count = {}", rows.len() - present),
        format!("git_tracked_count = {tracked}"),
        String::new(),
    ];
    for row in rows {
        lines.push("[[materialized]]".to_string());
        lines.push(format!("artifact_id = \"{}\"", row.artifact_id));
        lines.push(format!("key = \"{}\"", row.key));
        lines.push(format!("status = \"{}\"", row.status));
        lines.push(format!("path = \"{}\"", row.path));
        lines.push(format!("present = {}", row.present));
        lines.push(format!("git_tracked = {}", row.git_tracked));
        lines.push(format!("sha256 = \"{}\"", row.sha256));
        lines.push(format!("byte_length = {}", row.byte_length));
        lines.push(String::new());
    }
    lines.join("\n")
}

pub fn write_host_materialization(path: &Path, text: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| format!("create {}", parent.display()))?;
    }
    fs::write(path, text).with_context(|| format!("write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracked_retention_preserves_missing_host_observations() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let retention = RetentionSet::from_paths(["payload.bin"]);
        assert!(retention.contains("payload.bin"));
        let mut artifact = super::super::UnifiedArtifact {
            local_paths: vec!["payload.bin".into(), "host-only.bin".into()],
            ..Default::default()
        };
        super::super::host_observations::classify_paths_and_mirrors(
            &mut artifact,
            &Default::default(),
            &Default::default(),
            &retention,
        );
        assert_eq!(artifact.downloaded_paths, ["payload.bin"]);
        assert_eq!(artifact.host_only_paths, ["host-only.bin"]);
        let observed = observe_host_materialization(
            fixture.path(),
            &retention,
            "A",
            "key",
            "downloaded",
            "payload.bin",
        );
        assert!(!observed.present);
        assert!(observed.git_tracked);
        assert!(observed.sha256.is_empty());
        fs::write(fixture.path().join("payload.bin"), b"payload")?;
        let observed = observe_host_materialization(
            fixture.path(),
            &retention,
            "A",
            "key",
            "downloaded",
            "payload.bin",
        );
        assert!(observed.present);
        assert!(observed.git_tracked);
        Ok(())
    }

    #[test]
    fn materializable_state_separates_a_tracked_pdf_from_an_absent_one() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();
        fs::create_dir_all(root.join("papers/pdf")).expect("mkdir");
        fs::write(root.join("papers/pdf/tracked.pdf"), b"%PDF-1.4 tracked").expect("write");
        let retention = RetentionSet::from_paths(["papers/pdf/tracked.pdf"]);

        let tracked = observe_host_materialization(
            root,
            &retention,
            "ART-0001",
            "tracked",
            "downloaded",
            "papers/pdf/tracked.pdf",
        );
        assert!(tracked.present);
        assert!(tracked.git_tracked);
        assert_eq!(tracked.byte_length, 16);
        assert_eq!(tracked.sha256.len(), 64);

        let absent = observe_host_materialization(
            root,
            &retention,
            "ART-0002",
            "absent",
            "remotely_materializable",
            "data/external/intake/absent.pdf",
        );
        assert!(!absent.present);
        assert!(!absent.git_tracked);
        assert!(absent.sha256.is_empty());

        let text = render_host_materialization(&[tracked, absent], "2026-09-01");
        let parsed: toml::Value = toml::from_str(&text).expect("manifest parses");
        assert_eq!(
            parsed["host_materialization"]["present_count"].as_integer(),
            Some(1)
        );
        assert_eq!(
            parsed["host_materialization"]["git_tracked_count"].as_integer(),
            Some(1)
        );
    }

    #[test]
    fn retrieval_command_records_a_gap_rather_than_a_plausible_line() {
        assert!(retrieval_command("", "papers/pdf/x.pdf").is_empty());
        let command = retrieval_command("https://arxiv.org/pdf/1306.1646", "papers/pdf/x.pdf");
        assert!(command.contains(RETRIEVAL_USER_AGENT));
        assert!(command.contains("-o 'papers/pdf/x.pdf'"));
    }
}
