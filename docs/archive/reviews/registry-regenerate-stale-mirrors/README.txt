Review record: registry: regenerate knowledge atoms and the claims mirror

Pull request 358, branch registry/regenerate-stale-mirrors. Tier T3:
workspace/review_tier.py reads T3 (4370 changed lines, nearly all
generated). knowledge-atoms verify and verify-registry-mirror-freshness
failed on main 574ce445 because no generator ran after the claim
mutations since 9c4fff0a. fabf2067 commits the output of
knowledge-atoms build and cargo run -p xtask --
registry-emit-all-mirrors, run on 574ce445; the sha256 of
registry/canonical/control_plane.sqlite3 is the same before and after.
43800ee5 changes the stale-mirror error of
verify-registry-mirror-freshness, which advised make registry-build (it
runs gororoba-db build, which AGENTS.md forbids), to name the mirror
emitter and make registry-export-markdown.

Both checks pass at head 43800ee5 on a Google Cloud build machine, and
cargo clippy on the changed binary passes with -D warnings; those runs
are diagnosis, and the hosted jobs are the evidence.

One brief with five claims (generated content only, generator-owned
files, commands named in the message exist and stay non-destructive, no
check pins the old text, commit style) went to agy (gemini-4-neon-low)
and to the free opencode route, where
opencode/nemotron-3.5-lightning-free answered.

Reader | Head | Result
--- | --- | ---
agy (gemini-4-neon-low) | 43800ee5 | claims 1 to 4 held; three findings below
opencode nemotron-3.5-lightning-free | 43800ee5 | claims 1 to 3 held; 4 and 5 not checked; the boundary below

Dispositions:
- Boundary: four narrative TOMLs carry "make registry-build
  registry-export-markdown", and governance_verify.rs requires that text
  in them; both readers name the conflict with AGENTS.md. Changing the
  text and the check together is a separate change.
- Refuted: conflict_markers.toml and lacunae.toml may be stale. The
  hosted validate-ci-registry runs validate-registry-integrity, which
  passed on 574ce445 and runs on this branch.
- Fixed at merge: both commit bodies exceed 72 columns. The branch is not
  rewritten (no force push); the squash commit carries a wrapped body.

Residual: no hosted job runs knowledge-atoms verify or the mirror
freshness check, so both sets go stale again after the next claim
mutation unless the mutation workflow or CI covers them.

The hosted Codex round is skipped under the owner ruling of 2026-12-18 (no
hosted Codex round until 2026-12-21).
