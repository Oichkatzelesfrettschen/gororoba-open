Review record: cd_kernel: twisted-dyadic product schedules with 108 and 404 multiplications

Pull request 356, branch cd_kernel/twisted-dyadic-schedules. Tier T3:
workspace/review_tier.py prints "342 changed lines (T3 from 301)" for
0099e982..4bafec06. The first round reads head dfdcb184. agy
(gemini-4-neon-low) and opencode (opencode-go/subq-savant-1.4-free) read one
brief; the script stops at the first model that answers, so Muse did not run in round one. Savant could not
read the workspace guide outside the worktree and followed the repository
guide. Further readers were offered through the question tool at T3; the owner chose Muse at high effort with DeepSeek, hy4 or iceman as fallbacks and grok as the backup. On head 4bafec06 the Zen free rows (opencode/muse-ember-1.1-free#high, deepseek-v4.1-flash-free, hy4-flash-free) refused with provider.free-limit, the script refused the iceman rows on a public brief, and the paid Go rows (muse-ember-1.1#high, hy4-flash, deepseek-v4.1-flash) refused with an unread allowance meter; grok (workspace/grok-review.sh) read the copy and reported. The hosted Codex round is skipped under the owner ruling
of 2026-12-18 (no hosted Codex round until 2026-12-21).

Prediction, recorded before the search: a sign twist on all three indices
leaves fewer than Cariow's 106 corrections at 16D. Measured: 92 at 16D and
372 at 32D (workstation search, exact rational checks on all basis pairs
and 200 random integer pairs per dimension); the row twist alone leaves
exactly 106. GitHub Actions run 50522351146 passed every job on dfdcb184,
including clippy -p cd_kernel and the cd_kernel tests in light-6.

Finding | Reader | Disposition
--- | --- | ---
search_twist returns (usize::MAX, 0, 0, 0) when restarts is 0, which no recomputed count matches. | both | Fixed: assert!(restarts >= 1), documented under Panics.
twist_mismatch_count lacks the dimension guard of from_masks; dim > 64 overflows the mask shifts. | both | Fixed: the same assert.
The module doc gives 498 as a flat count, and the repository's cariow_factorization.rs calls 498 a target. | both | Fixed: 498 is the published count of Cariow and Cariowa, "An algorithm for multiplication of trigintaduonions", marked as not reproduced in this crate.
92, 372 and 1516 are search upper bounds, not minima; the 3 D^2/8 pattern fits three points and is numerology. | Savant, agy | Fixed in the doc: "upper bounds on the minimum, not proved minima". The pattern stays out of the code; the pull-request text labels it a hypothesis.
The local fwht duplicates the workspace fwht crate without a reason. | Savant | Fixed: a comment states that fwht::wht_inplace scales by 1/sqrt(dim), irrational for odd log2(dim), and the unnormalized form stays dyadic-exact.
"dim-16 (sedenions)" departs from the guide's "16D (sedenions)". | agy | Fixed.
The in-repo test runs 128 small-integer pairs in f64, not 200 exact rational pairs. | Savant | Boundary: small-integer f64 products are exact, and the 256 basis-pair checks fix the bilinear map; the exact rational checks are workstation evidence named in the pull-request body.
mul_into allocates two vectors per call. | Savant | Boundary: a workspace variant belongs with a caller that needs it.
The Vats citation lacks a title and section. | Savant | Boundary: the DOI identifies the record; the bound is cited as a comparison only.
"this crate" is a deictic the comment guide discourages. | grok | Fixed in feb0cd01: "no schedule in cd_kernel reproduces it".
The row-twist test locks the count 106, not the set; a sign swap would keep the count. | grok | Boundary: set equality follows from the basis-pair tests of cariow2013_sedenion_mul against the explicit product and of the twist schedule against cd_multiply, since each monomial a_p b_(k^p) sits in one output.
Two twisted convolutions can lower the count. | grok | Refuted by dominance: an unweighted sum never equals S (Savant's parity argument); the weighted sum (T1 + T2)/2 needs a correction wherever the two twists are not both right, at least mismatch(T1) entries, so it costs at least 2 dim + mismatch(T1), more than T1 alone. Savant's three-twist model with corrections stays open.

Both readers prove claims 1, 2 and 4: the convolution, the -2T correction,
the dim + mismatches count, and the row twist with
D(D-1)/2 - D + 2 mismatches (106 at 16D, total 122 = N(N-1)/2 + 2).
Savant proves that two unweighted twisted convolutions cannot help (S is
odd, T1 + T2 is even) and that an exact sum of three twists forces S to be
a twist, which fails from D = 4. A third convolution with corrections
beats the stored count only below 60 residual corrections at 16D; that
test is open.

A second agy (gemini-4-neon-low) pass on the repair diff
dfdcb184..4bafec06 found no defect.

Builds and tests run on GitHub Actions; this host takes none. The repair
head is feb0cd01; the merge of origin/main resolves the index conflict
with the record of pull request 354.
