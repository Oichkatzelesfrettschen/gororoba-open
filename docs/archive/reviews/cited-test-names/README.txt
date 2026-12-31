Review record: claims-verify fails when a claim cites a test no crate holds

Subject: crates/gororoba_cli_data/src/bin/claims_verify.rs, registry/cited_tests_missing.tsv, and the corrections of
C-529, C-535, C-588, C-1341 and C-1342 (specifications in data/output/audit/cited-test-names/).

Findings on 510b9d591, each with its reader and disposition:

- agy (Gemini Neon), opencode (DeepSeek v4.1 Flash), Advisor: C-1341 cites a test that reads a constant back and counts
  no zero divisor. The locator names the constant alone. The status of C-1341 is open: the comment of the constant calls
  it conjectured above dimension 16, and harmonic_halos.rs gives the same name 4/7 at 32 and 1854/3036 at 64.
- agy: the unit test of a prefix never meets a name that the prefix does not start. It does now, and it reads which of
  the two failures is reported.
- agy, opencode: the parser of names, the list reader and their error paths have no test. Both are functions with tests:
  modifiers, attributes on one line, comments, strings, a wrong header, an unread line and a doubled line.
- agy: files outside crates/ satisfy the check. The search reads crates/ alone; the list keeps its 122 pairs.
- agy: 47 cited tests carry names that do not start with test_. Outside the check; the residual risk of the pull
  request states it.
- opencode: the statement of C-588 names compute_imbalance_index. It names compute_imbalance_ratio now.
- agy, opencode: the tests of C-529 and C-535 assert intervals, and C-1342 is tested to dimension 128 and not to 4096.
  Kept: this change corrects names; the statements are as before.
- Advisor: the cited tests were not run. test_compute_imbalance_ratio_dim32, test_imbalance_ratio_dim512,
  test_mechanism_depth_analysis and test_motif_scaling_laws pass (4 passed, 33 s, release build); dimensions 256 and
  1024 passed on fd6ba2c6c.

vibe (Mistral 5 Flash) was not run on this change.
