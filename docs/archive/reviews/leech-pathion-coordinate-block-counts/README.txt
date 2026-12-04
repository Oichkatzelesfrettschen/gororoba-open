Review record: algebra_experimental: count leech_pathion complement pairs by stated domain

Pull request: gororoba-open #330, branch leech-pathion-coordinate-block-counts. Commit references are full 40-hex hashes reachable from refs/pull/330/head.

Reviewed head: e7e9d45da5efe37f59e0962d3fd244862c65701b (two commits over main). Fix commits: 56a964c4c484b7dac03e6692d646874cc49a54d5 (assertions and doc lines), 7aebb624ba75d552099a9c20db9a3a01f015ae16 (signed arithmetic in the test) and 6ff52ccffd943974b0fede9c01edc110195e5932 (rustfmt).

Reviewers that ran (owner selection for this pull request: agy Neon Medium as a granular red team; the Advisor last; hosted Codex after the draft round):
- agy (Gemini Neon Medium, red-team brief of ten claims with falsifiers): 7 claims hold, 3 fail, 4 defects.
- Advisor, last, on head 6ff52ccffd943974b0fede9c01edc110195e5932: no code defect; three record items, listed under "Advisor round".

Findings and dispositions (A = agy):
1. A, claim 6: no test ran LeechCdEmbedding::cross_sector_analysis (the SignTable loop) above D = 32. Fixed in 56a964c4c484b7dac03e6692d646874cc49a54d5: test_complement_pair_counts_by_domain asserts all four counts on both the XOR and the SignTable loops at D = 32, 64 and 128.
2. A, claim 5: no test fixed the block x complement split, so a block x complement loop cut at axis 31 left every test green. Fixed in 56a964c4c484b7dac03e6692d646874cc49a54d5 by the same assertions (128 and 24D - 704). Measured on 6ff52ccffd943974b0fede9c01edc110195e5932: cutting the loop of cross_sector_analysis alone, and of xor_sector_analysis alone, each fails the test; each file was restored.
3. A, claim 4: the module doc said complement products land "partly in the complement" at every dim = 2^n, which fails at D = 32 where the count is zero. Fixed in 56a964c4c484b7dac03e6692d646874cc49a54d5: the sentence is stated for D >= 64 with the count (D - 32)(D - 40)/2.
4. A, wording: the leech_axes field doc said "Leech sector axes", and a test comment said "fewer XOR products land in 0..23" where the share falls and the count grows. Fixed in 56a964c4c484b7dac03e6692d646874cc49a54d5.
Claims that hold (A): the three complement-to-block closed forms (enumerated by the reviewer at D = 32 to 512); the D = 32 scope of the bit-3-and-4 sentence; 128, 64, 192 and 0.7091; e_8 e_16 = +e_24 through cd_multiply; an unchanged public API (every non-comment line outside the test module is byte-identical to main); ASCII text; issue 214's three acceptance tests and expected-behavior sentences.

Structural statement (A), adopted in the docs and the test: for D = 2^n >= 32 the four counts of CrossSectorResult are 128 (block x complement into the block), 24D - 704 (block x complement into the complement), (23D - 680)/2 (complement pairs into the block) and (D - 32)(D - 40)/2 (complement pairs into the complement), so dark_dark_retention is (D - 32)(D - 40) / ((D - 24)(D - 25)). The map (i, j) -> (i xor j, j) carries block x complement pairs that land in the complement onto ordered complement pairs that land in the block, which is why 24D - 704 appears twice. Status: enumerated at D = 32, 64 and 128 by the test and to D = 512 by the reviewer; the two forms that issue 214 does not prove rest on enumeration.

Session defect: the first form of the new assertion computed (D - 32)(D - 40)/2 in unsigned arithmetic and underflowed at D = 32 (gate failure on 56a964c4c484b7dac03e6692d646874cc49a54d5). Fixed in 7aebb624ba75d552099a9c20db9a3a01f015ae16, which also checks that the two complement-pair counts sum to C(D - 24, 2).

Advisor round (on 6ff52ccffd943974b0fede9c01edc110195e5932):
- The truncation mutant first ran on both loops at once, so it did not isolate the SignTable loop. Rerun one loop at a time (item 2).
- The pull-request body named an earlier head and omitted the four closed forms and the reviewer round. Corrected.
- Hosted checks: none had reported on the draft head; read after the pull request left draft.

Gate on 6ff52ccffd943974b0fede9c01edc110195e5932 (compute workstation): cargo fmt --check, cargo clippy --all-targets -D warnings and cargo test -p algebra_experimental --lib leech_pathion (16 passed) all pass.

Reports: the raw reviewer report carries local paths and stays outside the repository; this record lists each finding it raised.
