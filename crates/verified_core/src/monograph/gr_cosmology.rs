//! # Parametrized Post-Newtonian Constraints
//!
//! ## Bounds
//!
//! `gr_core::ppn_constraints` holds the bounds and their sources. General relativity has
//! $\gamma = \beta = 1$ and zero for the preferred-frame and preferred-location
//! parameters $\alpha_1, \alpha_2, \alpha_3, \xi$.
//!
//! - C-824 (Verified): the Cassini delay bounds $|\gamma - 1| < 2.3 \times 10^{-5}$.
//! - C-857 (Verified): the constraint report covers 13 gates.
//! - C-858 (Verified): the geodetic precession of Gravity Probe B, measured with an error of
//!   0.28%, requires a Brans-Dicke parameter above 177.
//!
//! Gravity Probe B measured $-6601.8 \pm 18.3$ mas/yr against a prediction of
//! $-6606.1$ mas/yr (Everitt et al. 2011).
//!
//! ## Ultrametric structure in catalogs
//!
//! - C-071 (Refuted): dispersion measures of fast radio bursts have ultrametric structure.
//! - C-436 (Refuted): their comoving positions have local ultrametric structure.
//!
//! ## Withdrawn
//!
//! - A relation between random-field dimensional reduction and the negative mode of
//!   Euclidean black holes. The chapter on that mode gives the reason.
