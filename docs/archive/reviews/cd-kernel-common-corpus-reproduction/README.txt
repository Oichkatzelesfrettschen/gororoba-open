Review record: cd_kernel: reproduce the common A_5 and A_6 corpus with exact integer arithmetic

Pull request: gororoba-open #329, branch cd-kernel-common-corpus-reproduction. Commit references are full 40-hex hashes reachable from refs/pull/329/head.

Reviewed head: dd335e7c543383bb82fdfbc551a86d6b79ce1b26. Fix commits: ee947680538ebf9267dcb814210ee8a666eabcd8 (tamper controls, sign-function link, header) and 943a678025682f634d84834af7206b1ae45e9f4f (rustfmt).

Reviewers that ran (owner selection for this pull request: no command-line reviewer; the Advisor last; hosted Codex after the draft round):
- Advisor, on the reviewed head: it read the header, the helper functions rank, twin_cell, product and first_sign_difference, and the seven test bodies of crates/cd_kernel/tests/a5_common_corpus.rs. 4 findings.

Findings and dispositions:
1. The header named the record path, schema and digest and neither the source commit nor the ledger row of the record. Fixed in ee947680538ebf9267dcb814210ee8a666eabcd8: the header names gororoba-quantum commit 97d629edefec66f1e4c9219d000fc49ba019f562 and ledger row A5-747.
2. wrong_expectations_are_detected exercised a comparison helper that no other test called, so it could not fail for a defect of the reproduction. Fixed in ee947680538ebf9267dcb814210ee8a666eabcd8: tampered_records_are_detected flips one bit of one recorded sign row and requires first_sign_difference to return (1, 0), and adds 1 to one coordinate of a recorded kernel vector and requires a nonzero product; the helper is removed.
3. Whether the exact-arithmetic claim holds in the helpers. Confirmed against the source: rank uses checked_mul and checked_sub on i128 and stops on overflow; twin_cell decides kernel equality by the rank of the stacked matrices, as the Python producer does. The sum of squares in twin_cell is unchecked i128 arithmetic on entries below 2^8 in absolute value. No change.
4. The comparison with the formal sign convention was absent: the test compared with the Python record only. Fixed in ee947680538ebf9267dcb814210ee8a666eabcd8: sign_function_matches_recursive_product_on_basis_pairs requires cd_basis_mul_sign to equal the sign of the recursive cd_multiply on all 32^2 + 64^2 basis pairs; tests/proof_extraction_fidelity.rs on main compares cd_multiply with a transcription of the Rocq cd_mul recurrence. Boundary: that transcription is hand-written and compared in f64; no Rocq term is executed.

Gate on 943a678025682f634d84834af7206b1ae45e9f4f (compute workstation): cargo fmt -p cd_kernel -- --check, cargo clippy -p cd_kernel --tests -- -D warnings and cargo test -p cd_kernel --test a5_common_corpus (8 passed, 0.38 s) all pass. Hosted validation: the first run's validation-policy job was cancelled at its 10-minute limit and passed on one rerun; the cause of the slow run was not read.

Not reproduced: the Python producer, its python-flint rank cross-check, the Lean statement mutMul_eq_zero_iff, and any statement beyond these finite exact cases.
