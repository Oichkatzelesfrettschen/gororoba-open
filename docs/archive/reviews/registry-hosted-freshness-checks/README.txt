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

Outcome (2026-12-20, build-ubuntu, binaries built at 1dfc06a9 in 626 s; diagnosis, the hosted jobs are the evidence):

1. Held. 574ce445: knowledge-atoms verify exit 1 (CONTROL_PLANE_CLAIMS render differs from canonical_body_sha256);
   verify-registry-mirror-freshness exit 1.
2. Held. 21469cd3: both freshness checks exit 0; governance-verify validate-all (new binary) exit 1 on
   planning-requirements-authority and restored-registry-sources, naming the old guidance in each TOML.
3. Held, with one deviation. Branch head: knowledge-atoms verify 0, mirror freshness 0, governance-verify
   validate-all 0, markdown-registry verify-all 0, the new unit test passes, cargo clippy -p gororoba_cli_data
   --all-targets --profile validation -D warnings passes. Deviation: validate-all and verify-all already passed
   before build-knowledge-sources, so no check reads the document digests of registry/knowledge_sources.toml, which
   main carried stale (168 records against 170 tracked Markdown files). The regenerated index is committed.
4. Held. The --emit-legacy form in a fresh clone flags 151 paths, not five: 122 gitignored outputs absent from every
   checkout (50 under reports/) and 29 tracked files whose bytes differ from the emitter output (5 root syntheses
   such as docs/GRAND_SYNTHESIS.md, 23 under docs/external_sources/, one ticket). The earlier five-file reading came
   from a checkout that held copies of the rest. The legacy emitter would overwrite the 29 tracked files, so their
   disposition is an owner decision.
