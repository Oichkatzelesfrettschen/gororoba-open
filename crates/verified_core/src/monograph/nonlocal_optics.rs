//! # Spatial Dispersion and Absorber Bounds
//!
//! ## Standard results
//!
//! - Causality of the linear response gives the Kramers-Kronig relations between the real
//!   and the imaginary part of $\epsilon(\omega)$.
//! - For a metal-backed layer of thickness $d$ with static permeability $\mu_s$, causality
//!   also bounds the absorption: $|\int_0^\infty \ln|R(\lambda)|\, d\lambda| \le
//!   2\pi^2 \mu_s d$ (Rozanov 2000).
//! - A response $\epsilon(\omega, \mathbf{k})$ that depends on the wavevector describes
//!   spatial dispersion. It is a property of the medium, and it keeps causality.
//!
//! ## Registry claims
//!
//! - C-727 (Verified): the Kramers-Kronig check reconstructs $\epsilon_1$ from
//!   $\epsilon_2$.
//! - C-010 (Closed/Negative-Result): a metamaterial with sedenion zero-divisor couplings
//!   could realize a mode-selective absorber. The graph has 7 separate components, so a
//!   connected absorber needs explicit nonlocal couplings.
//!
//! ## Withdrawn
//!
//! - Nonlocality of space induced by the associator, and an absorber that couples to it.
//!   The order of a product in an algebra of field values makes no interaction nonlocal.
