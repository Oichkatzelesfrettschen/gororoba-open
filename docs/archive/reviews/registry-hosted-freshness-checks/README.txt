Prediction record: registry hosted freshness checks (PROC-118)

Recorded 2026-12-20 before any run of this branch. Runs are diagnosis on
the Google Cloud build machine build-ubuntu; the hosted jobs are the
evidence.

Inputs: validation-profile binaries governance-verify, markdown-registry,
knowledge-atoms, verify-registry-mirror-freshness and registry-emit built
once from the branch head, run from the root of three checkouts:
574ce445 (known-bad: generators skipped after claim mutations), origin/main
21469cd3 (generators current, old guidance text) and the branch head.

Predictions:
1. 574ce445: knowledge-atoms verify and verify-registry-mirror-freshness
   --out-dir crates/data_core/src/registry_mirrors each exit nonzero; the
   freshness run lists claims_registry_mirror.rs.
2. 21469cd3: both freshness checks exit 0. governance-verify
   planning-requirements and restored-sources (new binary) exit nonzero
   and name the 4 narrative and 5 restored-source TOMLs.
3. Branch head: both freshness checks exit 0; governance-verify
   validate-all exits 0 after markdown-registry build-knowledge-sources
   regenerates the two digests of cache_policy.md and ARCHITECTURE.md; the
   new unit test passes; cargo clippy -p gororoba_cli_data --all-targets
   --profile validation -D warnings passes.
4. The --emit-legacy freshness form, in a fresh clone of the branch head,
   flags every legacy output written to a gitignored path (about 50
   reports/*.md from reports_narratives.toml plus other ignored outputs),
   not five. The earlier five-file reading came from a checkout holding
   copies of the rest.

Counts against: any check outcome opposite to its prediction; exactly the
same five reports in a fresh clone (then a content difference, not
absence, drives the failure).
