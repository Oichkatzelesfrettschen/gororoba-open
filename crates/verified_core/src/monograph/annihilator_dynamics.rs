//! # Annihilators and the Biss-Dugger-Isaksen Bound
//!
//! ## Definition and bound
//!
//! The annihilator of $x$ in the Cayley-Dickson algebra $A_n$ of dimension $2^n$ is the
//! set of $y$ with $xy = 0$. Biss, Dugger and Isaksen (*Large annihilators in
//! Cayley-Dickson algebras*, 2008) prove, for $n \ge 4$ and $x \ne 0$,
//!
//! $$\dim \mathrm{Ann}(x) \le 2^n - 4n + 4.$$
//!
//! | Algebra | $n$ | Dimension | Bound |
//! | :--- | :---: | :---: | :---: |
//! | Sedenions | 4 | 16 | 4 |
//! | Pathions | 5 | 32 | 16 |
//! | Chingons | 6 | 64 | 44 |
//!
//! ## Registry claims
//!
//! - C-014 (Verified): the 84 diagonal sedenion zero divisors have annihilators of
//!   dimension 4.
//! - C-162 (Verified): the two-term elements have annihilator dimensions 0 and 4 in the
//!   sedenions, and 0, 4, 8 and 12 in the pathions.
//! - C-1543 (Verified): every annihilator dimension of a doubly pure element is a
//!   multiple of 4.
//!
//! The sampled checks of `gororoba_algebra` test the code against a theorem. A sample
//! above the bound would show a defect in the code.
//!
//! ## Withdrawn
//!
//! - The value 4 as the four real components of the Higgs doublet. Two counts that
//!   equal 4 share no map, and the annihilator carries no $SU(2) \times U(1)$ action
//!   that reproduces the doublet.
