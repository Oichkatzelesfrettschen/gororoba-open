Prediction record: legacy mirror comparison over tracked paths

Written 2026-12-21 before the run. Owner decision of 2026-12-21 (question tool): the legacy form of
verify-registry-mirror-freshness compares tracked paths only.

Mechanism: with --emit-legacy, a staged file that no mirror job wrote and that git does not track in the
checkout is skipped; every mirror-job output keeps the full comparison, a missing file still reading as empty.

Inputs: a fresh clone of origin/main at the base commit and of the branch head, on a Google Cloud build
machine, with verify-registry-mirror-freshness and registry-emit built from the head.
Command: verify-registry-mirror-freshness --out-dir crates/data_core/src/registry_mirrors --emit-legacy
--legacy-claims-sync true

Predictions:
P1. On the base, the legacy form lists 151 stale paths (measured 2026-12-20).
P2. On the head, the legacy form lists exactly the 29 tracked divergent paths of that measurement and
    reports 122 untracked legacy outputs skipped.
P3. On the head, the hosted form (without --emit-legacy) exits 0, as on the base.
P4. The unit test passes: a mirror output absent from the repo is stale, an untracked legacy output is
    skipped, a tracked legacy output with other bytes is stale, and an equal one is fresh.
Against: P2 fails if any untracked path is still listed, if a tracked path disappears from the list, or if
the skipped count differs from 122; P3 fails on any nonzero exit.

Outcome (2026-12-21, a Google Cloud build machine; base 024b3ffe and head 25638d16 in clean worktrees, the base
checker built from the base, the head checker from the head):

P1 failed as written: the base legacy form lists 176 paths, not 151. The 2026-12-20 output, read again with the
same filter, also holds 176 lines; its count of 151 kept only docs/ and reports/ paths, so it left out 25:
10 legacy .rs outputs under crates/data_core/src/registry_mirrors/ (bibliography.rs, insights.rs and eight more,
none of them a *_registry_mirror.rs file), 10 under data/artifacts/, 2 under curated/, 1 under data/csv/, and root
README.md and REQUIREMENTS.md. Of the 25, root README.md is tracked, so the untracked count is 122 + 24 = 146 and
the tracked count 29 + 1 = 30. The count of 151 in the registry-hosted-freshness-checks record carries the same
filter.
P2 failed on its counts and held on its mechanism: the head lists 30 paths and skips 146. git ls-files over the
base list gives 30 tracked and 146 untracked, and the head list equals the tracked subset line for line, so no
untracked path stays listed and no tracked path disappears. The 30th tracked path is root README.md, which the
docs/ and reports/ filter missed.
P3 held: the hosted form exits 0 on base and head.
P4 held: cargo test -p gororoba_cli_data --bin verify-registry-mirror-freshness, 1 passed; cargo clippy
-p gororoba_cli_data --all-targets --profile validation -D warnings passed.

The 30 tracked divergent paths, the owner's work list: README.md; docs/EXCEPTIONAL_COSMOLOGY.md,
docs/GRAND_SYNTHESIS.md, docs/GRAND_SYNTHESIS_PLAN.md, docs/NAVIGATOR.md, docs/SEDENION_GRAVASTAR_EQUIVALENCE.md;
23 files under docs/external_sources/; docs/tickets/TICKET_PIONEER_FLYBY_FRACTAL_BRIDGE.md.

Formatting: the build machine's stable rustfmt wraps two closures of this change at max_width 100; those wraps
are applied. Its other differences (governance_verify.rs, synthesis_execution_contract.rs,
zd_spectral/dimension.rs) predate the change and come from nightly-only options in rustfmt.toml.

Review (tier T2, workspace/review_tier.py: 137 changed lines; brief in local/reviews/registry-legacy-tracked-only/):
agy gemini-4-neon-low and opencode muse-ember-1.1-free on f11acde3. Dispositions:
- Fixed: a --repo-root below the work-tree top level made git ls-files list subdirectory-relative paths, so tracked
  legacy outputs would be skipped; tracked_paths now refuses a root that is not the top level (opencode).
- Fixed: a non-UTF-8 tracked name was decoded lossily and could never match; it now fails the run (both).
- Fixed: the unit test re-declared the skip rule without the --emit-legacy gate; main and the test now share
  legacy_skip, and the test checks both settings and the skipped count (both).
- Fixed: the comment read as if .gitignore keeps all generated Markdown untracked; it now states the deny-and-re-admit
  rule (opencode).
- Fixed: the record named 12 of the 25 paths the earlier count left out; it now counts all 25 (opencode).
- Fixed: the stage tree was walked twice; compare_stage_to_repo returns the skipped count (agy).
- Boundary: a checkout without git now fails the legacy form; the comparison needs git's index, and the hosted
  form never calls git (opencode).
- Boundary: files copied from registry/knowledge/artifacts count as skipped when untracked; they equal their source,
  so no verdict changes (opencode).
- Boundary: no check asserts that mirror outputs and legacy outputs are disjoint; a collision keeps the full
  comparison, so it fails closed (both).

Recheck after the fixes (2026-12-21, same build machine, head a6548dc4): cargo test -p gororoba_cli_data --bin
verify-registry-mirror-freshness, 2 passed (the skip rule under both --emit-legacy settings, and the refusal of a
root below the git top level); clippy -D warnings passed; the hosted form exits 0; the legacy form lists the same 30
tracked paths and prints "skipped 146 untracked legacy outputs". A run with --repo-root docs stops earlier, in the
mirror jobs ("read registry/insights.toml: No such file or directory"), so the git-root refusal is evidenced by the
unit test, not by that run.

