Review record: retire legacy emitter jobs for authored and exporter-owned paths

Change: registry_emit and verify_registry_mirror_freshness drop the legacy jobs and paths whose
bytes another producer or an author owns; dossiers XS-017 and XS-022 cite the bibliography rows
they name. Tier T2 (workspace/review_tier.py: the database and two exports).

Readers on one brief (six claims), head c21962bc:
- agy gemini-4-neon-low: every claim held; no blocking defect; two boundary notes.
- opencode nemotron-3.5-lightning-free (auto-free): every claim held; no defect.

Dispositions:
1. agy: the research emitter tests body.is_empty() without trimming, so a whitespace-only body
   would still be emitted. Boundary: no row holds one; such a row would write a file that
   differs from the authored one, and the freshness check would report it as stale.
2. agy: the --research-input default is a relative path. Boundary: run_job sets the repository
   root as the working directory, the same as the existing --input default.
3. opencode: "16 new regression tests, 13 of 16 failing on main". Refuted: the change adds five
   tests (four in legacy_ownership_tests of registry_emit.rs and one in
   verify_registry_mirror_freshness.rs); the implementer grafted all five onto origin/main,
   where each fails.

Decisions taken on the owner's standing instruction of 2026-12-21 (recommended route while away):
- The source-contract edit runs through the typed provenance update-external-source command,
  since gororoba-db has no contract command; registry/AGENTS.md names gororoba-db for edits.
- The first data commit's key named a work-pool id; the second commit redoes the edit under a
  content-named key, and the squash merge keeps the first out of main.
- No DOI is added. OpenAlex resolves arXiv 2502.12252, the PDF the contract stores, to Aasen et
  al., "Blueprint for fault-tolerant quantum computation with topological qubit arrays" (Physical
  Review Research, DOI 10.1103/qx36-4rv1), and 10.1038/s41586-024-08445-2 to the Nature paper
  "Interferometric single-shot parity measurement in InAs-Al hybrid devices": two works.

Advisor (last reader): two blocking checks, both done locally and read-only.
- Database delta: against origin/main the head has the same tables; outside the full-text index
  tables, the dump differs only in external_source_dossiers and their values (XS-017, XS-022),
  the SRC-MAJORANA-NATURE-2025 contract (canonical_url from the unresolvable DOI to the arXiv
  abstract, one duplicate mirror row removed), four control_plane_runs rows and one export_runs
  row. No transition, relation or revision-log table changes. The one work-pool-shaped string in
  the dump (MATH-410) is present on main with the same count.
- The acceptance exits come from the implementer's VM rounds; --emit-legacy and
  verify-external-sources run in no hosted gate.

Residual:
- The contract SRC-MAJORANA-NATURE-2025 and its notes call the stored PDF the arXiv companion of
  the Nature paper; arXiv 2502.12252 is the Aasen et al. blueprint. This change leaves that
  labeling, which predates it, and makes the canonical URL match the stored file.
- No added test shows that a stale generator-owned legacy path still fails --emit-legacy.
- registry/source_lanes/web_references.toml titles the Perez 2022 row BIB-0214, the
old Wow! numbering (registry/bibliography.toml: BIB-0216).

Hosted round: one Codex round on head d15b8b13 with CI green there; it completed with no
findings (codex-review-state:v1, status completed, has_any_findings false).
