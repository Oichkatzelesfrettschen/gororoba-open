//! # Cross-Catalog Synthesis
//!
//! ## Method
//!
//! The example `manifold_grand_synthesis.rs` of `quantum_core` reads the ultrametric
//! effect sizes of an exploration table, averages them for each catalog by the number of
//! attributes, and estimates one logarithmic slope per catalog from the two end points.
//! Attributes of different catalogs refer to different objects, so equal slopes need a
//! null that keeps each catalog's marginals and selection.
//!
//! ## Registry claims
//!
//! - C-440 (Refuted): fast radio bursts and gravitational-wave events share an
//!   ultrametric tree in comoving space.
//! - C-442 (Refuted): multi-attribute ultrametricity is specific to radio transients.
//! - C-467 (Verified): a row permutation or a rotation leaves the Euclidean ultrametric
//!   fraction unchanged, so neither is a null for it.
//!
//! ## Withdrawn
//!
//! - A shared periodicity of dispersion measures and pulsar timing with the symmetry of
//!   the $E_8$ lattice. No retained record holds such a detection.
//! - A predicted correlation between filament magnetic fields and the
//!   gravitational-wave background. No model gave its size or sign.
