//! # Associahedra and the Associator
//!
//! ## Standard results
//!
//! The associahedron $K_n$ has one vertex for each bracketing of $n$ factors and dimension
//! $n - 2$.
//!
//! | Polytope | Factors | Shape | Vertices |
//! | :--- | :---: | :--- | :---: |
//! | $K_3$ | 3 | interval | 2 |
//! | $K_4$ | 4 | pentagon | 5 |
//! | $K_5$ | 5 | polytope with 9 facets | 14 |
//!
//! An $A_\infty$ algebra has maps $m_n$ with $m_1^2 = 0$ and a homotopy $m_3$ for the failure
//! of $m_2$ to associate. With $m_1 = 0$ the relations force $m_2$ to associate. So an
//! octonion or a sedenion product with $m_1 = 0$ is no $A_\infty$ algebra, whatever $m_3$ is.
//!
//! Write $(a,b,c) = (ab)c - a(bc)$ for the associator. The Teichmuller identity
//!
//! $$a(b,c,d) + (a,b,c)d = (ab,c,d) - (a,bc,d) + (a,b,cd)$$
//!
//! holds in every algebra with a bilinear product. It separates no level of the tower.
//!
//! ## Registry claims
//!
//! - C-1763 (Verified): $m_1 = 0$ and an $m_3$ that vanishes on zero inputs force $m_2$ to be
//!   associative.
//! - C-1804 (Refuted): a contraction of the sedenions transfers an $A_\infty$ structure to the
//!   octonions.
//! - C-612 (Verified): the sedenion associator tensor of the repository has Frobenius norm
//!   8.725 in its normalization.
//! - C-1358 (Closed/Refuted): the value 8.725 has no standing as a physical driver of dark
//!   energy. It changes by a factor of 63 with the normalization.
//!
//! ## Withdrawn
//!
//! - A table that assigns one map $m_n$ to each doubling.
//! - The pentagon as the property that octonions have and sedenions lack, and as the cause
//!   of ten dimensions. Minimal super-Yang-Mills theories exist in dimensions 3, 4, 6 and 10
//!   because of the 3-psi rule, which holds for the four normed division algebras (Baez and
//!   Huerta 2010).
