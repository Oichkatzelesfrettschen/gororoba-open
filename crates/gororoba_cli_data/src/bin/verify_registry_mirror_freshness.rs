use clap::Parser;
use std::{
    collections::BTreeSet,
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::tempdir;
use walkdir::WalkDir;

#[derive(Debug, Parser)]
#[command(name = "verify-registry-mirror-freshness")]
#[command(about = "Verify TOML-driven markdown mirrors are fresh using Rust emitters")]
struct Cli {
    #[arg(long, default_value = ".")]
    repo_root: PathBuf,
    #[arg(long, default_value = "registry/canonical/control_plane.sqlite3")]
    canonical_db: PathBuf,
    #[arg(long, default_value = "docs/generated")]
    out_dir: PathBuf,
    #[arg(long, default_value_t = false)]
    emit_legacy: bool,
    #[arg(long, action = clap::ArgAction::Set, default_value_t = true)]
    legacy_claims_sync: bool,
}

struct Job {
    command: &'static str,
    args: Vec<String>,
}

fn emitter_bin() -> Result<PathBuf, String> {
    let current = env::current_exe().map_err(|err| format!("current_exe: {}", err))?;
    let sibling = current.with_file_name("registry-emit");
    if sibling.exists() {
        return Ok(sibling);
    }
    Err(format!(
        "could not locate registry-emit next to {}",
        current.display()
    ))
}

fn run_job(bin: &Path, repo_root: &Path, job: &Job) -> Result<(), String> {
    let status = Command::new(bin)
        .arg(job.command)
        .args(&job.args)
        .current_dir(repo_root)
        .status()
        .map_err(|err| format!("spawn {}: {}", job.command, err))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{} failed with status {}", job.command, status))
    }
}

