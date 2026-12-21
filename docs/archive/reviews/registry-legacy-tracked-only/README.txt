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
