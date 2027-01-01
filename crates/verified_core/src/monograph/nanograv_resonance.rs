//! # The 512-Dimensional Feature in Pulsar Timing Data
//!
//! ## Registry claims
//!
//! - C-1136 (Verified): a 512-dimensional Cayley-Dickson feature reduces the spatial
//!   variance of NANOGrav 15-year residuals by 10.32% in sample and by 5.73% under
//!   cross-validation.
//! - C-070 (Closed/Methodology-Insufficient): the associator power spectrum matches the
//!   shape of the gravitational-wave background.
//!
//! | Dimension | Reduction of the pair objective |
//! | :--- | :---: |
//! | 16 | 9.27% |
//! | 512 | 10.32% |
//! | 1024 | 9.35% |
//!
//! ## Reading
//!
//! The objective is a heuristic over released post-fit products. Dimensions 16 and 1024
//! give reductions within about one percent of the largest, so the table shows a feature
//! family that fits at every size and no resonance at 512.
//! `docs/research/nanograv_15yr_cayley_dickson_synthesis_2026.md` describes the method. A
//! detection claim would need the pulsar noise model, the Hellings-Downs comparison, and a
//! control that replaces the algebra by a random sign table.
//!
//! ## Withdrawn
//!
//! - A dispersion or a polarization mixing of gravitational waves by a non-associative
//!   background, and a link of the value 512 to $E_8$.
