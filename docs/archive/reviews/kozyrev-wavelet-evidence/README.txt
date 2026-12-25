Review record: an exact wavelet test and an evidence contract for C-042

Scope. C-042 (Kozyrev p-adic wavelets as an eigenbasis of the Vladimirov operator, Verified) named a document that the
repository does not hold and carried no evidence contract. Its statement and status stay. The change adds the integration
test test_kozyrev_wavelet_eigenbasis, experiment E-318, the contract (evidence revision 138) and a locator that names the
tests, VladimirovBall and the paper. Inputs: data/output/audit/kozyrev-wavelet-eigenbasis.

Tier T3 (workspace review_tier.py: over 300 changed lines). Raw reports stay in ignored files. The readers read the
inputs before they were applied, because contract history is append-only. No local reader read the generated exports.

Readers: agy gemini-4-neon-high on 82dd3f924 (fix first); opencode-go/deepseek-v4.1-flash, reasoning high, on 458c88182
(fix first); the Advisor on 2b7b4d982, before the apply. The agy wrapper ended with exit 5, because branch-tracking keys
of another worktree changed in the shared git configuration during the run; the reviewed tree did not change.

Confirmed by both readers: the test holds each wavelet of level 1 to N in Z_p once; the zero test in Z[zeta] is exact,
p = 2 included; orthogonality, nonzero norms and the count p^N give a basis; the parsers admit every field;
implementation_conformance and lift_depth 0 are right.

Findings.
1. agy: the contract said "every wavelet supported in Z_p", which includes levels above N. Fixed in 458c88182.
2. agy: a wrong ratio in the geometric sum of eigenvalue passed, since no ball had depth 4 and alpha 2. Fixed in
   458c88182: the ball (2, 4, 2).
3. agy: a nonlinear apply passed, since each input had the values 0 and 1. Fixed in 458c88182: a signed function against
   the combination of kernel columns, and the constant function.
4. agy: the conversion of Lambda to the eigenvalue on Q_p was not computed in the test. Fixed in 458c88182.
5. agy: nonzero norms missing from the experiment text, "integer alpha" for positive integer alpha, one letter for two
   indices. Fixed in 458c88182.
6. opencode: a continuum_eigenvalue that returns p^(alpha level) without reading Lambda passes, so the test and the
   protocol text claim too much. Refuted: the test compares the returned value and the value computed from Lambda with
   the same integer, so they equal each other, and that function returns the right value on every input.
7. opencode: "the balls are fixed before the first run" is false for the ball added by the amendment. Fixed in 2b7b4d982.

Outside the readers: the first apply ran make registry-export-markdown alone, and registry-verify-execution-planning then
failed, because that target writes no lineage row and no normalized fields for a new experiment. That output was
discarded, and the replay runs make registry-build-execution-planning after the upsert. The build also brings generated
text up to date that this change did not cause: one sentence in each row of experiment_lineage.toml, and the pyo3
constraint and the package text_policy in module_requirements.toml.

Result, compared with a prediction recorded before the apply: E-318 with lineage XL-286; 61 contracts become 62; in the
claims pair only where_stated and detail of C-042 differ; two claim revisions, one evidence revision, one experiment
revision; no other experiment changes. The failed verification above is the one deviation.

Residual. The static mirrors of retired reports and docs/latex/claims_appendix.tex still print the old locator.
Completeness in L^2(Q_p), scales outside the balls and a real alpha rest on Theorem 2 of the paper.
