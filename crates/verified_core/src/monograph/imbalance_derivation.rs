//! # Signs on the Sedenion Lines
//!
//! ## 1. Triples with product index zero
//!
//! Write $e_i e_j = \psi(i,j)\, e_{i \oplus j}$. The triples $i < j < k$ of imaginary
//! sedenion indices with $i \oplus j \oplus k = 0$ number $\binom{15}{2}/3 = 35$. They are
//! the lines of the projective space $PG(3,2)$.
//!
//! ## 2. All 35 associate
//!
//! For such a triple the units $1, e_i, e_j, e_k$ span a quaternion algebra, because two
//! basis units of a Cayley-Dickson algebra generate an associative algebra. So
//! $e_i(e_j e_k) = (e_i e_j)e_k$ on every line. Non-associative triples of basis units lie
//! off the lines.
//!
//! - C-1468 (Verified): the sedenions have exactly 252 non-associative triples of distinct
//!   imaginary units, among $\binom{15}{3} = 455$.
//!
//! A sign product such as $\psi(i,j)\psi(j,k)\psi(k,i)$ depends on the order in which a
//! line is read, and it measures no failure of associativity.
//!
//! ## 3. The value 3/8 elsewhere
//!
//! - C-549 (Verified): 24 of the 64 entries in the sign table of the split octonions are
//!   negative, the fraction 3/8.
//! - C-535 (Verified): an edge-sign imbalance index of the zero-divisor graph is 0 at
//!   dimension 16 and 0.378 at dimension 1024. Its limit is unproved.
//!
//! ## Withdrawn
//!
//! - The count of 40 triples with 15 non-associative ones, and the ratio 15/40 as an
//!   attractor. The count is 35, and the number of non-associative triples among them is 0.
//!   The entry for $\binom{16}{2}/3$ included the identity, which associates with every
//!   pair.
