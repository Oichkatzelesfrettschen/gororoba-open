---
description: Hosted validation chain, CPU policy, sccache, failure collection, and audit lanes
last_verified: 2027-01-01
status: active
---

# CI validation

Root `AGENTS.md` states where repository validation runs. This document carries the hosted-job policies and the audit-lane table.

## Hosted CPU policy and failure collection

- **Hosted jobs use every process-visible CPU**. Each Rust-bearing job detects
  its own count and passes that exact value to Cargo, nextest, Rayon, Rust test
  harnesses, and Make. Do not divide, clamp, substitute physical cores, infer a
  RAM budget, provide a fallback count, or add CPU-safety serialization groups.
  Local non-validation commands leave worker variables unset so each tool uses
  its native automatic detection. A one-device GPU exclusion may serialize
  access to that declared device.
- **Hosted validation collects independent failures**. Use Cargo and Make
  keep-going modes, nextest no-fail-fast mode, independent workflow leaves, and
  one final aggregate verdict. A failed check must not suppress another check
  whose inputs and tools remain available. The Rust matrix separates Clippy,
  deterministic light-package shards, and heavy-profile tests at job level.
  Packages with very large explicit binary inventories use deterministic target
  shards plus one library/integration-test shard.
  General correctness shards use Cargo's `test` profile; optimized scientific
  audits retain their validation or parity profiles.

## sccache

- Hosted Rust matrix jobs use sccache 0.15.0 with a bounded local compiler
  cache. Every shard restores the same content-addressed archive. The first
  selected test shard publishes one updated archive after successful validation;
  the archive retains that shard's compiled dependency subset for later runs.
  One archive operation replaces per-compile GitHub cache writes, which hit
  the service rate limit when shards ran concurrently. Per-shard target archives
  remain prohibited because duplicated dependencies evict useful caches.
  Each shard retains JSON statistics and allowlisted write-error counts in its
  validation report; raw errors stay on the runner because response metadata
  can contain signed URLs. The setup action also reports cache statistics.
  Rust binary compilation and linking remain uncached. Every validation command
  runs on cache hits. Measure reuse from the reported hits before claiming a speedup.

## Hosted validation chain

| # | Check                    | Purpose                                                                          |
| - | ------------------------ | -------------------------------------------------------------------------------- |
| 1 | cache-check              | Soft cap (150G) + hard cap (250G) on `.cache/`                                   |
| 2 | terminology-gate         | 8 banned legacy terms; prefer `sign_imbalance` for the renamed crate vocabulary. |
| 3 | ansi-check               | Reject emojis and non-whitespace control characters; non-ASCII text passes       |
| 4 | validate-ci-scoped-rust  | Scoped clippy + nextest on changed-crate closure                                 |
| 5 | validate-governance      | Verify registry policy, cross-references, and checked-in TOMLs                  |

The repository carries no hook installer, tracked pre-push executable, or
local compatibility gate target.

Two workflows share the validation. `pr.yml` runs on pull requests and on pushes
to main, and each run ends within two minutes of its runners' start: workflow
lint, the resource contract, the Casimir input digests, American spelling and
the nightly gate. `ci/check_ci_limits.sh` holds that limit: a job of such a
workflow sets a limit of at most two minutes and waits for no other job, and no
workflow names a macOS runner.

`ci.yml` holds every check that takes longer: the Rust compile, lint and test
matrix, governance, documentation, the paper, the proof receipts, the Casimir
audit and the certificates each night, and on Mondays the unsafe survey and the
benchmarks too. `ci/nightly_gate.sh` holds every pull request while the newest
`ci.yml` run on main is red or older than three days, or the newest full one
(Monday or a dispatch) is red or older than eight, and it prints the last green
commit. A change that can break the build runs those checks before its merge by
`gh workflow run ci.yml --ref BRANCH`, which routes by the paths that differ
from main; `-f full=true` covers the workspace. A repair of a red main merges
once its own head is green in such a full run.

The policy job compares the inputs recorded in the native output manifest of
the Casimir audit with the tree on every pull request and push, without a build. When it reports
a stale manifest, run `make casimir-optics-discrimination-input-refresh` and
commit the manifest: the target rewrites the input digests in place. The next
night run replays the audit and fails if an output changed. For a change that
can alter a result, dispatch `ci` on the branch before the merge; without
`full`, the run routes by what differs from main (the audit and governance jobs
took 14.5 minutes and 20 job-minutes on 2026-12-22). A changed output digest is a finding to
explain, and the new files stand in the artifact
`repository-validation-casimir-audit-reports`.

A dispatch on main and an explicit full dispatch cover everything.
Documentation checks render the registry-backed mdBook. A separate workflow
publishes the full default-feature Rust API and book site after a successful
`ci.yml` run on main, or when it is dispatched on main by hand; Pages deployment
requires that publication to pass. A
green book check does not prove full
Rust API documentation freshness. Set `DOCS_FEATURE_FLAGS=--all-features` only
on a host with the required SDKs.

## Validation and audit lanes

| Target                     | What it checks                                             |
| -------------------------- | ---------------------------------------------------------- |
| `make rust-clippy`         | Workspace clippy with deny warnings                        |
| `make rust-semver-check`   | semver-checks for crate API stability                       |
| `make cargo-deny-check`    | License, advisory, and source policy                        |
| `make dep-audit`           | cargo-audit advisory scan                                   |
| `make cpd-audit CPD_TOP=20`| PMD-driven duplication audit                                |
| `make docs-freshness`      | Generated docs match source registries                      |
| `make integrity`           | Verify lane (mirror + license + overflow)                   |
| `make registry-integrity`  | Regenerates conflict markers and lacunae                    |
