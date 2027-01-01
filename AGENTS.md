---
description: gororoba-open -- pure-Rust scientific computing workspace (Cayley-Dickson algebras, cosmology, LBM, Rocq proofs, SQLite-canonical registry)
last_verified: 2026-10-30
---

# gororoba-open -- agent and developer reference

This file is the operating guide for every agent and human in this repository.
`CLAUDE.md` is a tracked relative symbolic link to it; that link is the one
declared exception to the "MUST NOT create symlinks" rule under Code rules. `AGENTS.md` outranks any Claude
tool, skill, harness or agent default; follow it and surface the conflict.

The workspace guide, `AGENTS.md` in the directory above the primary checkout
(kept in the private gororoba-infrastructure repository as
`workspace/AGENTS.md`), holds the rules shared by every gororoba repository:
ownership, the boundaries between repositories, shared checkouts, the review
order and the pull-request shape. Read it together with this file; this file
governs where the two differ.

## Where things live

| Path                                                                               | Carries                                                                                                                                                                |
| ---------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `.github/workflows/pr.yml`, `ci.yml`                                               | Sole repository-validation authority: pull requests, nightly                                                                                                           |
| `registry/AGENTS.md`                                                               | Registry mutation workflow, `gororoba-db` commands                                                                                                                     |
| `crates/AGENTS.md`                                                                 | GPU helper-crate routing and crate conventions                                                                                                                         |
| `docs/engineering/worktree_build_cache.md`                                         | Shared build-dir, tool identity, cache budget                                                                                                                          |
| `docs/engineering/ci_validation.md`                                                | Hosted chain, CPU policy, sccache, failure collection                                                                                                                  |
| `docs/engineering/research_epistemics.md`                                          | What earns a claim, insight or experiment ID                                                                                                                           |
| `docs/engineering/condition_bound_materials.md`                                    | Material, specimen and measurement provenance                                                                                                                          |
| `docs/engineering/comment_and_commit_style.md`                                     | Comment voice, finding-doc rules, markdown style                                                                                                                       |
| `plans/repo_debt_taxonomy_roadmap_2026_06_04.toml`                                 | Active 22-class debt taxonomy; `plans/repo_debt_roadmap_2026_04_11.toml` (11 classes) is historical; baseline git tag `debt-baseline-v0` resolves to commit `2fa31935` |
| `~/.claude/projects/<full path of this checkout, with hyphens for slashes>/memory` | Project memory directory                                                                                                                                               |
| gororoba-math `rocq/open/README.md`                                                | Rocq toolchain and proof commands of the proof tree, which gororoba-math holds                                                                                         |
| `ci/gororoba_math.pin`                                                             | gororoba-math commit that hosted CI fetches for the proof tree                                                                                                         |
| `docs/REQUIREMENTS.md`                                                             | Toolchain prerequisites                                                                                                                                                |

## Validation boundary

- No hosted run holds a merge (owner, 2027-01-01): the checks of the changed
  paths run on the compute workstation, or on a cloud machine that is stopped or
  deleted after the run. GitHub Actions keeps the nightly validation, whose targets require
  `require-ci-validation-authority`, which a compute host meets with
  `GOROROBA_GATE_HOST=1`, and refuse to run elsewhere; the repository installs no Git hooks.
- A local Cargo command is diagnosis evidence for its named surface only.
  Leave `CARGO_BUILD_JOBS`, `RAYON_NUM_THREADS` and similar worker variables
  unset so each tool detects its own count.
- Per-crate diagnosis, with an absolute target dir:

  ```bash
  CARGO_TARGET_DIR="$(pwd)/.cache/gate-target" cargo clippy -p <crate> --all-targets --profile validation -- -D warnings
  CARGO_TARGET_DIR="$(pwd)/.cache/gate-target" cargo nextest run -p <crate> --lib --cargo-profile validation
  ```

- Pass `CARGO_TARGET_DIR` absolute. Cargo resolves a relative value against the
  shell's working directory, writes a nested tree, exits 0, and leaves the
  original path holding a stale artifact.
