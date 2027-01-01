//! # Warp Metrics and Energy Conditions
//!
//! ## Standard results
//!
//! - The Alcubierre metric (1994) has a negative energy density for Eulerian observers in the
//!   wall of the bubble, so it violates the weak energy condition.
//! - Quantum inequalities restrict the size and the duration of negative energy densities
//!   (Ford and Roman 1995). Applied to the bubble, they force a wall near the Planck length
//!   and an energy beyond any available source (Pfenning and Ford 1997).
//!
//! `quantum_inequalities` evaluates these bounds.
//!
//! ## Registry claims
//!
//! - C-1723 (Provisional): the wall energy density of a bubble of 1 micrometer exceeds the
//!   Casimir density at any gap above 10 nanometers by more than a factor of $10^{38}$.
//! - C-400 (Verified): a metamaterial can emulate the metric for electromagnetic waves up to a
//!   velocity of $c/4$. This is a theoretical model of an analog.
//!
//! ## Withdrawn
//!
//! - A negative pressure from the sedenions that replaces exotic matter.
//!   `adm_algebra_bridge.rs` relabels extrinsic curvature components. A relabeling leaves the
//!   Einstein tensor and the energy condition unchanged.
//! - A gravitational-wave spectrum emitted by a change between algebras.
