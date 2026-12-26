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
