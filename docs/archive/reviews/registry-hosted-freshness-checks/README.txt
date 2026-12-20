Prediction record: registry hosted freshness checks

Recorded 2026-12-20 before any run of this branch. Runs are diagnosis on
a Google Cloud build machine; the hosted jobs are the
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

Outcome (2026-12-20, a Google Cloud build machine, binaries built at 1dfc06a9 in 626 s; diagnosis, the hosted jobs are the evidence):

1. Held. 574ce445: knowledge-atoms verify exit 1 (CONTROL_PLANE_CLAIMS render differs from canonical_body_sha256);
   verify-registry-mirror-freshness exit 1.
2. Held. 21469cd3: both freshness checks exit 0; governance-verify validate-all (new binary) exit 1 on
   planning-requirements-authority and restored-registry-sources, naming the old guidance in each TOML.
3. Held, with one deviation. Branch head: knowledge-atoms verify 0, mirror freshness 0, governance-verify
   validate-all 0, markdown-registry verify-all 0, the new unit test passes, cargo clippy -p gororoba_cli_data
   --all-targets --profile validation -D warnings passes. Deviation: validate-all and verify-all already passed
   before build-knowledge-sources, so no check reads the document digests of registry/knowledge_sources.toml, which
   main carried stale (168 records against the 170 Markdown files markdown-registry indexes; git ls-files counts 176 tracked). The regenerated index is committed.
4. Held. The --emit-legacy form in a fresh clone flags 151 paths, not five: 122 gitignored outputs absent from every
   checkout (50 under reports/) and 29 tracked files whose bytes differ from the emitter output (5 root syntheses
   such as docs/GRAND_SYNTHESIS.md, 23 under docs/external_sources/, one ticket). The earlier five-file reading came
   from a checkout that held copies of the rest. The legacy emitter would overwrite the 29 tracked files, so their
   disposition is an owner decision.

Review (tier T3: over 300 changed lines; one brief, local/reviews/registry-hosted-freshness-checks/brief.md):

Reader | Head | Result
--- | --- | ---
agy (gemini-4-neon-low) | 33ac62b9 | claims 1 to 4 and 6 hold, 5 holds with the caveat that only a rebuild re-derives it; exit 5 came from this session's own title commit 669e2a45 during the run (state diff: HEAD 33ac62b9 to 669e2a45)
opencode nemotron-3.5-lightning-free | 33ac62b9 | claims 1 to 5 hold, 6 left as hypothesis

Dispositions:
- Fixed in this record: "170 tracked Markdown files" read as tracked where markdown-registry indexes 170 and git tracks 176 (agy).
- Boundary: "make  registry-build" with two spaces evades the substring check; no guarded header has that form (agy).
- Boundary: artifact_scrolls.toml, book_docs.toml and knowledge_sources.toml may have no hosted freshness check; each needs its own check and falsifier, outside this change (agy conjecture).
- Refuted: Makefile lines exceed 72 columns; the 72-column rule covers commit bodies, and every body wraps at 72 or less (agy computed it).
- Refuted: commit messages carry AI attribution patterns; no line was cited, and agy's read of git log --format=fuller found none.
- Refuted: the ARCHITECTURE.md arrow lost its alignment; the v stays in column 5 under the bar.

Checks the hosted lane does not run, on the same build machine at 1dfc06a9 (which carries every TOML edit) with the
regenerated knowledge_sources.toml, and on main 21469cd3:

Check | main | head
--- | --- | ---
artifact-scrolls verify | 0 (scrolls=9 sections=57) | 0 (scrolls=9 sections=57)
markdown-registry verify-corpus | 0 (stub) | 0 (stub)
markdown-registry verify-toml-inventory | 0 (registered=170 on_disk=170) | 0 (registered=170 on_disk=170)

The comment headers' advice was checked against the importer: gororoba-db reads only the [[document]] paths of
registry/requirements_narrative.toml (crates/gororoba_db/src/bin/gororoba_db.rs, load_requirements_narrative_paths),
and registry-emit reads body_markdown from the TOML itself, so "edit body_markdown, then make
registry-export-markdown" is complete for a prose edit.

The hosted Codex round is not requested on this head: the owner's ruling of 2026-12-18 holds Codex reviews until
2026-12-21, so the free reader pair stands as the review.
