Review record: source labels of the Wow! and Majorana rows

Mechanism. registry/bibliography.toml lists Ehman 1997 as BIB-0214, Gray and
Ellingsen 2002 as BIB-0215 and Perez et al. 2022 as BIB-0216. Two catalog titles
(registry/artifact_source_of_truth.toml, registry/source_lanes/web_references.toml)
and the where_stated field of claim C-771 carried the former numbering. The
contract SRC-MAJORANA-NATURE-2025 called its stored PDF, arXiv:2502.12252, the
companion of a Nature paper; it is Aasen et al., doi:10.1103/qx36-4rv1.

Routes.
- Catalog titles: edited by hand, since the canonical database holds neither row
  (a scan of docs/external_sources wrote them; precedent f934a75a).
- C-771: gororoba-db claim correct-content (revisions 1105 and 1106).
- Contract: provenance update-external-source (blocker note, evidence refs).
- Derived files: make registry-export-markdown on the build VM.
- .gitignore: /local/, the ignored working directory that holds raw reviewer
  output.

Validation on the build VM at 58d0a3d7 with the database edits applied.
- verify-external-sources: exit 0.
- verify-registry-mirror-freshness, default and --emit-legacy forms: exit 0.
- Known-bad input: one byte appended to docs/tickets/
  TICKET_PIONEER_FLYBY_FRACTAL_BRIDGE.md, which the claim-tickets job owns, makes
  the --emit-legacy form exit 1 and name that file. This control ran once, by
  hand. The unit test untracked_legacy_outputs_are_skipped_and_the_rest_compared
  already asserts that a stale tracked legacy output is reported, so this branch
  adds no test for the residual of registry-retire-legacy-emitters.
- verify-artifact-source-of-truth: exit 1 in a fresh clone, on generated data
  files under data/ that git does not track. The titles are outside what it
  reports. A host that holds those files: not run.

Residual.
- 302 of the 326 files under crates/data_core/src/registry_mirrors have no
  writer in the emitter sources (a search for each file name), so
  docs_external_sources_wow_signal_sources.rs keeps the former numbering, and the
  freshness check reads only files its jobs write. registry/markdown_export
  holds 22 further copies that the export target leaves unchanged. Their audit is
  a separate work item.

Local review (head 5f0fd87b, tier T2, one brief with five claims).
- agy, gemini-4-neon-low: claims 1, 2, 4 and 5 hold, with C-771 and the contract
  compared field by field against the database. Claim 3 falsified:
  registry/knowledge_sources.toml also refreshes the digests of four documents
  this branch leaves alone (DOC-0001, DOC-0002, DOC-0003, DOC-0039). Survives as a
  record: #365 changed those documents on main without running the export target, and no hosted
  check reads that file.
- opencode, nemotron-3.5-lightning-free: claims 3, 4 and 5 hold; claim 2 unproven,
  since its sandbox refused sqlite3 (agy ran the comparison). It calls claim 1
  falsified by docs_external_sources_wow_signal_sources.rs. Boundary: that file is
  one of the unwritten mirrors the claim excludes and "Residual" names.
- Advisor, last: nothing in the diff blocks; it asked for the exact wording on the
  known-bad control above.
