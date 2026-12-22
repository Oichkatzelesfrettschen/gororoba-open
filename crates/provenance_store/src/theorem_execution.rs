//! Source-bound kernel evidence and non-destructive proof inventory synchronization.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path, PathBuf},
};

use anyhow::{Context, Result, bail, ensure};
use chrono::DateTime;
use repo_root::ProofTree;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use text_policy::ensure_clean_text;

use crate::{ProvenanceStore, TheoremLinkState, sha256_hex, theorem_link_correction::read_state};

#[path = "theorem_replay.rs"]
mod replay;

pub const SOURCE_ONLY: &str = "source_only";
pub const KERNEL_CHECKED: &str = "kernel_checked";

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ProofFileDigest {
    pub path: String,
    pub sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ProofDeclarationEvidence {
    pub name: String,
    pub statement: String,
    pub assumptions: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TheoremKernelWitness {
    pub schema_version: u32,
    pub stable_id: String,
    pub proof_path: String,
    pub project_sha256: String,
    pub sources: Vec<ProofFileDigest>,
    pub compile_log: ProofFileDigest,
    pub kernel_log: ProofFileDigest,
    pub assumption_log: ProofFileDigest,
    pub proof_object: ProofFileDigest,
    pub compile_command: String,
    pub kernel_command: String,
    pub toolchain: String,
    pub compile_exit_code: i32,
    pub kernel_exit_code: i32,
    pub warning_policy: String,
    pub declarations: Vec<ProofDeclarationEvidence>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TheoremKernelEvidenceSpec {
    pub evidence_key: String,
    pub actor: String,
    pub reason: String,
    pub applied_at: String,
    pub expected_kernel_result_sha256: String,
    pub expected_status: String,
    pub witness: TheoremKernelWitness,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TheoremInventorySyncSpec {
    pub sync_key: String,
    pub actor: String,
    pub reason: String,
    pub applied_at: String,
    pub project_sha256: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct TheoremEvidenceMutationResult {
    pub event_key: String,
    pub theorem_count: usize,
    pub source_only_count: usize,
    pub kernel_checked_count: usize,
    pub exact_replay: bool,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct KernelEvidenceEnvelope {
    schema_version: u32,
    specification: TheoremKernelEvidenceSpec,
    raw_spec: String,
    before: TheoremLinkState,
    after: TheoremLinkState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    execution_replay: Option<replay::KernelReplayEvidence>,
}

fn text(value: &str, label: &str) -> Result<()> {
    ensure!(!value.trim().is_empty(), "{label} must not be empty");
    ensure_clean_text(value, label)?;
    Ok(())
}

fn ascii_text(value: &str, label: &str) -> Result<()> {
    ensure!(
        !value.trim().is_empty() && value.is_ascii(),
        "{label} must be nonempty ASCII"
    );
    Ok(())
}

fn digest(value: &str, label: &str) -> Result<()> {
    ensure!(
        value.len() == 64
            && value
                .bytes()
                .all(|character| character.is_ascii_digit() || (b'a'..=b'f').contains(&character)),
        "{label} must be a lowercase SHA-256 digest"
    );
    Ok(())
}

fn metadata(key: &str, actor: &str, reason: &str, applied_at: &str) -> Result<()> {
    ascii_text(key, "event key")?;
    for (value, label) in [(actor, "actor"), (reason, "reason")] {
        text(value, label)?;
    }
    DateTime::parse_from_rfc3339(applied_at).context("applied_at must be RFC3339")?;
    Ok(())
}

pub fn parse_theorem_kernel_evidence_spec(raw: &str) -> Result<TheoremKernelEvidenceSpec> {
    let specification: TheoremKernelEvidenceSpec =
        toml::from_str(raw).context("parse theorem kernel evidence specification")?;
    metadata(
        &specification.evidence_key,
        &specification.actor,
        &specification.reason,
        &specification.applied_at,
    )?;
    digest(
        &specification.expected_kernel_result_sha256,
        "expected kernel result",
    )?;
    ensure!(
        matches!(
            specification.expected_status.as_str(),
            SOURCE_ONLY | KERNEL_CHECKED
        ),
        "unsupported expected theorem status"
    );
    Ok(specification)
}

pub fn parse_theorem_inventory_sync_spec(raw: &str) -> Result<TheoremInventorySyncSpec> {
    let specification: TheoremInventorySyncSpec =
        toml::from_str(raw).context("parse theorem inventory synchronization specification")?;
    metadata(
        &specification.sync_key,
        &specification.actor,
        &specification.reason,
        &specification.applied_at,
    )?;
    digest(&specification.project_sha256, "proof project")?;
    Ok(specification)
}

pub(crate) fn file_sha256(path: &Path) -> Result<String> {
    let contents =
        fs::read(path).with_context(|| format!("read evidence input {}", path.display()))?;
    Ok(Sha256::digest(contents)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// Where the paths recorded in a witness resolve. A `proofs/` locator names a
/// file of the proof tree, which gororoba-math holds; every other recorded path
/// names a file of this repository, such as a retained log or proof object.
/// Each file is checked against the directory that holds it, so a locator
/// cannot reach out of its own repository.
#[derive(Clone, Copy)]
pub(crate) struct EvidenceRoots<'a> {
    pub(crate) repository: &'a Path,
    pub(crate) tree: &'a ProofTree,
}

impl<'a> EvidenceRoots<'a> {
    pub(crate) fn new(repository: &'a Path, tree: &'a ProofTree) -> Self {
        Self { repository, tree }
    }

    /// The directory that holds a recorded path, and the path below it.
    fn split<'path>(&self, recorded: &'path str) -> (&'a Path, &'path str) {
        match repo_root::proof_tree::recorded_relative(recorded) {
            Some(inside) => (self.tree.root(), inside),
            None => (self.repository, recorded),
        }
    }

    /// Location of a recorded path, refused when it leaves its directory.
    pub(crate) fn locate(&self, recorded: &str) -> Result<PathBuf> {
        Ok(self.tree.resolve(self.repository, recorded)?)
    }

    /// Whether the file of a recorded path exists; an escaping path is an error.
    pub(crate) fn exists(&self, recorded: &str) -> Result<bool> {
        Ok(self.tree.exists(self.repository, recorded)?)
    }

    /// Whether a recorded path names a regular file; an escaping path is an error.
    pub(crate) fn is_file(&self, recorded: &str) -> Result<bool> {
        Ok(self.tree.is_file(self.repository, recorded)?)
    }
}

fn local_file(roots: EvidenceRoots<'_>, relative: &str) -> Result<PathBuf> {
    ascii_text(relative, "evidence path")?;
    let (root, inside) = roots.split(relative);
    ensure!(
        Path::new(inside)
            .components()
            .all(|part| matches!(part, Component::Normal(_))),
        "evidence path must be repository-relative: {relative}"
    );
    let mut candidate = root.to_path_buf();
    for component in Path::new(inside).components() {
        candidate.push(component.as_os_str());
        ensure!(
            !fs::symlink_metadata(&candidate)?.file_type().is_symlink(),
            "evidence path contains a symbolic link: {relative}"
        );
    }
    ensure!(
        fs::symlink_metadata(&candidate)?.file_type().is_file(),
        "evidence input must be a regular file: {relative}"
    );
    let canonical = candidate.canonicalize()?;
    ensure!(
        canonical.starts_with(root.canonicalize()?),
        "evidence input escapes the repository: {relative}"
    );
    Ok(candidate)
}

fn verify_file(roots: EvidenceRoots<'_>, evidence: &ProofFileDigest) -> Result<PathBuf> {
    digest(&evidence.sha256, "evidence SHA-256")?;
    let path = local_file(roots, &evidence.path)?;
    ensure!(
        file_sha256(&path)? == evidence.sha256,
        "evidence digest changed: {}",
        evidence.path
    );
    Ok(path)
}

fn source_commands(source: &str) -> Result<Vec<String>> {
    let characters = source.chars().collect::<Vec<_>>();
    let mut cursor = 0;
    let mut depth = 0;
    let mut quoted = false;
    let mut visible = String::new();
    let mut commands = Vec::new();
    while cursor < characters.len() {
        let character = characters[cursor];
        let next = characters.get(cursor + 1).copied();
        if !quoted && character == '(' && next == Some('*') {
            depth += 1;
            cursor += 2;
            continue;
        }
        if depth > 0 && character == '*' && next == Some(')') {
            depth -= 1;
            cursor += 2;
            visible.push(' ');
            continue;
        }
        if depth == 0 {
            if character == '"' {
                quoted = !quoted;
                visible.push(character);
            } else if !quoted
                && character == '.'
                && next.is_none_or(|next| next.is_whitespace() || next == '(')
            {
                if !visible.trim().is_empty() {
                    commands.push(visible.trim().to_owned());
                }
                visible.clear();
            } else {
                visible.push(character);
            }
        }
        cursor += 1;
    }
    ensure!(
        depth == 0 && !quoted,
        "proof source has an unterminated comment or string"
    );
    if !visible.trim().is_empty() {
        commands.push(visible.trim().to_owned());
    }
    Ok(commands)
}

fn has_top_level_mutual_declaration(command: &str) -> bool {
    let mut delimiter_depth = 0usize;
    let mut match_depth = 0usize;
    let mut quoted = false;
    let mut token = String::new();
    let inspect = |token: &str, delimiter_depth: usize, match_depth: &mut usize| {
        match token {
            "match" => *match_depth += 1,
            "end" => *match_depth = match_depth.saturating_sub(1),
            "with" if delimiter_depth == 0 && *match_depth == 0 => return true,
            _ => {}
        }
        false
    };
    for character in command.chars() {
        if !quoted && (character.is_alphanumeric() || matches!(character, '_' | '\'')) {
            token.push(character);
            continue;
        }
        if inspect(&token, delimiter_depth, &mut match_depth) {
            return true;
        }
        token.clear();
        if character == '"' {
            quoted = !quoted;
        } else if !quoted {
            match character {
                '(' | '[' | '{' => delimiter_depth += 1,
                ')' | ']' | '}' => delimiter_depth = delimiter_depth.saturating_sub(1),
                _ => {}
            }
        }
    }
    inspect(&token, delimiter_depth, &mut match_depth)
}

fn source_declarations(source: &str) -> Result<BTreeMap<String, String>> {
    let mut declarations = BTreeMap::new();
    for command in source_commands(source)? {
        let words = command.split_whitespace().collect::<Vec<_>>();
        // Anonymous hierarchy factories remain compiled and kernel-checked context;
        // their underscore source name cannot identify an assumption query.
        if words.starts_with(&["HB.instance", "Definition", "_", ":="]) {
            continue;
        }
        let position = usize::from(matches!(
            words.first(),
            Some(&"Local" | &"Global" | &"Polymorphic" | &"Monomorphic")
        ));
        let supported = |keyword: &str| {
            matches!(
                keyword,
                "Theorem"
                    | "Lemma"
                    | "Corollary"
                    | "Fact"
                    | "Proposition"
                    | "Definition"
                    | "Example"
            )
        };
        // Type, recursive and assumption declarations remain compiler/checker
        // context; the named assumption-report denominator has seven forms.
        let context = |keyword: &str| {
            matches!(
                keyword,
                "Axiom"
                    | "Axioms"
                    | "Parameter"
                    | "Parameters"
                    | "Variable"
                    | "Variables"
                    | "Hypothesis"
                    | "Hypotheses"
                    | "Context"
                    | "Inductive"
                    | "CoInductive"
                    | "Variant"
                    | "Record"
                    | "Structure"
                    | "Class"
                    | "Fixpoint"
                    | "CoFixpoint"
            )
        };
        let header = words.get(position).copied().unwrap_or_default();
        let mut source_words = command
            .split('"')
            .step_by(2)
            .flat_map(str::split_whitespace);
        if !supported(header) && !context(header) {
            ensure!(
                !command
                    .split('"')
                    .step_by(2)
                    .any(|fragment| fragment.contains("#["))
                    && !source_words.any(|word| {
                        supported(word)
                            || context(word)
                            || matches!(
                                word,
                                "Remark"
                                    | "Let"
                                    | "Instance"
                                    | "Goal"
                                    | "Program"
                                    | "Equations"
                                    | "Function"
                                    | "Scheme"
                                    | "Obligation"
                                    | "Obligations"
                            )
                    }),
                "unsupported proof declaration form or prefix: {command}"
            );
            continue;
        }
        if context(header) {
            continue;
        }
        ensure!(
            !has_top_level_mutual_declaration(&command),
            "unsupported mutual proof declaration form: {command}"
        );
        let name = words
            .get(position + 1)
            .context("supported proof declaration lacks a name")?
            .trim_end_matches(':');
        let mut characters = name.chars();
        ensure!(
            characters.next().is_some_and(|character| character.is_alphabetic() || character == '_')
                && characters.all(|character| character.is_alphanumeric() || matches!(character, '_' | '\'')),
            "unsupported proof declaration name syntax: {command}"
        );
        ensure!(
            declarations
                .insert(name.to_owned(), words.join(" "))
                .is_none(),
            "proof source repeats declaration name {name}"
        );
    }
    Ok(declarations)
}

fn labeled_assumption_reports(log: &str) -> Result<BTreeMap<String, &str>> {
    let mut reports = BTreeMap::new();
    for block in log.split("Declaration:").skip(1) {
        let (name, contents) = block
            .split_once('\n')
            .context("assumption log has an incomplete declaration label")?;
        let name = name.trim();
        ascii_text(name, "assumption-log declaration label")?;
        ensure!(
            name.split_whitespace().count() == 1,
            "assumption log has an invalid declaration label {name}"
        );
        ensure!(
            reports.insert(name.to_owned(), contents).is_none(),
            "assumption log repeats declaration label {name}"
        );
    }
    Ok(reports)
}

pub(crate) fn refuse_theorem_identity_history_loss(connection: &Connection) -> Result<()> {
    let exists: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='theorem_identity_events')",
        [],
        |row| row.get(0),
    )?;
    if exists {
        let count: i64 =
            connection.query_row("SELECT count(*) FROM theorem_identity_events", [], |row| {
                row.get(0)
            })?;
        ensure!(
            count == 0,
            "refusing destructive import: {count} theorem identity events require preserving the canonical database; compatibility imports cannot restore theorem history"
        );
    }
    Ok(())
}

fn validate_execution_commands(witness: &TheoremKernelWitness) -> Result<()> {
    let compiler = witness
        .compile_command
        .split_whitespace()
        .collect::<Vec<_>>();
    let checker = witness
        .kernel_command
        .split_whitespace()
        .collect::<Vec<_>>();
    let tool_name = |token: &str| {
        Path::new(token)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_owned()
    };
    ensure!(
        compiler.iter().any(|token| tool_name(token) == "coqc")
            || compiler
                .windows(2)
                .any(|pair| tool_name(pair[0]) == "rocq" && pair[1] == "compile"),
        "compiler command must name rocq compile or coqc"
    );
    ensure!(
        checker
            .iter()
            .any(|token| matches!(tool_name(token).as_str(), "rocqchk" | "coqchk"))
            || checker
                .windows(2)
                .any(|pair| tool_name(pair[0]) == "rocq" && pair[1] == "check"),
        "kernel command must name rocq check, rocqchk, or coqchk"
    );
    ensure!(
        !compiler.iter().chain(&checker).any(|token| matches!(
            *token,
            "-vos" | "-vok" | "-vio" | "-quick" | "-admit" | "-norec"
        )),
        "kernel evidence rejects abbreviated compilation or admitted dependencies"
    );
    let source = witness
        .proof_path
        .strip_prefix("proofs/")
        .context("proof locator must start with proofs/")?;
    ensure!(
        compiler
            .iter()
            .any(|token| *token == source || *token == witness.proof_path),
        "compiler command must name the witnessed source"
    );
    let module = source
        .strip_suffix(".v")
        .context("proof locator must end with .v")?
        .split_once('/')
        .context("proof locator lacks source root")?;
    let namespace = if module.0 == "theories" {
        "OpenGororoba"
    } else {
        "OpenGororobaVerified"
    };
    let logical_module = format!("{namespace}.{}", module.1.replace('/', "."));
    ensure!(
        checker.contains(&logical_module.as_str()),
        "kernel command must name {logical_module}"
    );
    if let Some(policy) = match witness.warning_policy.as_str() {
        "fatal_all" => Some("+all"),
        "fatal_default" => Some("+default"),
        _ => None,
    } {
        ensure!(
            compiler.windows(2).any(|pair| pair == ["-w", policy])
                && compiler
                    .windows(2)
                    .filter(|pair| pair[0] == "-w")
                    .all(|pair| pair[1] == policy)
                && compiler.last() != Some(&"-w"),
            "compiler command disagrees with the fatal warning policy"
        );
    }
    Ok(())
}

fn validate_assumption_report(report: &str, assumptions: &[String]) -> Result<()> {
    let mut expected = BTreeSet::new();
    for assumption in assumptions {
        ascii_text(assumption, "declared assumption")?;
        ensure!(
            expected.insert(assumption.as_str()),
            "duplicate declared assumption: {assumption}"
        );
    }
    let mut observed = BTreeSet::new();
    let mut assumption_section = false;
    let mut closed = false;
    for original in report.lines() {
        let line = original
            .strip_prefix("Rocq < ")
            .or_else(|| original.strip_prefix("Coq < "))
            .unwrap_or(original);
        let trimmed = line.trim();
        if trimmed == "Axioms:" || trimmed == "Section Variables:" {
            ensure!(
                !closed,
                "assumption log combines a closed context with assumptions"
            );
            assumption_section = true;
        } else if trimmed == "Closed under the global context" {
            ensure!(
                !assumption_section,
                "assumption log combines assumptions with a closed context"
            );
            closed = true;
        } else if assumption_section
            && !line.starts_with(char::is_whitespace)
            && let Some((name, _)) = line.split_once(':')
        {
            let name = name.trim();
            ascii_text(name, "reported assumption")?;
            ensure!(
                name.split_whitespace().count() == 1,
                "invalid assumption report header: {name}"
            );
            ensure!(
                observed.insert(name),
                "duplicate reported assumption: {name}"
            );
        }
    }
    ensure!(
        expected == observed,
        "declared assumptions differ from the complete assumption report: expected {expected:?}, observed {observed:?}"
    );
    ensure!(
        if expected.is_empty() {
            closed && !assumption_section
        } else {
            assumption_section && !closed
        },
        "assumption log lacks a complete declaration-specific context result"
    );
    Ok(())
}

fn project_dependencies(
    roots: EvidenceRoots<'_>,
    proof_path: &str,
    modules: &BTreeMap<String, String>,
    visited: &mut BTreeSet<String>,
    ordered: &mut Vec<String>,
) -> Result<()> {
    if !visited.insert(proof_path.to_owned()) {
        return Ok(());
    }
    let source = fs::read_to_string(local_file(roots, proof_path)?)?;
    for command in source_commands(&source)? {
        let words = command.split_whitespace().collect::<Vec<_>>();
        if words.first() == Some(&"Load") {
            bail!("kernel witness rejects dynamic Load dependencies in {proof_path}");
        }
        let (namespace, require_position) =
            if words.first() == Some(&"From") && words.get(2) == Some(&"Require") {
                let namespace = words.get(1).copied().unwrap_or_default();
                if !["OpenGororoba", "OpenGororobaVerified"]
                    .iter()
                    .any(|root| namespace == *root || namespace.starts_with(&format!("{root}.")))
                {
                    continue;
                }
                (Some(namespace), 2)
            } else if words.first() == Some(&"Require") {
                (None, 0)
            } else {
                continue;
            };
        let first_module = if matches!(words.get(require_position + 1), Some(&"Import" | &"Export"))
        {
            require_position + 2
        } else {
            require_position + 1
        };
        for name in words.iter().skip(first_module) {
            let logical = if let Some(namespace) = namespace {
                format!("{namespace}.{name}")
            } else if name.starts_with("OpenGororoba.") || name.starts_with("OpenGororobaVerified.")
            {
                (*name).to_owned()
            } else {
                let matches = modules
                    .keys()
                    .filter(|logical| logical.rsplit('.').next() == Some(*name))
                    .collect::<Vec<_>>();
                ensure!(
                    matches.len() <= 1,
                    "ambiguous unqualified project import: {name}"
                );
                if let Some(logical) = matches.first() {
                    (*logical).clone()
                } else {
                    continue;
                }
            };
            let dependency = modules
                .get(&logical)
                .with_context(|| format!("project import is unlisted: {logical}"))?;
            project_dependencies(roots, dependency, modules, visited, ordered)?;
        }
    }
    ordered.push(proof_path.to_owned());
    Ok(())
}

pub(crate) fn validate_kernel_witness(
    roots: EvidenceRoots<'_>,
    witness: &TheoremKernelWitness,
    current_project: bool,
) -> Result<()> {
    ensure!(
        witness.schema_version == 1,
        "unsupported theorem kernel witness schema"
    );
    ascii_text(&witness.stable_id, "stable theorem identity")?;
    ensure!(
        witness.stable_id.starts_with("THM-"),
        "invalid stable theorem identity"
    );
    ensure!(
        witness.compile_exit_code == 0 && witness.kernel_exit_code == 0,
        "kernel promotion requires successful compiler and checker execution"
    );
    for (value, label) in [
        (&witness.compile_command, "compiler command"),
        (&witness.kernel_command, "kernel command"),
        (&witness.toolchain, "toolchain"),
    ] {
        ascii_text(value, label)?;
    }
    ensure!(
        matches!(
            witness.warning_policy.as_str(),
            "fatal_all" | "fatal_default" | "default_severity"
        ),
        "unsupported witness warning policy"
    );
    validate_execution_commands(witness)?;
    digest(&witness.project_sha256, "recorded proof project")?;
    if current_project {
        ensure!(
            file_sha256(&roots.tree.project_file())? == witness.project_sha256,
            "proof project prestate changed"
        );
    }
    let inventory = super::proof_inventory::load_proof_inventory(roots.tree)?;
    let mut modules = BTreeMap::new();
    for entry in &inventory.source_entries {
        let relative = entry
            .path
            .as_str()
            .strip_prefix("proofs/")
            .context("invalid proof inventory root")?;
        let (source_root, name) = relative
            .split_once('/')
            .context("invalid proof source root")?;
        let namespace = if source_root == "theories" {
            "OpenGororoba"
        } else {
            "OpenGororobaVerified"
        };
        modules.insert(
            format!(
                "{namespace}.{}",
                name.trim_end_matches(".v").replace('/', ".")
            ),
            entry.path.to_string(),
        );
    }
    ensure!(
        inventory
            .source_entries
            .iter()
            .any(|entry| entry.path.as_str() == witness.proof_path),
        "kernel witness proof is outside the active source inventory"
    );
    let mut required = BTreeSet::new();
    project_dependencies(
        roots,
        &witness.proof_path,
        &modules,
        &mut required,
        &mut Vec::new(),
    )?;
    let mut observed = BTreeSet::new();
    for input in &witness.sources {
        ensure!(
            observed.insert(input.path.clone()),
            "duplicate kernel witness source: {}",
            input.path
        );
        ensure!(
            required.contains(&input.path),
            "kernel witness contains an unrelated source: {}",
            input.path
        );
        verify_file(roots, input)?;
    }
    ensure!(
        required == observed,
        "kernel witness must bind the complete project dependency closure; required {required:?}; observed {observed:?}"
    );
    let compile_log = verify_file(roots, &witness.compile_log)?;
    let kernel_log = verify_file(roots, &witness.kernel_log)?;
    let assumption_log = verify_file(roots, &witness.assumption_log)?;
    let proof_object = verify_file(roots, &witness.proof_object)?;
    let output_paths = [
        &witness.compile_log.path,
        &witness.kernel_log.path,
        &witness.assumption_log.path,
        &witness.proof_object.path,
    ];
    ensure!(
        output_paths.into_iter().collect::<BTreeSet<_>>().len() == 4,
        "kernel witness output roles require distinct files"
    );
    ensure!(
        witness.proof_object.path.ends_with(".vo"),
        "kernel witness requires a retained proof object"
    );
    let source_name = Path::new(&witness.proof_path)
        .file_stem()
        .context("proof locator lacks a source stem")?;
    ensure!(
        Path::new(&witness.proof_object.path).file_stem() == Some(source_name),
        "retained proof object must name the witnessed source"
    );
    ensure!(
        fs::read(proof_object)?.starts_with(b"Coq!"),
        "kernel witness proof object lacks the Rocq object header"
    );
    for log in [&compile_log, &kernel_log, &assumption_log] {
        let contents = fs::read_to_string(log)?;
        ensure!(
            !contents.lines().any(
                |line| line.trim_start().starts_with("Error:") || line.contains("Fatal Error:")
            ),
            "kernel witness log contains an execution error"
        );
        if witness.warning_policy == "fatal_all" {
            ensure!(
                !contents
                    .lines()
                    .any(|line| line.trim_start().starts_with("Warning:")),
                "strict kernel witness log contains a warning"
            );
        }
    }
    ensure!(
        fs::read_to_string(kernel_log)?.contains("CONTEXT SUMMARY"),
        "kernel checker log lacks its context summary"
    );
    let declarations =
        source_declarations(&fs::read_to_string(roots.locate(&witness.proof_path)?)?)?;
    ensure!(
        !witness.declarations.is_empty(),
        "kernel witness needs declaration-specific scope and assumptions"
    );
    let assumptions = fs::read_to_string(assumption_log)?;
    let reports = labeled_assumption_reports(&assumptions)?;
    let mut names = BTreeSet::new();
    for declaration in &witness.declarations {
        ascii_text(&declaration.name, "declaration name")?;
        text(&declaration.statement, "declaration statement")?;
        ensure!(
            names.insert(declaration.name.clone()),
            "kernel witness repeats declaration {}",
            declaration.name
        );
    }
    let source_names = declarations.keys().cloned().collect::<BTreeSet<_>>();
    let report_names = reports.keys().cloned().collect::<BTreeSet<_>>();
    ensure!(
        source_names == names,
        "kernel witness declaration names differ from the complete recognized source set: source {source_names:?}; witness {names:?}"
    );
    ensure!(
        source_names == report_names,
        "assumption-log declaration names differ from the complete recognized source set: source {source_names:?}; log {report_names:?}"
    );
    for declaration in &witness.declarations {
        ensure!(
            declarations.get(&declaration.name)
                == Some(
                    &declaration
                        .statement
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                ),
            "kernel witness declaration statement differs from its source: {}",
            declaration.name
        );
        validate_assumption_report(reports[&declaration.name], &declaration.assumptions)?;
    }
    Ok(())
}

pub(crate) fn kernel_witness_matches(
    connection: &Connection,
    roots: EvidenceRoots<'_>,
    stable_id: &str,
    proof_path: &camino::Utf8Path,
) -> Result<bool> {
    let receipt: Option<(String, String)> = connection
        .query_row(
            "SELECT event.reason, event.spec_sha256 FROM theorem_identity_events event
         WHERE substr(event.binding_key,1,16) = 'kernel-evidence:'
           AND EXISTS (SELECT 1 FROM json_each(event.theorem_ids_json) WHERE value = ?1)
         ORDER BY event.id DESC LIMIT 1",
            [stable_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((raw, spec_sha256)) = receipt else {
        return Ok(false);
    };
    let envelope: KernelEvidenceEnvelope =
        serde_json::from_str(&raw).context("parse retained kernel evidence event")?;
    ensure!(
        matches!(envelope.schema_version, 1 | 2) && sha256_hex(&envelope.raw_spec) == spec_sha256,
        "kernel evidence event envelope changed"
    );
    let specification = parse_theorem_kernel_evidence_spec(&envelope.raw_spec)?;
    ensure!(
        serde_json::to_value(&specification)? == serde_json::to_value(&envelope.specification)?,
        "kernel evidence event specification differs from its retained input"
    );
    let witness = &envelope.specification.witness;
    if witness.stable_id != stable_id || witness.proof_path != proof_path.as_str() {
        return Ok(false);
    }
    if envelope.schema_version == 1 {
        return Ok(false);
    }
    let Some(execution) = &envelope.execution_replay else {
        return Ok(false);
    };
    Ok(
        execution.validate(witness).is_ok()
            && validate_kernel_witness(roots, witness, true).is_ok(),
    )
}

impl ProvenanceStore {
    /// Admit the replay evidence that the gororoba-math producer wrote for the
    /// exact source closure and promote the theorem. A first recording of an
    /// event key needs `evidence`, the producer's evidence file as text; it is
    /// checked against the witness and the proof tree without running Rocq. A
    /// repeated recording replays the stored envelope and ignores `evidence`.
    pub fn record_theorem_kernel_evidence(
        &mut self,
        root: &Path,
        proof_tree: &ProofTree,
        specification: &TheoremKernelEvidenceSpec,
        raw: &str,
        evidence: Option<&str>,
    ) -> Result<TheoremEvidenceMutationResult> {
        let validated = parse_theorem_kernel_evidence_spec(raw)?;
        ensure!(
            serde_json::to_value(&validated)? == serde_json::to_value(specification)?,
            "kernel specification differs from its retained input"
        );
        let roots = EvidenceRoots::new(root, proof_tree);
        validate_kernel_witness(roots, &specification.witness, true)?;
        let event_key = format!("kernel-evidence:{}", specification.evidence_key);
        let existing: bool = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM theorem_identity_events WHERE binding_key=?1)",
            [&event_key],
            |row| row.get(0),
        )?;
        let execution = if existing {
            None
        } else {
            let before = read_state(&self.conn, &specification.witness.stable_id)?;
            ensure!(
                before.proof_path == specification.witness.proof_path
                    && before.theorem_status == specification.expected_status
                    && sha256_hex(&before.kernel_result)
                        == specification.expected_kernel_result_sha256,
                "kernel evidence prestate changed"
            );
            let evidence = evidence.context(
                "a new kernel receipt needs the replay evidence file of the gororoba-math producer",
            )?;
            Some(replay::ingest(roots, &specification.witness, evidence)?)
        };
        self.record_replayed_theorem_kernel_evidence(roots, specification, raw, execution)
    }

    fn record_replayed_theorem_kernel_evidence(
        &mut self,
        roots: EvidenceRoots<'_>,
        specification: &TheoremKernelEvidenceSpec,
        raw: &str,
        execution_replay: Option<replay::KernelReplayEvidence>,
    ) -> Result<TheoremEvidenceMutationResult> {
        let validated = parse_theorem_kernel_evidence_spec(raw)?;
        ensure!(
            serde_json::to_value(&validated)? == serde_json::to_value(specification)?,
            "kernel specification differs from its retained input"
        );
        validate_kernel_witness(roots, &specification.witness, true)?;
        let event_key = format!("kernel-evidence:{}", specification.evidence_key);
        let spec_sha256 = sha256_hex(raw);
        let transaction = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let before = read_state(&transaction, &specification.witness.stable_id)?;
        ensure!(
            before.proof_path == specification.witness.proof_path,
            "kernel witness identity has a different proof locator"
        );
        let existing: Option<(String, String)> = transaction
            .query_row(
                "SELECT spec_sha256,reason FROM theorem_identity_events WHERE binding_key=?1",
                [&event_key],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if let Some((existing, envelope)) = existing {
            let envelope: KernelEvidenceEnvelope = serde_json::from_str(&envelope)?;
            ensure!(
                envelope.schema_version == 2,
                "legacy operator-declared receipt needs a fresh distinct evidence key for trusted replay"
            );
            envelope
                .execution_replay
                .as_ref()
                .context("kernel receipt lacks its replay evidence")?
                .validate(&specification.witness)?;
            ensure!(
                existing == spec_sha256 && before == envelope.after,
                "kernel evidence replay changed its specification or poststate"
            );
            transaction.commit()?;
            return Ok(TheoremEvidenceMutationResult {
                event_key,
                theorem_count: 1,
                source_only_count: 0,
                kernel_checked_count: 1,
                exact_replay: true,
            });
        }
        let execution_replay =
            execution_replay.context("kernel promotion requires replay evidence")?;
        execution_replay.validate(&specification.witness)?;
        ensure!(
            sha256_hex(&before.kernel_result) == specification.expected_kernel_result_sha256
                && before.theorem_status == specification.expected_status,
            "kernel evidence prestate changed"
        );
        transaction.execute(
            "UPDATE theorems SET status=?2 WHERE id=?1",
            params![before.legacy_name, KERNEL_CHECKED],
        )?;
        let after = read_state(&transaction, &specification.witness.stable_id)?;
        let envelope = KernelEvidenceEnvelope {
            schema_version: 2,
            specification: specification.clone(),
            raw_spec: raw.to_owned(),
            before,
            after,
            execution_replay: Some(execution_replay),
        };
        validate_kernel_witness(roots, &specification.witness, true)?;
        transaction.execute("INSERT INTO theorem_identity_events(binding_key,spec_sha256,actor,reason,applied_at,theorem_ids_json,claim_ids_json) VALUES(?1,?2,?3,?4,?5,?6,'[]')", params![event_key,spec_sha256,specification.actor,serde_json::to_string(&envelope)?,specification.applied_at,serde_json::to_string(&[&specification.witness.stable_id])?])?;
        super::theorem_identity::validate_theorem_identities(
            &transaction,
            roots.repository,
            Some(roots.tree),
        )?;
        transaction.commit()?;
        Ok(TheoremEvidenceMutationResult {
            event_key,
            theorem_count: 1,
            source_only_count: 0,
            kernel_checked_count: 1,
            exact_replay: false,
        })
    }

    pub fn sync_theorem_inventory(
        &mut self,
        root: &Path,
        proof_tree: &ProofTree,
        specification: &TheoremInventorySyncSpec,
        raw: &str,
    ) -> Result<TheoremEvidenceMutationResult> {
        let validated = parse_theorem_inventory_sync_spec(raw)?;
        ensure!(
            serde_json::to_value(&validated)? == serde_json::to_value(specification)?,
            "inventory specification differs from its retained input"
        );
        let roots = EvidenceRoots::new(root, proof_tree);
        ensure!(
            file_sha256(&proof_tree.project_file())? == specification.project_sha256,
            "proof inventory project prestate changed"
        );
        let inventory = super::proof_inventory::load_proof_inventory(proof_tree)?;
        let claims = self.list_claims()?;
        let event_key = format!("proof-inventory:{}", specification.sync_key);
        let spec_sha256 = sha256_hex(raw);
        let transaction = self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let current_claims = {
            let mut query = transaction.prepare("SELECT id, statement, status, where_stated, last_verified, formal_proof, status_note, compat_toml_text FROM claims ORDER BY id")?;
            query
                .query_map([], |row| {
                    Ok(provenance_core::ClaimRecord {
                        id: row.get(0)?,
                        statement: row.get(1)?,
                        status: row.get(2)?,
                        where_stated: row.get(3)?,
                        last_verified: row.get(4)?,
                        formal_proof: row.get(5)?,
                        status_note: row.get(6)?,
                        compat_toml_text: row.get(7)?,
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?
        };
        ensure!(
            serde_json::to_value(&claims)? == serde_json::to_value(&current_claims)?,
            "claim prestate changed during inventory synchronization"
        );
        let theorems = super::proof_inventory::load_theorems_from_inventory(
            &transaction,
            roots,
            &inventory,
            &current_claims,
        )?;
        let before = all_theorem_states(&transaction)?;
        let existing: Option<(String, String)> = transaction
            .query_row(
                "SELECT spec_sha256,reason FROM theorem_identity_events WHERE binding_key=?1",
                [&event_key],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if let Some((existing_hash, envelope)) = existing {
            let retained: serde_json::Value = serde_json::from_str(&envelope)?;
            ensure!(
                existing_hash == spec_sha256
                    && retained["after"] == serde_json::to_value(&before)?
                    && retained["projection_after"] == serde_json::to_value(&theorems)?,
                "inventory replay changed its specification, source evidence, or poststate"
            );
            transaction.commit()?;
            return Ok(inventory_result(event_key, &theorems, true));
        }
        let locators = theorems
            .iter()
            .map(|theorem| (theorem.legacy_name.as_str(), theorem.proof_path.as_str()))
            .collect::<BTreeMap<_, _>>();
        for state in &before {
            ensure!(
                locators.get(state.legacy_name.as_str()) == Some(&state.proof_path.as_str()),
                "registered proof locator is absent or changed: {}: {}",
                state.legacy_name,
                state.proof_path
            );
        }
        for theorem in &theorems {
            transaction.execute("INSERT INTO theorem_identities(stable_id,legacy_name,proof_path,identity_kind,source) VALUES(?1,?2,?3,?4,?5) ON CONFLICT(legacy_name) DO NOTHING", params![theorem.id,theorem.legacy_name,theorem.proof_path.as_str(),theorem.identity_kind,theorem.source])?;
            transaction.execute("INSERT INTO theorems(id,title,proof_path,status,linked_claim_ids_json,source) VALUES(?1,?2,?3,?4,?5,?6) ON CONFLICT(id) DO UPDATE SET status=excluded.status", params![theorem.legacy_name,theorem.title,theorem.proof_path.as_str(),theorem.status,serde_json::to_string(&theorem.linked_claim_ids)?,theorem.source])?;
            for claim in &theorem.linked_claim_ids {
                transaction.execute("INSERT OR IGNORE INTO theorem_claim_links(theorem_stable_id,claim_id,relation_kind) SELECT stable_id,?2,'formal_proposition' FROM theorem_identities WHERE legacy_name=?1", params![theorem.legacy_name,claim])?;
            }
        }
        super::theorem_identity::validate_theorem_identities(&transaction, root, Some(proof_tree))?;
        ensure!(
            file_sha256(&proof_tree.project_file())? == specification.project_sha256,
            "proof inventory project changed during synchronization"
        );
        let final_inventory = super::proof_inventory::load_proof_inventory(proof_tree)?;
        let final_theorems = super::proof_inventory::load_theorems_from_inventory(
            &transaction,
            roots,
            &final_inventory,
            &current_claims,
        )?;
        ensure!(
            serde_json::to_value(&theorems)? == serde_json::to_value(&final_theorems)?,
            "source inventory or retained evidence changed during synchronization"
        );
        super::write_registry_snapshot(
            &transaction,
            root,
            "rocq_project",
            Path::new(&repo_root::proof_tree::recorded_locator(
                repo_root::proof_tree::PROJECT_FILE,
            )),
            &inventory.project_raw,
            &specification.applied_at,
        )?;
        let envelope = serde_json::to_string(
            &serde_json::json!({"schema":"theorem-source-inventory-v1","specification":specification,"raw_spec":raw,"before":before,"after":all_theorem_states(&transaction)?,"projection_after":theorems}),
        )?;
        transaction.execute("INSERT INTO theorem_identity_events(binding_key,spec_sha256,actor,reason,applied_at,theorem_ids_json,claim_ids_json) VALUES(?1,?2,?3,?4,?5,?6,'[]')", params![event_key,spec_sha256,specification.actor,envelope,specification.applied_at,serde_json::to_string(&theorems.iter().map(|theorem| &theorem.id).collect::<Vec<_>>())?])?;
        transaction.commit()?;
        Ok(inventory_result(event_key, &theorems, false))
    }
}

fn all_theorem_states(connection: &Connection) -> Result<Vec<TheoremLinkState>> {
    let identities = {
        let mut query =
            connection.prepare("SELECT stable_id FROM theorem_identities ORDER BY stable_id")?;
        query
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    identities
        .iter()
        .map(|stable_id| read_state(connection, stable_id))
        .collect()
}

fn inventory_result(
    event_key: String,
    theorems: &[provenance_core::TheoremRecord],
    exact_replay: bool,
) -> TheoremEvidenceMutationResult {
    TheoremEvidenceMutationResult {
        event_key,
        theorem_count: theorems.len(),
        source_only_count: theorems
            .iter()
            .filter(|theorem| theorem.status == SOURCE_ONLY)
            .count(),
        kernel_checked_count: theorems
            .iter()
            .filter(|theorem| theorem.status == KERNEL_CHECKED)
            .count(),
        exact_replay,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_metadata_takes_unicode_prose_and_an_ascii_key() {
        let applied_at = "2026-12-21T00:00:00Z";
        assert!(metadata("key", "Erd\u{0151}s", "\u{03BB} \u{2264} 1", applied_at).is_ok());
        assert!(metadata("\u{03BB}-key", "actor", "reason", applied_at).is_err());
        assert!(metadata("key", "actor", "escape \u{009B}31m", applied_at).is_err());
    }
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Fixture {
        store: ProvenanceStore,
        root: PathBuf,
        tree: ProofTree,
    }

    impl Fixture {
        fn new() -> Result<Self> {
            let mut connection = Connection::open_in_memory()?;
            connection.pragma_update(None, "foreign_keys", "ON")?;
            crate::migrations::migrations().to_latest(&mut connection)?;
            let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
            let root = std::env::temp_dir().join(format!(
                "gororoba-theorem-execution-{}-{nonce}",
                std::process::id()
            ));
            // The proof tree sits outside the repository root, as the
            // gororoba-math checkout does, so a path resolved against the
            // wrong root misses its file.
            let tree_root = root.join("gororoba-math/rocq/open");
            fs::create_dir_all(tree_root.join("theories"))?;
            fs::create_dir_all(tree_root.join("verified"))?;
            fs::create_dir(root.join("evidence"))?;
            fs::write(
                tree_root.join("_RocqProject"),
                "-R theories OpenGororoba\n-R verified OpenGororobaVerified\ntheories/Prelude.v\nverified/C900_Test.v\n",
            )?;
            fs::write(
                tree_root.join("theories/Prelude.v"),
                "Definition prerequisite : True := I.\n",
            )?;
            fs::write(
                tree_root.join("verified/C900_Test.v"),
                "From OpenGororoba Require Import Prelude.\nTheorem fixture : True. Proof. exact I. Qed.\n",
            )?;
            fs::write(root.join("evidence/compile.log"), "")?;
            fs::write(root.join("evidence/kernel.log"), "CONTEXT SUMMARY\n")?;
            fs::write(
                root.join("evidence/assumptions.log"),
                "Declaration: fixture\nClosed under the global context\n",
            )?;
            fs::write(root.join("evidence/C900_Test.vo"), b"Coq!unit-fixture")?;
            connection.execute_batch(
                "INSERT INTO claims(id,statement,status,where_stated,last_verified,formal_proof,compat_toml_text)
                 VALUES('C-1','Actual formal scope','Verified','proofs/verified/C900_Test.v','2026-10-12','proofs/verified/C900_Test.v','');
                 INSERT INTO theorem_identities(stable_id,legacy_name,proof_path,identity_kind,assumptions,kernel_result,replay_command,falsifier,source)
                 VALUES('THM-TEST','C900_Test','proofs/verified/C900_Test.v','explicit_link','retained assumptions','retained kernel narrative','retained replay','retained falsifier','retained identity source');
                 INSERT INTO theorems(id,title,proof_path,status,linked_claim_ids_json,source)
                 VALUES('C900_Test','Retained title','proofs/verified/C900_Test.v','kernel_checked','[\"C-1\"]','retained theorem source');
                 INSERT INTO theorem_claim_links(theorem_stable_id,claim_id,relation_kind)
                 VALUES('THM-TEST','C-1','formal_proposition');",
            )?;
            Ok(Self {
                store: ProvenanceStore { conn: connection },
                tree: ProofTree::at_root(tree_root)?,
                root,
            })
        }

        fn file(&self, path: &str) -> Result<ProofFileDigest> {
            Ok(ProofFileDigest {
                path: path.to_owned(),
                sha256: file_sha256(&self.tree.resolve(&self.root, path)?)?,
            })
        }

        fn sync_spec(&self, key: &str) -> Result<TheoremInventorySyncSpec> {
            Ok(TheoremInventorySyncSpec {
                sync_key: key.to_owned(),
                actor: "test-actor".to_owned(),
                reason: "Bind the complete source inventory".to_owned(),
                applied_at: "2026-10-12T00:00:00Z".to_owned(),
                project_sha256: file_sha256(&self.tree.root().join("_RocqProject"))?,
            })
        }

        fn sync(&mut self, key: &str) -> Result<TheoremEvidenceMutationResult> {
            let spec = self.sync_spec(key)?;
            let raw = toml::to_string(&spec)?;
            self.store
                .sync_theorem_inventory(&self.root, &self.tree, &spec, &raw)
        }

        fn witness(&self) -> Result<TheoremKernelEvidenceSpec> {
            let before = read_state(&self.store.conn, "THM-TEST")?;
            Ok(TheoremKernelEvidenceSpec {
                evidence_key:"fixture-evidence".to_owned(),actor:"test-actor".to_owned(),reason:"Retain checked declaration scope".to_owned(),applied_at:"2026-10-12T00:00:00Z".to_owned(),
                expected_kernel_result_sha256:sha256_hex(&before.kernel_result),expected_status:before.theorem_status,
                witness:TheoremKernelWitness {
                    schema_version:1,stable_id:"THM-TEST".to_owned(),proof_path:"proofs/verified/C900_Test.v".to_owned(),project_sha256:file_sha256(&self.tree.root().join("_RocqProject"))?,
                    sources:vec![self.file("proofs/theories/Prelude.v")?,self.file("proofs/verified/C900_Test.v")?],
                    compile_log:self.file("evidence/compile.log")?,kernel_log:self.file("evidence/kernel.log")?,assumption_log:self.file("evidence/assumptions.log")?,proof_object:self.file("evidence/C900_Test.vo")?,
                    compile_command:"opam exec --switch rocq-9.3 -- rocq compile -q -w +all verified/C900_Test.v".to_owned(),kernel_command:"opam exec --switch rocq-9.3 -- rocq check OpenGororobaVerified.C900_Test".to_owned(),toolchain:"Rocq 9.3.0; OCaml 5.5.1".to_owned(),compile_exit_code:0,kernel_exit_code:0,warning_policy:"fatal_all".to_owned(),
                    declarations:vec![ProofDeclarationEvidence {name:"fixture".to_owned(),statement:"Theorem fixture : True".to_owned(),assumptions:Vec::new()}],
                },
            })
        }

        fn record(
            &mut self,
            spec: &TheoremKernelEvidenceSpec,
        ) -> Result<TheoremEvidenceMutationResult> {
            self.store.record_replayed_theorem_kernel_evidence(
                EvidenceRoots::new(&self.root, &self.tree),
                spec,
                &toml::to_string(spec)?,
                Some(replay::fixture_evidence(&spec.witness)?),
            )
        }

        fn events(&self) -> Result<i64> {
            Ok(self.store.conn.query_row(
                "SELECT COUNT(*) FROM theorem_identity_events",
                [],
                |row| row.get(0),
            )?)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn legacy_receipts_preserve_history_and_need_distinct_replayed_admission() -> Result<()> {
        let mut fixture = Fixture::new()?;
        let mut spec = fixture.witness()?;
        spec.evidence_key = "legacy-operator-receipt".to_owned();
        let before = read_state(&fixture.store.conn, "THM-TEST")?;
        assert_eq!(before.theorem_status, KERNEL_CHECKED);
        let raw = toml::to_string(&spec)?;
        let historical = serde_json::to_string(&KernelEvidenceEnvelope {
            schema_version: 1,
            specification: spec.clone(),
            raw_spec: raw.clone(),
            before: before.clone(),
            after: before,
            execution_replay: None,
        })?;
        fixture.store.conn.execute("INSERT INTO theorem_identity_events(binding_key,spec_sha256,actor,reason,applied_at,theorem_ids_json,claim_ids_json) VALUES('kernel-evidence:legacy-operator-receipt',?1,'test-actor',?2,'2026-10-12','[\"THM-TEST\"]','[]')", params![sha256_hex(&raw), historical])?;
        assert_eq!(fixture.sync("legacy-freshness")?.kernel_checked_count, 0);
        assert_eq!(
            read_state(&fixture.store.conn, "THM-TEST")?.theorem_status,
            SOURCE_ONLY
        );
        let events = fixture.events()?;
        let error = fixture
            .store
            .record_theorem_kernel_evidence(&fixture.root, &fixture.tree, &spec, &raw, None)
            .unwrap_err();
        assert!(error.to_string().contains("fresh distinct evidence key"));
        assert_eq!(fixture.events()?, events);
        let retained: String = fixture.store.conn.query_row("SELECT reason FROM theorem_identity_events WHERE binding_key='kernel-evidence:legacy-operator-receipt'", [], |row| row.get(0))?;
        assert_eq!(retained, historical);
        Ok(())
    }

    #[test]
    fn version_two_promotion_requires_replay_evidence_and_exact_replay_is_pure() -> Result<()> {
        let mut fixture = Fixture::new()?;
        fixture.sync("trusted-replay-prestate")?;
        let spec = fixture.witness()?;
        let raw = toml::to_string(&spec)?;
        let before = read_state(&fixture.store.conn, "THM-TEST")?;
        assert!(
            fixture
                .store
                .record_replayed_theorem_kernel_evidence(
                    EvidenceRoots::new(&fixture.root, &fixture.tree),
                    &spec,
                    &raw,
                    None
                )
                .is_err()
        );
        assert_eq!(read_state(&fixture.store.conn, "THM-TEST")?, before);
        assert_eq!(fixture.events()?, 1);
        fixture.record(&spec)?;
        assert!(
            fixture
                .store
                .record_theorem_kernel_evidence(&fixture.root, &fixture.tree, &spec, &raw, None)?
                .exact_replay
        );
        assert_eq!(fixture.events()?, 2);
        Ok(())
    }

    /// Evidence file and retained outputs that `ci/kernel_replay_evidence.py` of
    /// gororoba-math wrote for this fixture's proof tree.
    const PRODUCER_EVIDENCE: &str =
        include_str!("../fixtures/kernel_replay/C900_Test.evidence.json");
    const FLOCQ_EVIDENCE: &str =
        include_str!("../fixtures/kernel_replay/flocq/C900_Test.evidence.json");

    impl Fixture {
        /// Installs the retained outputs of the producer run on this fixture's
        /// tree, or on the tree whose proof source imports Flocq.
        fn install_producer_outputs(&self, flocq: bool) -> Result<()> {
            let (compile, kernel, assumptions, object): (&[u8], &[u8], &[u8], &[u8]) = if flocq {
                (
                    include_bytes!("../fixtures/kernel_replay/flocq/C900_Test.compile.txt"),
                    include_bytes!("../fixtures/kernel_replay/flocq/C900_Test.kernel.txt"),
                    include_bytes!("../fixtures/kernel_replay/flocq/C900_Test.assumptions.txt"),
                    include_bytes!("../fixtures/kernel_replay/flocq/C900_Test.vo"),
                )
            } else {
                (
                    include_bytes!("../fixtures/kernel_replay/C900_Test.compile.txt"),
                    include_bytes!("../fixtures/kernel_replay/C900_Test.kernel.txt"),
                    include_bytes!("../fixtures/kernel_replay/C900_Test.assumptions.txt"),
                    include_bytes!("../fixtures/kernel_replay/C900_Test.vo"),
                )
            };
            fs::write(self.root.join("evidence/compile.log"), compile)?;
            fs::write(self.root.join("evidence/kernel.log"), kernel)?;
            fs::write(self.root.join("evidence/assumptions.log"), assumptions)?;
            fs::write(self.root.join("evidence/C900_Test.vo"), object)?;
            Ok(())
        }

        fn record_with(
            &mut self,
            spec: &TheoremKernelEvidenceSpec,
            evidence: Option<&str>,
        ) -> Result<TheoremEvidenceMutationResult> {
            self.store.record_theorem_kernel_evidence(
                &self.root,
                &self.tree,
                spec,
                &toml::to_string(spec)?,
                evidence,
            )
        }

        fn refuses(
            &mut self,
            spec: &TheoremKernelEvidenceSpec,
            evidence: Option<&str>,
            needle: &str,
            case: &str,
        ) -> Result<()> {
            let before = read_state(&self.store.conn, "THM-TEST")?;
            let events = self.events()?;
            let error = self.record_with(spec, evidence).unwrap_err();
            assert!(format!("{error:#}").contains(needle), "{case}: {error:#}");
            assert_eq!(read_state(&self.store.conn, "THM-TEST")?, before, "{case}");
            assert_eq!(self.events()?, events, "{case}");
            Ok(())
        }
    }

    #[test]
    fn producer_evidence_admits_the_source_object_and_replays_idempotently() -> Result<()> {
        let mut fixture = Fixture::new()?;
        fixture.sync("producer-prestate")?;
        fixture.install_producer_outputs(false)?;
        let spec = fixture.witness()?;
        fixture.refuses(&spec, None, "needs the replay evidence file", "no evidence")?;
        assert!(
            !fixture
                .record_with(&spec, Some(PRODUCER_EVIDENCE))?
                .exact_replay
        );
        assert!(fixture.record_with(&spec, None)?.exact_replay);
        assert!(
            fixture
                .record_with(&spec, Some("not evidence"))?
                .exact_replay
        );
        let envelope: String = fixture.store.conn.query_row("SELECT reason FROM theorem_identity_events WHERE binding_key='kernel-evidence:fixture-evidence'", [], |row| row.get(0))?;
        let retained: KernelEvidenceEnvelope = serde_json::from_str(&envelope)?;
        assert_eq!(retained.schema_version, 2);
        assert_eq!(
            serde_json::to_value(retained.execution_replay.as_ref())?,
            serde_json::from_str::<serde_json::Value>(PRODUCER_EVIDENCE)?
        );
        assert_eq!(
            read_state(&fixture.store.conn, "THM-TEST")?.theorem_status,
            KERNEL_CHECKED
        );
        Ok(())
    }

    #[test]
    fn producer_evidence_rejects_tampered_contract_digests_objects_logs_and_order() -> Result<()> {
        type Mutation = fn(&mut serde_json::Value, &mut Fixture) -> Result<()>;
        let cases: [(&str, &str, Mutation); 10] = [
            ("arguments", "fixed execution contract", |evidence, _| {
                evidence["compilation"][1]["arguments"][3] = "+default".into();
                Ok(())
            }),
            (
                "source digest",
                "differs from witnessed source",
                |evidence, _| {
                    evidence["sources"][1]["sha256"] = "0".repeat(64).into();
                    Ok(())
                },
            ),
            (
                "object digest",
                "differs from witnessed source",
                |evidence, _| {
                    evidence["proof_object_sha256"] = "0".repeat(64).into();
                    Ok(())
                },
            ),
            (
                "wrong object",
                "differs from witnessed source",
                |_, fixture| {
                    fs::write(
                        fixture.root.join("evidence/C900_Test.vo"),
                        b"Coq!fabricated-object",
                    )?;
                    Ok(())
                },
            ),
            (
                "retained log",
                "retained compile log differs",
                |_, fixture| {
                    fs::write(fixture.root.join("evidence/compile.log"), "unrelated\n")?;
                    Ok(())
                },
            ),
            ("closure order", "dependency order", |evidence, _| {
                evidence["compilation"]
                    .as_array_mut()
                    .context("compilation list")?
                    .swap(0, 1);
                Ok(())
            }),
            (
                "unknown field",
                "parse kernel replay evidence",
                |evidence, _| {
                    evidence["extra"] = 1.into();
                    Ok(())
                },
            ),
            ("warning output", "warning output", |evidence, _| {
                evidence["compilation"][0]["stderr"] = "Warning: replay diagnostic".into();
                Ok(())
            }),
            (
                "source edit",
                "differs from witnessed source",
                |_, fixture| {
                    fs::write(
                        fixture.tree.root().join("verified/C900_Test.v"),
                        "From OpenGororoba Require Import Prelude.\nTheorem fixture : True. Proof. exact prerequisite. Qed.\n",
                    )?;
                    Ok(())
                },
            ),
            (
                "toolchain",
                "unsupported trusted Rocq replay identity",
                |evidence, _| {
                    evidence["toolchain"] = "Rocq 9.2; OCaml 5.5.0".into();
                    Ok(())
                },
            ),
        ];
        for (case, needle, mutate) in cases {
            let mut fixture = Fixture::new()?;
            fixture.sync("tamper-prestate")?;
            fixture.install_producer_outputs(false)?;
            let mut evidence: serde_json::Value = serde_json::from_str(PRODUCER_EVIDENCE)?;
            mutate(&mut evidence, &mut fixture)?;
            let spec = fixture.witness()?;
            fixture.refuses(
                &spec,
                Some(&serde_json::to_string(&evidence)?),
                needle,
                case,
            )?;
        }
        let mut fixture = Fixture::new()?;
        fixture.sync("toolchain-prestate")?;
        fixture.install_producer_outputs(false)?;
        let mut spec = fixture.witness()?;
        spec.witness.toolchain = "Rocq 9.2; OCaml 5.5.0".to_owned();
        fixture.refuses(
            &spec,
            Some(PRODUCER_EVIDENCE),
            "witness toolchain differs",
            "witness toolchain",
        )
    }

    #[test]
    fn producer_evidence_lists_flocq_objects_exactly_when_a_source_imports_flocq() -> Result<()> {
        for (imports_flocq, flocq_evidence, admitted) in [
            (true, true, true),
            (true, false, false),
            (false, true, false),
        ] {
            let mut fixture = Fixture::new()?;
            if imports_flocq {
                let source = fixture.tree.root().join("verified/C900_Test.v");
                let original = fs::read_to_string(&source)?;
                fs::write(
                    &source,
                    format!("From Flocq Require Import Core.\n{original}"),
                )?;
            }
            fixture.sync("flocq-prestate")?;
            fixture.install_producer_outputs(flocq_evidence)?;
            let mut spec = fixture.witness()?;
            let mut evidence: serde_json::Value = serde_json::from_str(if flocq_evidence {
                FLOCQ_EVIDENCE
            } else {
                PRODUCER_EVIDENCE
            })?;
            if flocq_evidence {
                spec.witness.warning_policy = "fatal_default".to_owned();
                spec.witness.compile_command =
                    spec.witness.compile_command.replace("+all", "+default");
            }
            evidence["sources"][1]["sha256"] = spec.witness.sources[1].sha256.clone().into();
            let fixture_flocq_objects = evidence["flocq_objects"].clone();
            let fixture_flocq_producer = evidence["flocq_producer"].clone();
            let evidence = serde_json::to_string(&evidence)?;
            if admitted {
                assert!(!fixture.record_with(&spec, Some(&evidence))?.exact_replay);
                let envelope: String = fixture.store.conn.query_row("SELECT reason FROM theorem_identity_events WHERE binding_key='kernel-evidence:fixture-evidence'", [], |row| row.get(0))?;
                let retained = serde_json::from_str::<serde_json::Value>(&envelope)?;
                // The retained list and producer name are the producer's verbatim,
                // and ingest required the list to equal that producer's entry of
                // the pinned manifest.
                assert!(
                    fixture_flocq_objects
                        .as_array()
                        .is_some_and(|objects| objects.len() > 1)
                );
                assert_eq!(
                    retained["execution_replay"]["flocq_objects"],
                    fixture_flocq_objects
                );
                assert_eq!(
                    retained["execution_replay"]["flocq_producer"],
                    fixture_flocq_producer
                );
            } else {
                fixture.refuses(
                    &spec,
                    Some(&evidence),
                    "Flocq replay objects disagree",
                    "flocq",
                )?;
            }
        }
        Ok(())
    }

    #[test]
    fn producer_evidence_flocq_objects_must_equal_the_pinned_manifest() -> Result<()> {
        for (case, needle) in [
            ("changed digest", "differs from the pinned manifest"),
            ("removed object", "absent from the Flocq replay"),
            ("added object", "absent from the pinned manifest"),
        ] {
            let mut fixture = Fixture::new()?;
            let source = fixture.tree.root().join("verified/C900_Test.v");
            let original = fs::read_to_string(&source)?;
            fs::write(
                &source,
                format!("From Flocq Require Import Core.\n{original}"),
            )?;
            fixture.sync("flocq-manifest-prestate")?;
            fixture.install_producer_outputs(true)?;
            let mut spec = fixture.witness()?;
            spec.witness.warning_policy = "fatal_default".to_owned();
            spec.witness.compile_command = spec.witness.compile_command.replace("+all", "+default");
            let mut evidence: serde_json::Value = serde_json::from_str(FLOCQ_EVIDENCE)?;
            evidence["sources"][1]["sha256"] = spec.witness.sources[1].sha256.clone().into();
            let mut objects = evidence["flocq_objects"]
                .as_array()
                .cloned()
                .context("flocq fixture lists objects")?;
            let path = match case {
                "changed digest" => {
                    objects[3]["sha256"] = "0".repeat(64).into();
                    objects[3]["path"].as_str().unwrap_or_default().to_owned()
                }
                "removed object" => objects.remove(3)["path"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                _ => {
                    let path = "external/Flocq/Core/Zzz_extra.vo".to_owned();
                    objects.push(serde_json::json!({"path": path, "sha256": "1".repeat(64)}));
                    objects
                        .sort_by(|left, right| left["path"].as_str().cmp(&right["path"].as_str()));
                    path
                }
            };
            evidence["flocq_objects"] = objects.into();
            let evidence = serde_json::to_string(&evidence)?;
            let before = fixture.events()?;
            let error = fixture.record_with(&spec, Some(&evidence)).unwrap_err();
            let text = format!("{error:#}");
            assert!(
                text.contains(needle) && text.contains(&path),
                "{case}: {text}"
            );
            assert_eq!(fixture.events()?, before, "{case}");
        }
        Ok(())
    }

    const PINNED_FLOCQ_MANIFEST: &str = include_str!("../fixtures/flocq_manifest/rocq-9.3.json");

    /// Admits or rejects the Flocq fixture evidence after `change` rewrote its
    /// producer name and object list; returns the retained envelope when
    /// admitted, or the error text.
    fn flocq_evidence_outcome(
        change: impl FnOnce(&mut serde_json::Value) -> Result<()>,
    ) -> Result<std::result::Result<serde_json::Value, String>> {
        let mut fixture = Fixture::new()?;
        let source = fixture.tree.root().join("verified/C900_Test.v");
        let original = fs::read_to_string(&source)?;
        fs::write(
            &source,
            format!("From Flocq Require Import Core.\n{original}"),
        )?;
        fixture.sync("flocq-producer-prestate")?;
        fixture.install_producer_outputs(true)?;
        let mut spec = fixture.witness()?;
        spec.witness.warning_policy = "fatal_default".to_owned();
        spec.witness.compile_command = spec.witness.compile_command.replace("+all", "+default");
        let mut evidence: serde_json::Value = serde_json::from_str(FLOCQ_EVIDENCE)?;
        evidence["sources"][1]["sha256"] = spec.witness.sources[1].sha256.clone().into();
        change(&mut evidence)?;
        let evidence = serde_json::to_string(&evidence)?;
        match fixture.record_with(&spec, Some(&evidence)) {
            Ok(_) => {
                let envelope: String = fixture.store.conn.query_row(
                    "SELECT reason FROM theorem_identity_events WHERE binding_key='kernel-evidence:fixture-evidence'",
                    [],
                    |row| row.get(0),
                )?;
                Ok(Ok(serde_json::from_str(&envelope)?))
            }
            Err(error) => Ok(Err(format!("{error:#}"))),
        }
    }

    fn flocq_rejection(
        change: impl FnOnce(&mut serde_json::Value) -> Result<()>,
    ) -> Result<String> {
        flocq_evidence_outcome(change)?
            .err()
            .context("the evidence was admitted")
    }

    fn manifest_producer(name: &str) -> Result<serde_json::Value> {
        let manifest: serde_json::Value = serde_json::from_str(PINNED_FLOCQ_MANIFEST)?;
        manifest["producers"]
            .as_array()
            .and_then(|producers| producers.iter().find(|producer| producer["name"] == name))
            .cloned()
            .with_context(|| format!("the pinned manifest lacks producer {name}"))
    }

    #[test]
    fn producer_evidence_is_admitted_for_each_recorded_producer() -> Result<()> {
        for name in ["cachyos-gcc-16.2.1", "ubuntu-26.04-gcc-15.2.0"] {
            let producer = manifest_producer(name)?;
            let retained = flocq_evidence_outcome(|evidence| {
                evidence["flocq_producer"] = name.into();
                evidence["flocq_objects"] = producer["flocq_objects"].clone();
                Ok(())
            })?
            .map_err(|text| anyhow::anyhow!("{name}: {text}"))?;
            assert_eq!(retained["execution_replay"]["flocq_producer"], name);
            assert_eq!(
                retained["execution_replay"]["flocq_objects"],
                producer["flocq_objects"]
            );
        }
        Ok(())
    }

    #[test]
    fn producer_evidence_flocq_producer_must_name_its_manifest_entry() -> Result<()> {
        let other = manifest_producer("ubuntu-26.04-gcc-15.2.0")?;
        let text = flocq_rejection(|evidence| {
            evidence
                .as_object_mut()
                .context("evidence is an object")?
                .remove("flocq_producer");
            Ok(())
        })?;
        assert!(text.contains("lack their flocq_producer"), "{text}");
        let text = flocq_rejection(|evidence| {
            evidence["flocq_producer"] = "fedora-44-gcc-16.1.0".into();
            Ok(())
        })?;
        assert!(text.contains("fedora-44-gcc-16.1.0"), "{text}");
        assert!(text.contains("not in the pinned manifest"), "{text}");
        // The fixture holds the first producer's digests; the second
        // producer's name selects the second entry, which they do not equal.
        let text = flocq_rejection(|evidence| {
            evidence["flocq_producer"] = other["name"].clone();
            Ok(())
        })?;
        assert!(text.contains("ubuntu-26.04-gcc-15.2.0"), "{text}");
        assert!(text.contains("external/Flocq/Calc/Bracket.vo"), "{text}");
        assert!(text.contains("differs from the pinned manifest"), "{text}");
        Ok(())
    }

    #[test]
    fn a_flocq_producer_without_flocq_objects_is_rejected() -> Result<()> {
        let fixture = Fixture::new()?;
        let current_witness = fixture.witness()?.witness;
        let mut encoded = serde_json::to_value(replay::fixture_evidence(&current_witness)?)?;
        encoded["flocq_producer"] = "cachyos-gcc-16.2.1".into();
        let retained: replay::KernelReplayEvidence = serde_json::from_value(encoded)?;
        let error = retained.validate(&current_witness).unwrap_err();
        assert!(
            format!("{error:#}").contains("without Flocq replay objects"),
            "{error:#}"
        );
        Ok(())
    }

    #[test]
    fn retained_replay_accepts_supported_matching_toolchains() -> Result<()> {
        let fixture = Fixture::new()?;
        let current_witness = fixture.witness()?.witness;
        let evidence = replay::fixture_evidence(&current_witness)?;
        for toolchain in [
            "Rocq 9.1.1; OCaml 5.4.0",
            "Rocq 9.2; OCaml 5.5.0",
            "Rocq 9.3.0; OCaml 5.5.1",
        ] {
            let mut witness = current_witness.clone();
            witness.toolchain = toolchain.to_owned();
            let mut encoded = serde_json::to_value(&evidence)?;
            encoded["toolchain"] = toolchain.into();
            let retained: replay::KernelReplayEvidence = serde_json::from_value(encoded)?;
            retained.validate(&witness)?;

            let mut mismatched = witness.clone();
            mismatched.toolchain = if toolchain == "Rocq 9.2; OCaml 5.5.0" {
                "Rocq 9.3.0; OCaml 5.5.1"
            } else {
                "Rocq 9.2; OCaml 5.5.0"
            }
            .to_owned();
            assert!(retained.validate(&mismatched).is_err());
        }
        for toolchain in [
            "Rocq 9.1; OCaml 5.4.0",
            "Rocq 9.4; OCaml 5.5.1",
            "Rocq 9.3.0; OCaml 5.5.0",
            "Rocq 9.2; OCaml 5.5.1",
        ] {
            let mut witness = current_witness.clone();
            witness.toolchain = toolchain.to_owned();
            let mut encoded = serde_json::to_value(&evidence)?;
            encoded["toolchain"] = toolchain.into();
            let retained: replay::KernelReplayEvidence = serde_json::from_value(encoded)?;
            assert!(retained.validate(&witness).is_err());
        }
        Ok(())
    }

    #[test]
    fn retained_historical_receipts_replay_without_admitting_new_evidence() -> Result<()> {
        for (toolchain, switch_name) in [
            ("Rocq 9.1.1; OCaml 5.4.0", "rocq-9.1.1"),
            ("Rocq 9.2; OCaml 5.5.0", "rocq-9.2"),
        ] {
            let mut fixture = Fixture::new()?;
            fixture.sync("retained-toolchain-prestate")?;
            let mut specification = fixture.witness()?;
            specification.witness.toolchain = toolchain.to_owned();
            specification.witness.compile_command = specification
                .witness
                .compile_command
                .replace("rocq-9.3", switch_name);
            specification.witness.kernel_command = specification
                .witness
                .kernel_command
                .replace("rocq-9.3", switch_name);
            let mut encoded =
                serde_json::to_value(replay::fixture_evidence(&specification.witness)?)?;
            encoded["toolchain"] = specification.witness.toolchain.clone().into();
            let retained = serde_json::from_value(encoded)?;
            let raw = toml::to_string(&specification)?;
            fixture.store.record_replayed_theorem_kernel_evidence(
                EvidenceRoots::new(&fixture.root, &fixture.tree),
                &specification,
                &raw,
                Some(retained),
            )?;
            let event_count = fixture.events()?;
            assert!(
                fixture
                    .store
                    .record_theorem_kernel_evidence(
                        &fixture.root,
                        &fixture.tree,
                        &specification,
                        &raw,
                        None
                    )?
                    .exact_replay
            );
            assert_eq!(fixture.events()?, event_count);
            let error = replay::ingest(
                EvidenceRoots::new(&fixture.root, &fixture.tree),
                &specification.witness,
                &serde_json::to_string(&replay::fixture_evidence(&specification.witness)?)?,
            )
            .unwrap_err();
            assert!(error.to_string().contains("witness toolchain differs"));
        }
        Ok(())
    }

    #[test]
    fn trusted_replay_rejects_warnings_failures_and_descriptive_warning_profiles() -> Result<()> {
        let fixture = Fixture::new()?;
        let witness = fixture.witness()?.witness;
        let evidence = replay::fixture_evidence(&witness)?;
        for mutation in 0..4 {
            let mut encoded = serde_json::to_value(&evidence)?;
            match mutation {
                0 => encoded["compilation"][0]["stderr"] = "Warning: replay diagnostic".into(),
                1 => encoded["checker"]["exit_code"] = 1.into(),
                2 => {
                    encoded["assumptions"]["stdout"] =
                        "Declaration: fixture\nAxioms:\nHidden.Axiom : True\n".into()
                }
                3 => encoded["proof_object_sha256"] = "0".repeat(64).into(),
                _ => unreachable!(),
            }
            let modified: replay::KernelReplayEvidence = serde_json::from_value(encoded)?;
            assert!(modified.validate(&witness).is_err());
        }
        let mut descriptive = witness;
        descriptive.warning_policy = "default_severity".to_owned();
        descriptive.compile_command = descriptive.compile_command.replace("+all", "default");
        assert!(
            validate_kernel_witness(
                EvidenceRoots::new(&fixture.root, &fixture.tree),
                &descriptive,
                true
            )
            .is_ok()
        );
        assert!(replay::fixture_evidence(&descriptive).is_err());
        Ok(())
    }

    #[test]
    fn anonymous_hierarchy_factories_keep_named_results_visible() -> Result<()> {
        let source = "HB.instance Definition _ := eqtype.hasDecEq.Build R real_eqP.\n\
            HB.instance Definition _ := GRing.isNmodMorphism.Build _ _ embedding additive.\n\
            Theorem named_result : True. Proof. exact I. Qed.\n\
            Definition named_dependency : True := named_result.\n";
        let declarations = source_declarations(source)?;
        assert_eq!(declarations.len(), 2);
        assert!(declarations.contains_key("named_result"));
        assert!(declarations.contains_key("named_dependency"));
        for unsupported in [
            "HB.instance Definition named_factory := factory.",
            "Local HB.instance Definition _ := factory.",
            "Time HB.instance Definition _ := factory.",
            "HB.instance Lemma hidden : True.",
        ] {
            assert!(source_declarations(unsupported).is_err(), "{unsupported}");
        }
        Ok(())
    }

    #[test]
    fn recognized_declaration_inventory_has_an_explicit_language_boundary() -> Result<()> {
        let source = "(* Theorem commented : False. *)\n\
            Axiom context_axiom : True.\nParameter context_parameter : nat.\n\
            Inductive context_type := constructor.\nRecord context_record := { field : nat }.\n\
            Fixpoint context_recursive (fuel : nat) : nat := match fuel with O => O | S rest => context_recursive rest end.\n\
            Theorem theorem_name : True. Proof. idtac \"text Theorem ignored\". exact I. Qed.\n\
            Local Lemma lemma_name : True. Proof. exact I. Qed.\n\
            Global Corollary corollary_name : True. Proof. exact I. Qed.\n\
            Polymorphic Fact fact_name : True. Proof. exact I. Qed.\n\
            Monomorphic Proposition proposition_name : True. Proof. exact I. Qed.\n\
            Definition definition_name : True := I.\nExample example_name : True. Proof. exact I. Qed.\n";
        let declarations = source_declarations(source)?;
        assert_eq!(declarations.len(), 7);
        assert_eq!(
            declarations["definition_name"],
            "Definition definition_name : True := I"
        );
        for unsupported in [
            "Local Polymorphic Theorem hidden : True",
            "#[local] Theorem hidden : True",
            "Local#[local]Theorem hidden : True",
            "Program Definition hidden : True",
            "Time Theorem hidden : True",
            "Remark hidden : True",
            "Let hidden : True",
            "Instance hidden : True",
            "Goal True",
            "Definition hidden:True := I",
            "Theorem",
            "Theorem first : True with second : True",
        ] {
            assert!(source_declarations(unsupported).is_err(), "{unsupported}");
        }
        assert!(
            source_declarations("Theorem repeated : True. Definition repeated : True := I.")
                .is_err()
        );
        assert_eq!(source_declarations("Definition matched (fuel : nat) : nat := match fuel with O => O | S rest => rest end.")?.len(), 1);
        Ok(())
    }

    #[test]
    fn receipt_rejects_omitted_axiom_theorems_and_dependency_definitions() -> Result<()> {
        for omitted in [
            "Axiom hidden_axiom : True.\nTheorem hidden_theorem : True. Proof. exact hidden_axiom. Qed.\n",
            "Definition hidden_dependency : True := prerequisite.\n",
        ] {
            let mut fixture = Fixture::new()?;
            fixture.sync("omission-prestate")?;
            let source_path = fixture.tree.root().join("verified/C900_Test.v");
            fs::write(
                &source_path,
                format!("{}{omitted}", fs::read_to_string(&source_path)?),
            )?;
            let specification = fixture.witness()?;
            let before = read_state(&fixture.store.conn, "THM-TEST")?;
            let events = fixture.events()?;
            let error = fixture.record(&specification).unwrap_err();
            assert!(error.to_string().contains("complete recognized source set"));
            assert_eq!(read_state(&fixture.store.conn, "THM-TEST")?, before);
            assert_eq!(fixture.events()?, events);
        }
        Ok(())
    }

    #[test]
    fn receipt_requires_complete_unique_witness_and_assumption_labels() -> Result<()> {
        for report in [
            "Declaration: fixture\nClosed under the global context\nDeclaration: extra\nClosed under the global context\n",
            "Declaration: fixture\nClosed under the global context\nDeclaration:extra\nClosed under the global context\n",
            "Declaration: fixture\nClosed under the global context\nDeclaration: fixture\nClosed under the global context\n",
            "Closed under the global context\n",
            "Declaration: fixture",
        ] {
            let mut fixture = Fixture::new()?;
            fixture.sync("label-prestate")?;
            fs::write(fixture.root.join("evidence/assumptions.log"), report)?;
            let specification = fixture.witness()?;
            let events = fixture.events()?;
            assert!(fixture.record(&specification).is_err(), "{report}");
            assert_eq!(fixture.events()?, events);
        }
        let mut fixture = Fixture::new()?;
        fixture.sync("duplicate-witness-prestate")?;
        let mut specification = fixture.witness()?;
        specification
            .witness
            .declarations
            .push(specification.witness.declarations[0].clone());
        let events = fixture.events()?;
        assert!(
            fixture
                .record(&specification)
                .unwrap_err()
                .to_string()
                .contains("repeats declaration")
        );
        assert_eq!(fixture.events()?, events);
        Ok(())
    }

    #[test]
    fn complete_receipt_includes_definition_bodies_and_theorem_contexts() -> Result<()> {
        let mut fixture = Fixture::new()?;
        fixture.sync("complete-definition-prestate")?;
        let source_path = fixture.tree.root().join("verified/C900_Test.v");
        fs::write(
            &source_path,
            format!(
                "{}Definition helper : True := prerequisite.\n",
                fs::read_to_string(&source_path)?
            ),
        )?;
        fs::write(
            fixture.root.join("evidence/assumptions.log"),
            "Declaration: fixture\nClosed under the global context\nDeclaration: helper\nClosed under the global context\n",
        )?;
        let mut specification = fixture.witness()?;
        specification
            .witness
            .declarations
            .push(ProofDeclarationEvidence {
                name: "helper".to_owned(),
                statement: "Definition helper : True := prerequisite".to_owned(),
                assumptions: Vec::new(),
            });
        assert_eq!(fixture.record(&specification)?.kernel_checked_count, 1);
        Ok(())
    }

    #[test]
    fn inventory_sync_covers_both_roots_and_preserves_canonical_metadata() -> Result<()> {
        let mut fixture = Fixture::new()?;
        let before = read_state(&fixture.store.conn, "THM-TEST")?;
        let result = fixture.sync("source-inventory")?;
        assert_eq!(
            (
                result.theorem_count,
                result.source_only_count,
                result.kernel_checked_count
            ),
            (2, 2, 0)
        );
        let mut expected = before;
        expected.theorem_status = SOURCE_ONLY.to_owned();
        assert_eq!(read_state(&fixture.store.conn, "THM-TEST")?, expected);
        fixture
            .store
            .conn
            .query_row(
                "SELECT stable_id FROM theorem_identities WHERE legacy_name='Prelude'",
                [],
                |row| row.get::<_, String>(0),
            )
            .map(|stable_id| assert_eq!(stable_id, "THM-LEGACY-Prelude"))?;
        assert!(fixture.sync("source-inventory")?.exact_replay);
        assert_eq!(fixture.events()?, 1);
        assert_eq!(
            fixture
                .store
                .control_plane_counts()?
                .kernel_checked_claim_count,
            0
        );
        let raw: String = fixture.store.conn.query_row(
            "SELECT reason FROM theorem_identity_events",
            [],
            |row| row.get(0),
        )?;
        let envelope: serde_json::Value = serde_json::from_str(&raw)?;
        assert_eq!(
            envelope["before"][0]["kernel_result"],
            "retained kernel narrative"
        );
        assert_eq!(envelope["after"].as_array().unwrap().len(), 2);
        assert!(
            fixture
                .store
                .registry_snapshot("rocq_project")?
                .unwrap()
                .contains("theories/Prelude.v")
        );
        Ok(())
    }

    #[test]
    fn inventory_rejects_duplicates_collisions_missing_unlisted_and_traversal() -> Result<()> {
        let fixture = Fixture::new()?;
        let project = fixture.tree.root().join("_RocqProject");
        let original = fs::read_to_string(&project)?;
        for invalid in [
            format!("{original}verified/C900_Test.v\n"),
            "theories/Prelude.v\nverified/Missing.v\n".to_owned(),
            "verified/C900_Test.v\n".to_owned(),
            "theories/../verified/C900_Test.v\n".to_owned(),
        ] {
            fs::write(&project, invalid)?;
            assert!(super::super::proof_inventory::load_proof_inventory(&fixture.tree).is_err());
        }
        fs::write(
            fixture.tree.root().join("verified/Prelude.v"),
            "Definition duplicate := True.\n",
        )?;
        fs::write(&project, format!("{original}verified/Prelude.v\n"))?;
        assert!(super::super::proof_inventory::load_proof_inventory(&fixture.tree).is_err());
        Ok(())
    }

    #[test]
    fn inventory_sync_stale_guards_and_missing_registered_sources_rollback() -> Result<()> {
        let mut fixture = Fixture::new()?;
        let stale = fixture.sync_spec("stale")?;
        fs::write(
            fixture.tree.root().join("_RocqProject"),
            "theories/Prelude.v\n",
        )?;
        assert!(
            fixture
                .store
                .sync_theorem_inventory(
                    &fixture.root,
                    &fixture.tree,
                    &stale,
                    &toml::to_string(&stale)?
                )
                .is_err()
        );
        fs::remove_file(fixture.tree.root().join("verified/C900_Test.v"))?;
        assert!(fixture.sync("registered-source-removal").is_err());
        assert_eq!(fixture.events()?, 0);
        assert_eq!(
            read_state(&fixture.store.conn, "THM-TEST")?.theorem_status,
            KERNEL_CHECKED
        );
        Ok(())
    }

    #[test]
    fn inventory_source_only_numeric_stems_need_explicit_scope_before_promotion() -> Result<()> {
        let mut fixture = Fixture::new()?;
        fs::write(
            fixture.tree.root().join("theories/C999_Unbound.v"),
            "Lemma unbound : True. exact I. Qed.\n",
        )?;
        let project = fixture.tree.root().join("_RocqProject");
        fs::write(
            &project,
            format!("{}theories/C999_Unbound.v\n", fs::read_to_string(&project)?),
        )?;
        assert_eq!(fixture.sync("unbound-numeric")?.source_only_count, 3);
        let theorem = fixture
            .store
            .list_theorems()?
            .into_iter()
            .find(|theorem| theorem.legacy_name == "C999_Unbound")
            .unwrap();
        assert_eq!(theorem.identity_kind, "unresolved");
        assert!(theorem.linked_claim_ids.is_empty());
        Ok(())
    }

    #[test]
    fn kernel_receipt_promotes_without_overwriting_metadata_and_replays_exactly() -> Result<()> {
        let mut fixture = Fixture::new()?;
        fixture.sync("initial")?;
        let before = read_state(&fixture.store.conn, "THM-TEST")?;
        let spec = fixture.witness()?;
        assert!(!fixture.record(&spec)?.exact_replay);
        let mut expected = before.clone();
        expected.theorem_status = KERNEL_CHECKED.to_owned();
        assert_eq!(read_state(&fixture.store.conn, "THM-TEST")?, expected);
        assert!(fixture.record(&spec)?.exact_replay);
        assert_eq!(fixture.events()?, 2);
        assert_eq!(
            fixture
                .store
                .control_plane_counts()?
                .kernel_checked_claim_count,
            1
        );
        fixture.store.conn.execute("UPDATE theorem_identities SET kernel_result='Updated explanation' WHERE stable_id='THM-TEST'",[])?;
        assert_eq!(
            fixture
                .sync("metadata-after-evidence")?
                .kernel_checked_count,
            1
        );
        assert!(fixture.record(&spec).is_err());
        assert_eq!(fixture.events()?, 3);
        let raw:String = fixture.store.conn.query_row("SELECT reason FROM theorem_identity_events WHERE binding_key='kernel-evidence:fixture-evidence'",[],|row| row.get(0))?;
        let envelope: KernelEvidenceEnvelope = serde_json::from_str(&raw)?;
        assert_eq!(envelope.before, before);
        assert_eq!(envelope.after, expected);
        Ok(())
    }

    #[test]
    fn kernel_receipt_source_dependency_and_artifact_mutations_demote_projection() -> Result<()> {
        for path in [
            "proofs/verified/C900_Test.v",
            "proofs/theories/Prelude.v",
            "evidence/C900_Test.vo",
            "evidence/kernel.log",
        ] {
            let mut fixture = Fixture::new()?;
            fixture.sync("initial")?;
            fixture.record(&fixture.witness()?)?;
            let original = fs::read(fixture.tree.resolve(&fixture.root, path)?)?;
            let mut changed = original;
            changed.extend_from_slice(b"\n(* changed input *)\n");
            fs::write(fixture.tree.resolve(&fixture.root, path)?, changed)?;
            assert_eq!(
                fixture.sync("changed-input")?.kernel_checked_count,
                0,
                "{path}"
            );
            assert_eq!(
                read_state(&fixture.store.conn, "THM-TEST")?.kernel_result,
                "retained kernel narrative"
            );
            assert_eq!(fixture.events()?, 3);
        }
        Ok(())
    }

    #[test]
    fn kernel_receipt_project_edits_demote_and_old_sync_replay_rejects_changed_evidence()
    -> Result<()> {
        let mut fixture = Fixture::new()?;
        fixture.sync("initial")?;
        fixture.record(&fixture.witness()?)?;
        fixture.sync("checked-inventory")?;
        let old_spec = fixture.sync_spec("checked-inventory")?;
        let project = fixture.tree.root().join("_RocqProject");
        fs::write(
            &project,
            format!(
                "{}# changed namespace or warning-policy input\n",
                fs::read_to_string(&project)?
            ),
        )?;
        assert!(
            fixture
                .store
                .sync_theorem_inventory(
                    &fixture.root,
                    &fixture.tree,
                    &old_spec,
                    &toml::to_string(&old_spec)?
                )
                .is_err()
        );
        assert_eq!(fixture.sync("changed-project")?.kernel_checked_count, 0);
        assert_eq!(fixture.events()?, 4);
        Ok(())
    }

    #[test]
    fn kernel_receipt_rejects_incomplete_closure_nonzero_exit_false_statement_and_policy()
    -> Result<()> {
        for mutation in 0..16 {
            let mut fixture = Fixture::new()?;
            fixture.sync("initial")?;
            let before = read_state(&fixture.store.conn, "THM-TEST")?;
            let mut spec = fixture.witness()?;
            match mutation {
                0 => {
                    spec.witness.sources.remove(0);
                }
                1 => spec.witness.compile_exit_code = 1,
                2 => spec.witness.kernel_exit_code = 1,
                3 => spec.witness.declarations[0].statement = "Theorem fixture : False".to_owned(),
                4 => spec.witness.warning_policy = "unknown".to_owned(),
                5 => spec.witness.compile_command.push_str(" -vos"),
                6 => spec.witness.kernel_command.push_str(" -admit X"),
                7 => spec.witness.sources.push(spec.witness.sources[0].clone()),
                8 => spec.expected_kernel_result_sha256 = sha256_hex("wrong prestate"),
                9 => spec.witness.declarations[0]
                    .assumptions
                    .push("Hidden.Axiom".to_owned()),
                10 => spec.witness.kernel_log = spec.witness.compile_log.clone(),
                11 => {
                    fs::write(
                        fixture.root.join("evidence/C900_Test.vo"),
                        b"invalid object",
                    )?;
                    spec.witness.proof_object = fixture.file("evidence/C900_Test.vo")?;
                }
                12 => spec.witness.compile_command = "true verified/C900_Test.v -w +all".to_owned(),
                13 => {
                    spec.witness.compile_command =
                        spec.witness.compile_command.replace("+all", "@all")
                }
                14 => spec.witness.compile_command.push_str(" -w none"),
                15 => spec.witness.compile_command.push_str(" -w"),
                _ => unreachable!(),
            }
            assert!(fixture.record(&spec).is_err(), "mutation {mutation}");
            assert_eq!(read_state(&fixture.store.conn, "THM-TEST")?, before);
            assert_eq!(fixture.events()?, 1);
        }
        Ok(())
    }

    #[test]
    fn kernel_receipt_rejects_hidden_assumptions_warnings_and_checker_failure_logs() -> Result<()> {
        for (path, contents) in [
            (
                "evidence/assumptions.log",
                "Declaration: fixture\nAxioms:\nHidden.Axiom : True\nClosed under the global context\n",
            ),
            (
                "evidence/assumptions.log",
                "Declaration: fixture\nAxioms:\nVisible.Axiom : True\nHidden.Axiom : True\n",
            ),
            ("evidence/compile.log", "Warning: fatal diagnostic\n"),
            (
                "evidence/kernel.log",
                "Error: checker failure\nCONTEXT SUMMARY\n",
            ),
        ] {
            let mut fixture = Fixture::new()?;
            fixture.sync("initial")?;
            fs::write(fixture.root.join(path), contents)?;
            let mut spec = fixture.witness()?;
            if contents.contains("Visible.Axiom") {
                spec.witness.declarations[0].assumptions = vec!["Visible.Axiom".to_owned()];
            }
            assert!(fixture.record(&spec).is_err(), "{contents}");
            assert_eq!(fixture.events()?, 1);
        }
        Ok(())
    }

    #[test]
    fn assumption_scope_and_fatal_default_are_explicit() -> Result<()> {
        let mut fixture = Fixture::new()?;
        fixture.sync("initial")?;
        fs::write(
            fixture.root.join("evidence/assumptions.log"),
            "Declaration: fixture\nRocq < Axioms:\nVisible.Axiom :\n  forall predicate : Prop, predicate -> predicate\n",
        )?;
        let mut spec = fixture.witness()?;
        spec.witness.declarations[0].assumptions = vec!["Visible.Axiom".to_owned()];
        spec.witness.warning_policy = "fatal_default".to_owned();
        spec.witness.compile_command = spec.witness.compile_command.replace("+all", "+default");
        fixture.record(&spec)?;
        assert_eq!(
            fixture.sync("checked-default-policy")?.kernel_checked_count,
            1
        );
        Ok(())
    }

    #[test]
    fn source_parser_preserves_qualified_names_and_nested_comments() -> Result<()> {
        assert_eq!(
            source_commands(
                "(* outer (* nested *) *) From OpenGororoba Require Import Foo.Bar.\nTheorem foo (* rationale *) : True.(* note *) Proof. exact I. Qed."
            )?,
            [
                "From OpenGororoba Require Import Foo.Bar",
                "Theorem foo   : True",
                "Proof",
                "exact I",
                "Qed"
            ]
        );
        assert!(source_commands("(* unterminated").is_err());
        Ok(())
    }

    #[test]
    fn verification_refuses_a_recorded_proof_path_that_leaves_the_tree() -> Result<()> {
        let fixture = Fixture::new()?;
        fixture.store.conn.execute(
            "UPDATE theorems SET status='source_only' WHERE id='C900_Test'",
            [],
        )?;
        let intact = fixture
            .store
            .verify_control_plane_invariants(&fixture.root, Some(&fixture.tree))
            .map(|checks| checks.verified);
        assert!(intact.is_ok(), "{intact:?}");
        fixture
            .store
            .conn
            .execute_batch("PRAGMA foreign_keys=OFF;")?;
        fixture.store.conn.execute(
            "UPDATE theorems SET proof_path='proofs/../../outside.v' WHERE id='C900_Test'",
            [],
        )?;
        let error = fixture
            .store
            .verify_control_plane_invariants(&fixture.root, Some(&fixture.tree))
            .unwrap_err()
            .to_string();
        assert!(error.contains("refused"), "{error}");
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn inventory_rejects_a_symlinked_source_root() -> Result<()> {
        let fixture = Fixture::new()?;
        fs::rename(
            fixture.tree.root().join("theories"),
            fixture.root.join("retained-theories"),
        )?;
        std::os::unix::fs::symlink(
            fixture.root.join("retained-theories"),
            fixture.tree.root().join("theories"),
        )?;
        assert!(super::super::proof_inventory::load_proof_inventory(&fixture.tree).is_err());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn inventory_and_evidence_reject_symlink_paths() -> Result<()> {
        let fixture = Fixture::new()?;
        std::os::unix::fs::symlink(
            fixture.root.join("evidence/compile.log"),
            fixture.tree.root().join("theories/Symlink.v"),
        )?;
        assert!(super::super::proof_inventory::load_proof_inventory(&fixture.tree).is_err());
        std::os::unix::fs::symlink(
            fixture.root.join("evidence"),
            fixture.root.join("linked-evidence"),
        )?;
        assert!(
            local_file(
                EvidenceRoots::new(&fixture.root, &fixture.tree),
                "linked-evidence/compile.log"
            )
            .is_err()
        );
        Ok(())
    }
}
