//! <!-- AUTO-GENERATED: DO NOT EDIT -->
//! <!-- Source of truth: registry/book_docs.toml -->
//!
//! <!-- AUTO-GENERATED: DO NOT EDIT -->
//! <!-- Source of truth: registry/book_docs.toml -->
//!
//! <!-- AUTO-GENERATED: DO NOT EDIT -->
//! <!-- Source of truth: registry/book_docs.toml -->
//!
//! <!-- AUTO-GENERATED: DO NOT EDIT -->
//! <!-- Source of truth: registry/book_docs.toml -->
//!
//! <!-- AUTO-GENERATED: DO NOT EDIT -->
//! <!-- Source of truth: registry/book_docs.toml -->
//!
//! # E-003: Real Cosmological Fit (Pantheon+ / DESI BAO)
//!
//! **Binary:** `real-cosmo-fit`
//! **Deterministic:** Yes
//! **GPU:** No
//!
//! ## Method
//!
//! Joint chi-square fit over 1578 Pantheon+ Type Ia supernovae and 7 DESI DR1
//! BAO distance bins.  Analytic M\_B marginalization.  Nelder-Mead optimization.
//! Compares Lambda-CDM vs w0-CDM via delta-BIC.
//!
//! ## Run command
//!
//! ```sh
//! cargo run --release --bin real-cosmo-fit
//! ```
//!
//! ## Input
//!
//! - `data/external/Pantheon+SH0ES.dat` -- Pantheon+ supernova compilation
//!
//! ## Key result
//!
//! The bounce model and Lambda-CDM fit equally well, with chi-square 759.32, and the
//! quantum correction parameter converges to zero. Delta BIC = +7.39 is ln(1622), the
//! penalty of that parameter (C-1825). The data give no evidence for a bounce, and they
//! resist only one close to last scattering.
//!
//! Critical data quality fix: BGS/QSO bins are isotropic-only (not anisotropic).
//!
//! ## Claims
//!
//! C-200 through C-210.
//!
