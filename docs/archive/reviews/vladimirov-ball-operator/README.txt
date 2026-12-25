Review record: the Vladimirov operator on Z/p^N in gororoba_algebra

Pull request 405, branch padic/vladimirov-ball-eigenbasis, against main
bd3d15b09. Tier T3 (workspace/review_tier.py: 355 changed lines). The first
pass reads head 91708ef31: agy (gemini-4-neon-high). The second reads the
resolved head b120946e3 with the first pass's dispositions: opencode
(deepseek-v4.1-flash, high). Both end with "proceed". The Advisor reads
ea1709f93 and finds no defect in the code. The hosted Codex round on 5fa919eae
is clean, with no thread. Raw reports stay in ignored files.

Claims put to the readers

1. VladimirovBall::apply computes (L f)(x) = sum over y != x of
   p^(k (1 + alpha)) (f(x) - f(y)), k = v_p(x - y), or returns an error.
2. level_basis(j) is a basis of the functions of x mod p^j that sum to zero
   over each class mod p^(j-1), and eigenvalue(j) is the eigenvalue of L there.
3. continuum_eigenvalue(j) equals p^(alpha j), the eigenvalue of Kozyrev's
   wavelets at scale 1 - j (arXiv math-ph/0012019, equation (1), Theorem 2).
4. Every overflow returns AlgebraError; try_new rejects composite p, depth 0
   and alpha 0.
5. Each test fails under a wrong formula, and both controls are no
   eigenvectors.
6. The code meets the repository's comment and style rules.

Evidence

- cargo clippy -p gororoba_algebra --all-targets --profile validation --
  -D warnings exits 0, and cargo nextest run -p gororoba_algebra --lib
  --cargo-profile validation passes 533 tests with 1 skipped (measured on
  ea1709f93, Linux x64, local diagnosis).
- The readers recomputed the eigenvalues in Python at 14 distinct parameter
  sets beyond the four of the tests; every value agrees.
- Both derived claims 2 and 3 from first principles. The session read equation
  (1) and Theorem 2 in the TeX source of the paper.

Finding | Reader | Disposition
--- | --- | ---
The product with q before the reduction overflowed at (p, N, alpha, j) = (5, 1, 27, 1) although 5^27 fits. | agy | Fixed in b120946e3: the fraction reduces first; a test pins 5^27.
The first control was an eigenvector; error paths of level 0 and of the Rational conversion were untested. | agy | Fixed in b120946e3: the control is a sum of two levels, and the paths are tested.
A book section and a journal page were cited unopened. | agy | Fixed in b120946e3: both withdrawn for the paper read.
The spanning set held p/2 times the dimension. | agy | Fixed in b120946e3: a basis of (p - 1) p^(j-1) vectors.
The bound comment said "a small p". | agy | Fixed in b120946e3: p^3 <= p^(N (2 + alpha)) <= i128::MAX.
The name of the continuum eigenvalue hid the change of operator. | agy | Fixed in b120946e3: continuum_eigenvalue, and the struct comment states it.
Applying L to the constants holds for any weights. | opencode | Boundary: the assertion fixes the kernel; the basis vectors and the literals 27, 99, 315 test the weights.
The method comment cited the paper without its title. | opencode | Fixed in ea1709f93.
try_new(2, 42, 1) passed, and level_basis then allocated 2^42 values. | opencode | Fixed in ea1709f93: a ball holds at most 4096 points; 2^12 passes and 2^13 is refused.
continuum_eigenvalue returns a Rational whose denominator is always 1. | agy, opencode | Boundary: the value is computed from c, t and Lambda_j, so a wrong constant would show as a fraction.

Open conjectures of the readers, outside this change: det(X - L) = X times the
product of (X - Lambda_j)^((p-1) p^(j-1)), which follows from claim 2; and
|det| = p^((p^N - 1)/(p - 1)) for the basis of the constants and all levels,
computed by the readers at nine pairs (p, N) and proved nowhere here.
