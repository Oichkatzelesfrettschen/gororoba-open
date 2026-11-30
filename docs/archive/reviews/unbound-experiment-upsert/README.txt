Review record: unbound experiment upsert (DOC-150)

Change: crates/provenance_store/src/experiment_operations.rs and one
test in crates/provenance_store/src/lib.rs.
Head under local review: b5164e52. Fixes: c6923332 (logic), ef382cb3
(rustfmt), 7f301cfd (rollback test). Final code head: 7f301cfd.

Reviewers chosen by the owner: codex (gpt-6.2-sol, effort high,
read-only, MCP servers off except arxiv and zbmath), grok (MCP calls
denied) and agy on gemini-4-neon-medium as red team. One brief, kept
outside the repository; each reviewer ran read-only and the worktree
read clean afterwards. The first codex launch failed on its MCP
override (a command set on a URL server) and the first grok launch on
its command line; both were rerun on the same head.

Findings and dispositions:

1. A retitle of an unbound row rewrote binary_name from NULL to '' and
   appended a binary_name revision; gororoba-db experiments list prints
   " ()" for '' and nothing for NULL (all three reviewers; the canonical
   database holds 44 NULL binaries and 0 blank ones). Fixed in c6923332:
   the update loop skips binary_name when the fragment's binary is
   None.
2. The eligibility read ran before BEGIN IMMEDIATE, so a concurrent
   bind could be overwritten (codex, agy, grok). Fixed in c6923332: the
   decision uses the row read inside the immediate transaction, and a
   refusal rolls the whole fragment back. No two-connection test.
3. The test seeded '' instead of NULL and accepted any error (all
   three). Fixed in c6923332: NULL and '' cases, exact refusal text,
   column values and binary_name revision counts asserted. The test
   fails on origin/main and on b5164e52.
4. The PR body overstated claim 4 and named no evidence path (codex,
   agy, grok). Fixed: body rewritten on the final head.
5. An upsert replaces compat_toml_text with the fragment, so a partial
   spec drops keys (grok). Boundary: the behavior is the same for every
   row on origin/main; recorded as residual risk.
6. gororoba-db experiment update-status-note already edits an unbound
   row's note (codex). Boundary: no other command edits a title, which
   is what the ledger row asked for.
7. Conjecture (agy): claims C-592 and C-630 store an empty statement,
   and gororoba-db claim correct-content requires a nonempty expected
   statement, so neither can be corrected. Reproduced with a read-only
   sqlite3 query (both rows Verified, statement ''); claim_content.rs
   ensures expected_statement contains text. Tracked as infrastructure
   ledger row DOC-152 after this change merges.

Advisor (last, on the fixed head):
- The rollback claim had no executed check, since every test fragment
  had one row. Fixed in 7f301cfd: a two-row fragment whose second row is
  refused leaves the first row's title unchanged.
- The live gororoba-db experiments list read printed no E-276 line and
  is not cited; the quote(binary_name) read shows NULL.
- The hosted Codex round is the first outside read of the fix.
