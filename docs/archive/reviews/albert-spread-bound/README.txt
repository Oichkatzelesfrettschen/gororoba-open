Review record: gororoba_algebra: bound the Albert eigenvalue spread and test it (gororoba-open)

Prediction, written before the first Rust run. Values come from a separate exact calculation (rational N and D, the
middle root m by bisection at 40 digits, delta^2 = N - 3 m^2/4). For X0 = X - tr(X)/3, N = tr(X0^2)/2, D = det(X0):

- 3N/4 <= delta^2 <= N for every element of the real algebra.
- The four matrices of arXiv:2205.06614 (equal diagonal, three octonions of one rotation orbit) give D = 0 and
  delta^2 = N: 3/8 for the down, up and positron matrices, 3/4 for the neutrino matrix. Doubled entries give 4N.
- Zero diagonal, x_1 = -e1 + e2, x_2 = 1 + e3, x_3 = e1: N = 5, D = 4, delta^2 = 17/4. The determinant term
  2 Re((x_1 x_2) x_3), used before pull request 407, gives D = 0 and delta^2 = 5.
- Zero diagonal, x_i = 1: N = 3, D = 2, delta^2 = 9/4 = 3N/4.
- Bridge of spin_tomography_core: T = 1/3 without polarization gives 1/3, and with the diagonal (1, 0, -1)
  1.328069734893387. The product state a = b = (2/3, 1/3, 2/3) gives N = 3, D = 8/9, delta^2 = 2.929850371159855; the
  former term gives 2.988963212740703.

What counts against it: a value off by more than 1e-12, an element outside the bound, or a test that still passes with
the former determinant term where the list above gives two values.

Result: every value above holds. With the former determinant term put back on the reviewed head, eight tests fail: six of
test_albert_algebra.rs, test_singh_delta_squared_tracefree and one of spin_tomography_core.

Tier T3 (over 300 changed lines, most of them derived registry exports).

gemini-4-neon-high on e5b5e3af5, "fix first":
1. The header credited arXiv:2205.06614 to Bhatt et al.; its author is Singh. Survives: fixed.
2. C-585, I-058 and the header gave 3/8 to all four matrices; the neutrino matrix has 3/4. Survives: fixed.
3. eigenvalues() returned NaN for diagonal(2.8, 2.8, 2.8) and lost ten digits for diagonal(2.2, 2.2, 2.2), before this change
   too. Survives: the solver works on the trace-free part, x87_cubic_roots returns T/3 for a triple root, and both have a test.
4. I-039 still named the complexified algebra. Survives: its status note carries the correction; the summary keeps its words.
5. Two tests held bounds that the former determinant passes. Survives: they assert the values of the survey and of the
   generic element.
The complexified pair eigenvalues_x87 and delta_squared_x87 had no caller left and is removed.

opencode-go/iceman-contributor-free on e1501eb9e, "fix first":
1. eigenvalues_x87 lost the spread of diag(1e8, 1e8 + 1, 1e8 - 1). Survives: it solves on the trace-free part too, with a test,
   and the doc of x87_cubic_roots states what its guard loses.
2. test_albert_singh_delta_squared_statistics passes with the former determinant. Survives: it asserts its first element,
   3.396908 against 3.5625 with the former term.
3. The header of algebra_refutation_audit.rs kept the former reading of C-585. Survives: restated. Its output keys keep their
   names, and its output is byte for byte the retained one.

Advisor on cdf816342, "fix first": the mutation run above, a text of the pull request that names every change, and a check of
double roots. The last found that is_idempotent_x87 accepts 119 of 441 primitive idempotents: a computed double root is off by
up to 6e-9, on the former path (5.3e-9) as on the new one, against its bound of 1e-16. It had no caller and is removed;
is_primitive_idempotent(tol), which tests the Jordan square, stays and gains a test on 63 of them.
