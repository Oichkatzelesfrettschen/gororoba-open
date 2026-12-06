Review record: existing-successor claim relation (gororoba-open #311)

Pull request: gororoba-open #334, branch claim-transition-existing-successor.
Local reviewers: none (owner selection, 2026-12-06).
Advisor: the advisor tool, last, on head 81230c46 (feature, spec and registry
commits); its findings were resolved in 142112c1 and in the pull-request body.

Advisor findings and resolution

1. The duplicate-entry test passed for the wrong reason: the duplicate was
   pushed onto a self-link spec, so the self-link check refused it first, and
   the missing and stale cases asserted only is_err().
   Verdict: confirmed against the test source.
   Fixed in 142112c1: the duplicate is built from a valid entry, and each
   refusal (missing claim, stale status, self-link, duplicate) asserts its own
   message. cargo test -p provenance_store claim_transitions: 16 passed.

2. The relation kind of event 242 (supersedes) was an unrecorded choice, and
   event 241 used narrows for C-168.
   Verdict: settled by precedent. All 7 existing supersedes rows (events 224 to
   239) relate a claim that became Superseded to its single successor, the
   shape of C-1342 and C-1715; C-168 has two successors that each hold a
   narrower part. Recorded in the pull-request body.

3. The regenerated knowledge TOML delta was attributed to the new event without
   being read.
   Verdict: confirmed. Part of the delta is C-053's corrected statement and
   verification rule, which main's generated copies did not yet hold. The
   pull-request body now says so; make registry-verify-mirrors passes on the
   result.

4. Spec-format documentation might need the new [[existing_successor]] table.
   Verdict: refuted. No tracked Markdown or text file documents [[successor]].
