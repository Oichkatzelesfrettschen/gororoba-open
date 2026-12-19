Review record: C-168 sparsity refutation beside its supersession (transition event 246)

Scope. Event 246 moves C-168 from Superseded to Superseded with experiment verdict Falsifies. It
refutes only the sparsity inference: the fraction of unordered pairs e_i + e_j with nonzero
nullity rises with dimension (42/91 at 16D, 294/435 at 32D, 1518/1891 at 64D, 6942/7875 at 128D),
so zero divisors are not sparser at 128D. The 0-of-100 observation stays untested, and the
index-pair alternative stays consistent with C-1796. Relations 137 and 138 (event 241) to C-1795
and C-1796 are unchanged. The spec is
data/output/audit/c1342-c168-status/c-168-sparsity-refutation.toml, applied through gororoba-db
claim transition plan and apply. This record follows the owner ruling to keep the supersession and
record the refuted clause; finding 1 of the c1342-c168-status record rejected a whole-claim Refuted,
and event 246 keeps that boundary.

Reviewers. agy gemini-4-neon-low and opencode subq-savant-1.4-free, each read-only on one brief, at
tier T2 (review_tier.py), then the Advisor last. The hosted Codex round is skipped: Codex usage is
exhausted until 2026-12-21 (owner, 2026-12-18).

Findings.
1. agy: a full table diff of control_plane.sqlite3 against main shows changes in eight tables, all
   from event 246 and its export runs: one claim_transition_events row, three assumption rows, one
   evidence row, one no-op claim_revisions row for C-168, the FTS index, sqlite_sequence, and two
   control_plane_runs rows. The claims and claim_relations tables carry zero row changes. Verified.
2. agy and savant: the regeneration drift of ten other export files at main was not recomputed
   read-only. Boundary: the canonical tables behind those exports carry zero row changes, and a
   control run on clean main reproduced the same ten files byte for byte, so the drift predates
   event 246. registry/AGENTS.md step 4 asks for every regenerated export; the ten files carry
   events 244 and 245 (C-1799, C-1800) of main, so they land as their own regeneration change,
   recorded as open work in the workspace ledger.
   The docs-publish workflow on main fails at 0099e982, before this change, at docs-rustdoc (exit
   101) and then docs-redirect-check (target/site-docs/404.html absent); it publishes after a merge
   and is not an admission check of a pull request.
3. savant F2: the spec hash a7d8ad7e... was not recomputed in its session. Verified by agy:
   sha256sum of the committed spec equals transition_spec_sha256 in the TOML and in the database.
4. savant F6: the spec timestamp 2026-12-19T17:45:18Z precedes the apply time by 15 s.
   Boundary: validate_transition_request requires RFC3339 only, and the spec is hash-bound, so a
   change needs a new event.
5. savant F7: the rationale's phrase about the successors describes the claim's state; event 246
   writes no relation row (successors = []). Boundary: the spec is hash-bound; the TOML shows
   successors = [] beside the rationale.

Verdict. agy PASS; savant PASS. Hosted checks on 3c58c49b: validation, validation-core,
validation-governance, validation-policy and verify pass.
