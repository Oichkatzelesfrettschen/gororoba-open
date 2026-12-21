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
same filter, also holds 176 lines; its count of 151 kept only docs/ and reports/ paths, so it left out ten
untracked legacy .rs outputs under crates/data_core/src/registry_mirrors/, data/artifacts/, curated/, data/csv/,
root README.md and root REQUIREMENTS.md.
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