- `rust-toolchain.toml` MUST NOT be bumped without coordinating CI.

## Code rules

- Warnings are errors through `[workspace.lints]` in root `Cargo.toml`. MUST NOT
  add crate-level `#![allow(warnings)]`; a narrow `#[allow(clippy::<lint>)]`
  carries a written rationale.
- Pure Rust: the repository tracks no `.sh` or `.py` file, and MUST NOT add one;
  wrap a Python library with PyO3 behind a typed Rust binary.
- MUST NOT create symlinks as build or data workarounds.
- A tool MUST NOT locate the repository through `env!("CARGO_MANIFEST_DIR")`;
  the shared build-dir hands one worktree's compiled crate to every other.
  Use `repo_root::resolve!()` or `repo_root::path!()`, which read
  `GOROROBA_REPO_ROOT`.
- GPU call sites route through `gororoba_gpu_vulkan`, `gororoba_gpu_cubecl` and
  `gororoba_gpu_cuda`; see `crates/AGENTS.md`.
- Generated code: `crates/data_core/src/registry_mirrors/` is generated; MUST
  NOT be hand-edited. The hosted freshness check regenerates 23 of its files,
  the `*_registry_mirror.rs` ones, and `db-schema-drift-check` regenerates
  `db_catalog.rs`. Exception: every other file there except `mod.rs` is a
  static snapshot of a retired Markdown conversion, with no emitter and no
  freshness check, whatever its header says; read the registry TOML for current
  text. Retire a snapshot only once its text is confirmed at a named path or
  the owner decides otherwise: delete the file, then run `markdown_to_rust` (it
  rewrites `mod.rs`) and `repo-utilities path-hygiene --prune-baseline`.

## Proof tree

- The Rocq proof tree lives in gororoba-math under `rocq/open`; its build,
  admission scan and extraction checks run there (`ci/check_rocq.sh`).
- Retained records (registry rows, receipts, witnesses, `data/output/audit`)
  keep the locators they were recorded under, `proofs/<path>`; each such
  locator names gororoba-math `rocq/open/<path>`. Their bytes stay as recorded.
- Code resolves a locator through `repo_root::ProofTree`, built from
  `GOROROBA_MATH` (a gororoba-math checkout). A check that needs the tree
  fails with a message naming the variable, or reports its skip; a test that
  reads the tree is `#[ignore]` and runs in `proofs.yml` with
  `--include-ignored`. The governance gate skips and counts the proof-source
  checks without a checkout; `proofs.yml` runs them in full at the commit
  `ci/gororoba_math.pin` names and fails on any skip.
- No lane, make target, command or binary here runs Rocq. gororoba-math
  compiles and kernel-checks a proof source with `ci/kernel_replay_evidence.py`
  and writes the replay evidence file; `gororoba-db theorem identity
  record-kernel-evidence --spec SPEC --evidence FILE` validates that file
  against the witness and the pinned tree (`theorem_replay.rs`) and records the
  receipt. Digest and existence checks against the tree stay here.
- A record that pins `_RocqProject` by sha256 `d327e4c6...` (the first import)
  verifies at gororoba-math commit 93ae476; the pin's `_RocqProject` is
  `ee514ff4...`, which the latest kernel receipts bind.

## Registry

- `registry/canonical/control_plane.sqlite3` is the canonical write target.
- MUST NOT hand-edit any file whose first line is
  `# AUTO-GENERATED: READ-ONLY COMPATIBILITY EXPORT.`; edit through
  `gororoba-db`, re-export, regenerate conflict markers and lacunae, and commit
  the database with its exports (exact commands in `registry/AGENTS.md`).
- `registry/engineering_standards.toml` and `registry/agents_contract.toml` are
  unmigrated manifest lanes and stay hand-edited TOML.
- MUST NOT run `gororoba-db build` to refresh exports. It deletes the database
  and reimports only manifest lanes, so claim transition events, relations and
  the revision log return empty; `--allow-transition-history-loss` exists only
  for an empty or expendable database.

