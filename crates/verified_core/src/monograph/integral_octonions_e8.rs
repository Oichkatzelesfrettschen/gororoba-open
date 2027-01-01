//! # Integral Octonions and the E8 Lattice
//!
//! ## Standard results
//!
//! A maximal order of the rational octonions has 240 units, and with the doubled norm it is
//! the $E_8$ lattice (Coxeter 1946; Conway and Smith 2003).
//!
//! Take the 7 Fano lines $\{i,j,k\}$ and their complements. The set of $\pm e_a$, of
//! $\frac12(\pm 1 \pm e_i \pm e_j \pm e_k)$ over the lines, and of
//! $\frac12(\pm e_p \pm e_q \pm e_r \pm e_s)$ over the complements has
//! $16 + 112 + 112 = 240$ elements and is a root system of type $E_8$. It is not closed
//! under multiplication: this is the error of Kirmse that Coxeter corrected. Exchange $1$
//! with one fixed imaginary unit in every element, and the 240 elements become closed. The
//! seven choices of the unit give the seven maximal orders.
//!
//! A direct count finds 43008 products outside the first set among $240^2$, and none
//! outside the second.
//!
//! ## Symmetry
//!
//! The automorphism group of the Fano plane is $GL(3,2) \cong PSL(2,7)$.
//!
//! - C-1780 (Verified): this group has order 168.
//! - C-004 (Refuted): an explicit action of 168 elements permutes the 7 box-kites as
//!   labeled subgraphs.
//!
//! The automorphism group of a maximal order is $G_2(2)$, of order 12096.
//!
//! ## Withdrawn
//!
//! - Root vectors of $E_8$ as pixels of space or as gauge bosons, and a symmetry breaking
//!   from 240 roots to 42 assessors. No dynamics connects the two sets.
