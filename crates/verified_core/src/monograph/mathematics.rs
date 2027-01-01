//! # The Sign Function of the Tower
//!
//! ## 1. The twist recursion
//!
//! The basis product is $e_i e_j = (-1)^{f(i,j)} e_{i \oplus j}$. For $i, j < 2^n$ and
//! $h = 2^{n-1}$:
//!
//! - $f(i, j, n) = f(i, j, n-1)$ if $i, j < h$
//! - $f(i, j, n) = f(j-h, i, n-1)$ if $i < h, j \ge h$
//! - $f(i, j, n) = f(i-h, j, n-1) \oplus [j \ne 0]$ if $i \ge h, j < h$
//! - $f(i, j, n) = f(j-h, i-h, n-1) \oplus [j-h = 0]$ if $i, j \ge h$
//!
//! A triple associates exactly when
//!
//! $$A(i, j, k) = f(i, j) \oplus f(i \oplus j, k) \oplus f(j, k) \oplus f(i, j \oplus k)$$
//!
//! vanishes.
//!
//! - C-527 (Verified): the sign function has algebraic degree $\log_2$ of the dimension at
//!   every tested dimension.
//!
//! ## 2. The anti-diagonal parity
//!
//! For the edges of a zero-divisor graph,
//!
//! $$\eta(a, b) = f(\mathrm{lo}_a, \mathrm{hi}_b) \oplus f(\mathrm{hi}_a, \mathrm{lo}_b).$$
//!
//! - C-520 (Verified): a triangle is pure exactly when $\eta$ is constant on its edges.
//!
//! ## 3. The value 3/8 in grand unification
//!
//! In $SU(5)$ the relation $\sin^2\theta_W = 3/8$ holds at the unification scale. It follows
//! from the trace of the charges over one multiplet (Georgi, Quinn and Weinberg 1974).
//!
//! - C-1458 (Verified): a ratio of associator fluxes gives 0.199, which misses the measured
//!   0.231 by 14%.
//!
//! ## Withdrawn
//!
//! - The quotient $15/(16 + 24) = 3/8$ as a link between the sedenions and $SU(5)$. It adds
//!   the dimension of an algebra to the dimension of a group and divides the number of
//!   imaginary units by the sum. Nothing in either structure selects that quotient.