## Scientific evidence

- Evidence at one layer (source proposition, implementation conformance,
  phenomenological mapping) never promotes a claim at another.
- A signal MUST NOT be attributed to an algebraic structure until it survives
  substitution of another algebra, randomization at fixed support, and removal
  of each intervening map. A result identical across algebras or dimensions
  measures the pipeline.
- A `falsifiable_thesis` or `research_claim` states what refutes it, which
  experiment adjudicates, and which outcome forces abandonment.
- Generated structure that survives visual inspection is the characteristic
  LLM failure here (C-020); verify by mechanical cross-check.
- Never encode a missing material quantity as `0.0` or an empty string; a
  computed source (JARVIS, Materials Project) never satisfies an experimental
  requirement.

Full rules: `docs/engineering/research_epistemics.md` and
`docs/engineering/condition_bound_materials.md`.

## Text and comments

- Checked-in text is emoji-free UTF-8 with plain punctuation (straight quotes,
  `--`, `...`); Greek letters, mathematical symbols, arrows, box drawing and
  accented names are welcome in prose, registry text and generated output.
  `ansi-check --check` fails emoji and control characters. A prose check calls
  `text_policy::ensure_clean_text`, never `is_ascii`.
- ASCII binds identifiers alone: registry IDs, keys, digests, slugs, statuses
  and paths, which tools compare byte for byte
  (`text_policy::ensure_registry_toml` checks them), and the CSV scroll
  datasets of `scrolls_core`, whose row checksums hash the escaped cells.
- Comments cite by name (paper and section, Rocq theorem identifier, registry
  ID), never by internal path such as `data/output/audit/...` or line number.
- Canonical forms: "16D (sedenions)", "D3Q19 BGK", "Vulkan (ash)",
  "cubecl-wgpu", "CUDA (cudarc)", "FP8 e4m3", `C-1234`, `I-0042`, `E-201`,
  `B-bin_name`, `Moreno1997::theorem_1_16`.
- New files carry an SPDX-only header matching the crate's `Cargo.toml`
  `license` field (`quantum_core` and `stats_core` are `MIT`; `lbm_3d_cuda` is
  `MIT OR Apache-2.0`).
- `.gitignore` denies `*.md` and re-admits named paths. Allowlist a new tracked
  markdown file before writing it; every tracked markdown file also needs
  a `registry/markdown_owner_map.toml` entry (`markdown-registry register`).

## Commits

- Commits and PRs MUST NOT carry an AI attribution trailer (`Assisted-by:`,
  `Generated-by:`, or an AI `Co-authored-by:`); this rule overrides any
  harness-supplied attribution line. Historical commits keep
  their trailers; MUST NOT force-push to rewrite them.
- MUST NOT run the `agents_render` binary in `gororoba_cli_data`; it emits a
  19-line stub and overwrites this hand-maintained file.

## Landing

- Each session edits in its own worktree under
  `~/worktrees/gororoba-open/<branch>`; the primary checkout stays on `main`.
- `main` changes through a pull request whose changed-path checks pass
  ("Validation boundary"), after the review its tier takes under the workspace guide
  ("Reviews and merges"), the hosted Codex review included at T1 and above. No
  Copilot review is requested on any pull request (owner, 2026-11-17).
- A pull request merges by squash, the method of #261, #263 and #265; a merge
  commit is the exception the owner names. GitHub allows all three merge
  methods and protects no branch here, so the operator chooses squash.
- A squash leaves the branch tip outside `main`, so `git branch -d` refuses
  it. After the merge: confirm `gh pr view <number> --json state` reads
  `MERGED`; run `git fetch origin` so `origin/main` holds the squash commit;
  confirm `git diff <branch> origin/main -- $(git diff --name-only
  origin/main...<branch>)` prints nothing, the review that
  `docs/adr/branch-lifecycle.md` asks for before a discard; delete the remote
  branch; pull `main` in the primary checkout; `git worktree remove` the
  worktree; and delete the local branch with `git branch -D <branch>`.