fn mirror_jobs(stage_root: &Path, out_dir: &Path, canonical_db: &Path) -> Vec<Job> {
    let stage_out = stage_root.join(out_dir);
    vec![
        Job {
            command: "insights-mirror",
            args: vec![
                "--canonical-db".into(),
                canonical_db.display().to_string(),
                "--output".into(),
                stage_out
                    .join("insights_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "claims-mirror",
            args: vec![
                "--canonical-db".into(),
                canonical_db.display().to_string(),
                "--output".into(),
                stage_out
                    .join("claims_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "bibliography-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("bibliography_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "experiments-mirror",
            args: vec![
                "--canonical-db".into(),
                canonical_db.display().to_string(),
                "--output".into(),
                stage_out
                    .join("experiments_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "theorems-mirror",
            args: vec![
                "--canonical-db".into(),
                canonical_db.display().to_string(),
                "--output".into(),
                stage_out
                    .join("theorems_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "roadmap-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("roadmap_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "todo-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("todo_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "next-actions-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("next_actions_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "requirements-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("requirements_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "knowledge-migration-plan-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("knowledge_migration_plan_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "navigator-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("navigator_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "entrypoint-docs-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("entrypoint_docs_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "markdown-governance-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("markdown_governance_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "claims-tasks-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("claims_tasks_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "claims-domains-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("claims_domains_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "claim-tickets-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("claim_tickets_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "external-sources-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("external_sources_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "research-narratives-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("research_narratives_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "book-docs-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("book_docs_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "docs-root-narratives-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("docs_root_narratives_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "data-artifact-narratives-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("data_artifact_narratives_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "reports-narratives-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("reports_narratives_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "docs-convos-mirror",
            args: vec![
                "--output".into(),
                stage_out
                    .join("docs_convos_registry_mirror.rs")
                    .display()
                    .to_string(),
            ],
        },
    ]
}

fn base_legacy_jobs(stage_root: &Path) -> Vec<Job> {
    vec![
        Job {
            command: "insights-legacy",
            args: vec![
                "--output".into(),
                stage_root
                    .join("crates/data_core/src/registry_mirrors/insights.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "experiments-legacy",
            args: vec![
                "--output".into(),
                stage_root
                    .join(
                        "crates/data_core/src/registry_mirrors/experiments_portfolio_shortlist.rs",
                    )
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "theorems-legacy",
            args: vec![
                "--output".into(),
                stage_root
                    .join("crates/data_core/src/registry_mirrors/theorems.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "roadmap-legacy",
            args: vec![
                "--output".into(),
                stage_root
                    .join("crates/data_core/src/registry_mirrors/roadmap.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "todo-legacy",
            args: vec![
                "--output".into(),
                stage_root
                    .join("crates/data_core/src/registry_mirrors/todo.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "next-actions-legacy",
            args: vec![
                "--output".into(),
                stage_root
                    .join("crates/data_core/src/registry_mirrors/next_actions.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "requirements-legacy",
            args: vec![
                "--repo-root".into(),
                stage_root.display().to_string(),
                "--audit-tools".into(),
                "registry/audit_tools.toml".into(),
            ],
        },
        Job {
            command: "navigator-legacy",
            args: vec![
                "--output".into(),
                stage_root
                    .join("crates/data_core/src/registry_mirrors/navigator.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "entrypoint-docs-legacy",
            args: vec!["--repo-root".into(), stage_root.display().to_string()],
        },
        Job {
            command: "bibliography-legacy",
            args: vec![
                "--output".into(),
                stage_root
                    .join("crates/data_core/src/registry_mirrors/bibliography.rs")
                    .display()
                    .to_string(),
            ],
        },
    ]
}

// docs/external_sources/*.md belong to `provenance export-external-sources`, which
// `provenance verify-external-sources` checks, so no legacy job writes them.
fn claims_sync_legacy_jobs(stage_root: &Path, repo_root: &Path) -> Vec<Job> {
    vec![
        Job {
            command: "claims-matrix-legacy",
            args: vec![
                "--output".into(),
                stage_root
                    .join("crates/data_core/src/registry_mirrors/claims_evidence_matrix.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "claims-tasks-legacy",
            args: vec![
                "--output".into(),
                stage_root
                    .join("crates/data_core/src/registry_mirrors/claims_tasks.rs")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "claims-domains-legacy",
            args: vec!["--repo-root".into(), stage_root.display().to_string()],
        },
        Job {
            command: "claim-tickets-legacy",
            args: vec!["--repo-root".into(), stage_root.display().to_string()],
        },
        Job {
            command: "research-narratives-legacy",
            args: vec!["--repo-root".into(), stage_root.display().to_string()],
        },
        Job {
            command: "docs-root-narratives-legacy",
            args: vec!["--repo-root".into(), stage_root.display().to_string()],
        },
        Job {
            command: "data-artifact-narratives-legacy",
            args: vec![
                "--repo-root".into(),
                stage_root.display().to_string(),
                "--artifact-index".into(),
                repo_root
                    .join("registry/artifact_scrolls.toml")
                    .display()
                    .to_string(),
            ],
        },
        Job {
            command: "monograph-legacy",
            args: vec!["--repo-root".into(), stage_root.display().to_string()],
        },
        Job {
            command: "reports-narratives-legacy",
            args: vec!["--repo-root".into(), stage_root.display().to_string()],
        },
        Job {
            command: "docs-convos-legacy",
            args: vec!["--repo-root".into(), stage_root.display().to_string()],
        },
    ]
}

fn collect_stage_files(stage_root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for entry in WalkDir::new(stage_root) {
        let entry = entry.map_err(|err| format!("walk {}: {}", stage_root.display(), err))?;
        if entry.file_type().is_file() {
            let relative = entry
                .path()
                .strip_prefix(stage_root)
                .map_err(|err| format!("strip prefix {}: {}", entry.path().display(), err))?;
            files.push(relative.to_path_buf());
        }
    }
    files.sort();
    Ok(files)
}

// .gitignore denies *.md and re-admits named paths, so a legacy output that git does not track has no
// checked-in copy to compare; mirror-job outputs keep the full comparison.
fn legacy_skip(
    emit_legacy: bool,
    mirror_outputs: &BTreeSet<PathBuf>,
    tracked: &BTreeSet<PathBuf>,
    relative: &Path,
) -> bool {
    emit_legacy && !mirror_outputs.contains(relative) && !tracked.contains(relative)
}

// -C names the repository, so an inherited GIT_DIR, GIT_WORK_TREE or GIT_INDEX_FILE must not redirect git.
fn git_stdout(repo_root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .map_err(|err| {
            format!(
                "run git {} in {}: {}",
                args.join(" "),
                repo_root.display(),
                err
            )
        })?;
    if !output.status.success() {
        return Err(format!(
            "git {} in {} exited with {}",
            args.join(" "),
            repo_root.display(),
            output.status
        ));
    }
    Ok(output.stdout)
}

// git ls-files lists paths relative to the directory it runs in, so the tracked set matches the
// stage-relative paths only when repo_root is the work-tree top level.
fn tracked_paths(repo_root: &Path) -> Result<BTreeSet<PathBuf>, String> {
    let repo_root = &repo_root
        .canonicalize()
        .map_err(|err| format!("canonicalize {}: {}", repo_root.display(), err))?;
    let top = git_stdout(repo_root, &["rev-parse", "--show-toplevel"])?;
    let top = String::from_utf8(top).map_err(|err| format!("git top level is not UTF-8: {err}"))?;
    let top = PathBuf::from(top.strip_suffix('\n').unwrap_or(&top))
        .canonicalize()
        .map_err(|err| format!("canonicalize git top level: {err}"))?;
    if top != *repo_root {
        return Err(format!(
            "--repo-root {} is not the git top level {}",
            repo_root.display(),
            top.display()
        ));
    }
    git_stdout(repo_root, &["ls-files", "-z"])?
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| {
            String::from_utf8(path.to_vec())
                .map(PathBuf::from)
                .map_err(|err| format!("tracked path is not UTF-8: {err}"))
        })
        .collect()
}

fn compare_stage_to_repo(
    stage_root: &Path,
    repo_root: &Path,
    skip: &dyn Fn(&Path) -> bool,
) -> Result<(Vec<PathBuf>, usize), String> {
    let mut stale = Vec::new();
    let mut skipped = 0;
    for relative in collect_stage_files(stage_root)? {
        if skip(&relative) {
            skipped += 1;
            continue;
        }
        let staged = stage_root.join(&relative);
        let actual = repo_root.join(&relative);
        let staged_bytes =
            fs::read(&staged).map_err(|err| format!("read {}: {}", staged.display(), err))?;
        let actual_bytes = fs::read(&actual).unwrap_or_default();
        if staged_bytes != actual_bytes {
            stale.push(relative);
        }
    }
    Ok((stale, skipped))
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    for entry in WalkDir::new(src) {
        let entry = entry.map_err(|err| format!("walk {}: {}", src.display(), err))?;
        let relative = entry
            .path()
            .strip_prefix(src)
            .map_err(|err| format!("strip prefix {}: {}", entry.path().display(), err))?;
        let target = dst.join(relative);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target)
                .map_err(|err| format!("mkdir {}: {}", target.display(), err))?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)
                    .map_err(|err| format!("mkdir {}: {}", parent.display(), err))?;
            }
            fs::copy(entry.path(), &target).map_err(|err| {
                format!(
                    "copy {} -> {}: {}",
                    entry.path().display(),
                    target.display(),
                    err
                )
            })?;
        }
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let cli = Cli::parse();
    let repo_root = cli
        .repo_root
        .canonicalize()
        .map_err(|err| format!("canonicalize {}: {}", cli.repo_root.display(), err))?;
    let stage_dir = tempdir().map_err(|err| format!("tempdir: {}", err))?;
    let stage_root = stage_dir.path();
    let bin = emitter_bin()?;

    for job in mirror_jobs(stage_root, &cli.out_dir, &cli.canonical_db) {
        run_job(&bin, &repo_root, &job)?;
    }

    let mirror_outputs: BTreeSet<PathBuf> = collect_stage_files(stage_root)?.into_iter().collect();
    let tracked = if cli.emit_legacy {
        tracked_paths(&repo_root)?
    } else {
        BTreeSet::new()
    };

    if cli.emit_legacy {
        copy_dir_recursive(
            &repo_root.join("registry/knowledge/artifacts"),
            &stage_root.join("registry/knowledge/artifacts"),
        )?;
        for job in base_legacy_jobs(stage_root) {
            run_job(&bin, &repo_root, &job)?;
        }
        if cli.legacy_claims_sync {
            for job in claims_sync_legacy_jobs(stage_root, &repo_root) {
                run_job(&bin, &repo_root, &job)?;
            }
        }
    }

    let skip = |relative: &Path| legacy_skip(cli.emit_legacy, &mirror_outputs, &tracked, relative);
    let (stale, skipped) = compare_stage_to_repo(stage_root, &repo_root, &skip)?;
    if skipped > 0 {
        println!("skipped {skipped} untracked legacy outputs");
    }
    if stale.is_empty() {
        println!("OK: generated registry/control-plane mirrors are fresh.");
        return Ok(());
    }

    eprintln!(
        "ERROR: generated registry/control-plane mirrors are stale. Regenerate with `cargo run -p xtask -- registry-emit-all-mirrors` (after `provenance export-control-plane`), or the full `MARKDOWN_EXPORT=1 make registry-export-markdown`. Never run `gororoba-db build` for this: it drops claim transition history."
    );
    for path in stale {
        eprintln!("{}", path.display());
    }
    Err("stale mirrors detected".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, relative: &str, bytes: &[u8]) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(path, bytes).expect("write");
    }

    #[test]
    fn untracked_legacy_outputs_are_skipped_and_the_rest_compared() {
        let stage = tempdir().expect("stage");
        let repo = tempdir().expect("repo");
        put(stage.path(), "mirror/absent.rs", b"m");
        put(stage.path(), "docs/untracked.md", b"u");
        put(stage.path(), "docs/tracked_stale.md", b"new");
        put(stage.path(), "docs/tracked_fresh.md", b"same");
        put(repo.path(), "docs/tracked_stale.md", b"old");
        put(repo.path(), "docs/tracked_fresh.md", b"same");
        let mirror_outputs: BTreeSet<PathBuf> = [PathBuf::from("mirror/absent.rs")].into();
        let tracked: BTreeSet<PathBuf> = [
            PathBuf::from("docs/tracked_stale.md"),
            PathBuf::from("docs/tracked_fresh.md"),
        ]
        .into();
        let skip = |relative: &Path| legacy_skip(true, &mirror_outputs, &tracked, relative);
        let (stale, skipped) =
            compare_stage_to_repo(stage.path(), repo.path(), &skip).expect("compare");
        assert_eq!(
            stale,
            vec![
                PathBuf::from("docs/tracked_stale.md"),
                PathBuf::from("mirror/absent.rs"),
            ]
        );
        assert_eq!(skipped, 1);

        let no_legacy = |relative: &Path| legacy_skip(false, &mirror_outputs, &tracked, relative);
        let (stale, skipped) =
            compare_stage_to_repo(stage.path(), repo.path(), &no_legacy).expect("compare");
        assert_eq!(
            stale,
            vec![
                PathBuf::from("docs/tracked_stale.md"),
                PathBuf::from("docs/untracked.md"),
                PathBuf::from("mirror/absent.rs"),
            ]
        );
        assert_eq!(skipped, 0);
    }

    #[test]
    fn legacy_jobs_leave_external_sources_to_the_provenance_exporter() {
        let stage = tempdir().expect("stage");
        let commands: Vec<&str> = base_legacy_jobs(stage.path())
            .into_iter()
            .chain(claims_sync_legacy_jobs(stage.path(), stage.path()))
            .map(|job| job.command)
            .collect();
        assert!(!commands.contains(&"external-sources-legacy"));
        assert!(commands.contains(&"claim-tickets-legacy"));
    }

    #[test]
    fn tracked_paths_refuses_a_root_below_the_top_level() {
        let repo = tempdir().expect("repo");
        let root = repo.path().canonicalize().expect("canonical root");
        let git = |args: &[&str]| {
            let status = Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(args)
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .env_remove("GIT_INDEX_FILE")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .status()
                .expect("run git");
            assert!(status.success(), "git {args:?}");
        };
        git(&["init", "-q"]);
        put(&root, "docs/tracked.md", b"t");
        put(&root, "docs/untracked.md", b"u");
        git(&["add", "-f", "docs/tracked.md"]);
        let tracked = tracked_paths(&root).expect("tracked");
        assert_eq!(tracked, [PathBuf::from("docs/tracked.md")].into());
        let below = root.join("docs");
        assert!(tracked_paths(&below).is_err());
    }
}