Second review round (agy gemini-4-neon-low on f11acde3..a6548dc4, brief local/reviews/registry-legacy-tracked-only/brief-delta.md):
claims 1, 2, 3 and 5 held. Dispositions:
- Fixed: the git-root test inherited GIT_DIR, GIT_WORK_TREE and the global ignore rules; it now clears them, ignores
  global and system config, and adds with -f.
- Fixed: tracked_paths relied on its caller to canonicalize the root; it canonicalizes it.
- Fixed: trim_end stripped any trailing whitespace from the top level; only the newline goes.
A rerun with GIT_DIR=/nonexistent then failed the git-root test, since git_stdout kept the inherited variables, so
an inherited GIT_DIR would have redirected tracked_paths too; git_stdout now clears them. At ba84aa04 the two tests
pass with and without GIT_DIR=/nonexistent, and clippy -D warnings passes.

make integrity: it passed --out-dir docs/generated, where git tracks none of the 23 *_registry_mirror.rs files the
mirror jobs write, so its run listed 53 paths, the 30 tracked divergences and 23 missing mirror files. It now passes
crates/data_core/src/registry_mirrors, the directory of the hosted lane; at ba84aa04 that invocation lists the same 30
paths and skips 146. The hosted form exits 0.

The hosted Codex round is not requested: the owner's ruling of 2026-12-18 holds Codex reviews until 2026-12-21
(Pacific), and the review ran at 2026-12-20 Pacific, so the free reader pair stands as the review.

Mutation-workflow rule (owner decision, 2026-12-21, question tool: "One target"): registry/AGENTS.md step 2 names make
registry-export-markdown in place of the export and registry-integrity steps, and the architecture guide's batch
sentence names the same target; registry/knowledge_sources.toml carries the two files' new digests (generator run on
the build machine; markdown-registry verify-all and governance-verify validate-all exit 0). Tier T3 (a rule's
meaning): agy gemini-4-neon-low and opencode muse-ember-1.1-free on df024c54, brief
local/reviews/registry-legacy-tracked-only/brief-rule.md. Both confirmed claims 1 to 5. Dispositions:
- Fixed: "follow steps 2-4 afterwards" under Typed contracts named a step that no longer exists (both).
- Fixed: step 2 listed four stages "in that order" and left out registry-refresh and the evidence-provenance stage;
  it now names the first and last stages and what runs between them (opencode).
- Fixed: "every derived set" overclaimed, since the execution-planning builder that the hosted lane also verifies
  runs outside the target; step 2 reads "the derived sets" (opencode, hypothesis confirmed against Makefile
  registry-build-execution-planning).
- Boundary: step 3 now asks for every file the target regenerated, which by reference includes lanes the old
  enumeration did not name; that is the owner's chosen one-target route (opencode).
- Boundary: after an export the TOMLs are newer than the database file, so make registry-build would fire gororoba-db
  build; the export target never calls it, and the trap predates this change (opencode).

Further readers (owner, 2026-12-21, question tool): none beyond the pair.

Last review (Advisor, on 78230c74) and its dispositions:
- Survives: run the target the rule now names. Prediction (recorded before the run): make registry-export-markdown at
  78230c74 in a clean worktree exits 0 and leaves git status empty; tracked changes would count against it. Measured on
  the build machine: exit 0, 23 of 23 mirrors emitted, and five tracked files changed, so the prediction failed.
  The same run at origin/main b8c6198f changes the same five files, so the change is not this branch's:
  - registry/canonical/control_plane.sqlite3: one run of the target appends two rows to control_plane_runs (970 to
    972); every other table's rows are unchanged, so the database changes on every run;
  - registry/markdown_governance.toml and its mirror: two manual narratives merged since the last regeneration
    (document count 168 to 170) renumber every later MDG entry;
  - registry/knowledge/derivation_steps.toml and proof_skeletons.toml: claim lists that lag the canonical claims
    (C-1799 to C-1803 appear).
  The hosted lane passes on both commits because it runs knowledge-atoms verify and the mirror freshness check, not
  this target. Step 2's sentence "the hosted lane fails when the knowledge atoms or the mirrors are stale" claimed
  more than that; it now states the per-run append and that a derived TOML lagging the database or the document tree
  can pass the lane. Regenerating the drift on main is outside this branch.
- Survives: commit this record before the merge, then merge against the head CI reads.
- Checked: git diff origin/main...HEAD holds no pool-row identifier; make -n registry-export-markdown calls
  gororoba-db build zero times.

Delta review of the step-2 correction (agy gemini-4-neon-low, 78230c74..7ea33cbd, brief
local/reviews/registry-legacy-tracked-only/brief-export-measure.md): all five claims held with file and line evidence
(the run-row insert in the provenance store, the hosted lane's validate-registry targets, the step 2 and 3 wording,
the single DOC-0147 hunk of knowledge_sources.toml, and no private fact); no further defect.

Hosted Codex round: the hold ended on 2026-12-21 (Pacific), so the round was requested on 6d6578fb after the PR left
draft; Codex reported no major issues on that commit (review summary state completed, no findings). This entry is the
only change after it.
