//! # Perfect Metamaterial Absorbers and the Transfer Matrix Method
//!
//! ## 1. Lorentz effective-medium model
//!
//! The permittivity and the permeability of the Landy absorber (Landy et al. 2008) follow
//! Lorentz oscillators:
//!
//! $$\epsilon_{eff}(\omega) = \epsilon_{\infty} + \frac{\omega_{pe}^2}{\omega_{0e}^2 - \omega^2 - i\gamma_e\omega}$$
//!
//! Absorption approaches one where $Z = \sqrt{\mu/\epsilon}$ meets $Z_0$ and the layer is
//! lossy.
//!
//! ## 2. Transfer matrix
//!
//! For a layer of thickness $d$ the matrix is
//!
//! $$M = \begin{pmatrix} \cos(nkd) & -\frac{iZ}{Z_0}\sin(nkd) \\ -i\frac{Z_0}{Z}\sin(nkd) & \cos(nkd) \end{pmatrix}$$
//!
//! with $n = \sqrt{\epsilon\mu}$ and $k = \omega/c$.
//!
//! ## Registry claims
//!
//! - C-853 (Verified): the model reaches an absorption of at least 0.96 at 11.48 GHz.
//! - C-855 (Verified): a two-layer stack exceeds 0.999 at resonance.
//! - C-856 (Established): the effective-medium model gives no field distribution, angular
//!   dependence or geometry dependence.
//! - C-010 (Closed/Negative-Result): couplings after the sedenion zero-divisor graph could
//!   give a mode-selective absorber. The graph has 7 separate components, so local
//!   couplings do not suffice.
