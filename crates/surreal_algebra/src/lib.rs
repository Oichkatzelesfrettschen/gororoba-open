//! Surreal number coefficients for Cayley-Dickson algebras.
//!
//! # Purpose
//!
//! This crate provides a minimal surreal number type suitable for use as
//! coefficients in Cayley-Dickson algebras.  The scalar extension theorem
//! (C-1504, CDScalarExtension.v) proves that CD linearity requires only
//! ring axioms, so A_n(K) is well-defined for any commutative ring K.
//! Surreal numbers (No) form a real-closed ordered field extending R,
//! making A_n(No) a valid CD algebra. This crate implements no field of
//! surreal numbers: [`SurrealDyadic`] holds the dyadic rationals only, and
//! [`HahnSeries`] holds truncated series over Q with the valuation that
//! the dyadics lack.
//!
//! Within the repo's current architecture, this crate is a control and
//! falsification lane. It remains first-class because scalar-extension and
//! persistence checks are valuable regression infrastructure, not because the
//! surreal tower is the primary forward bridge architecture.
//!
//! # Architecture
//!
//! ```text
//! surreal_algebra/
//!   dyadic.rs         -- SurrealDyadic: i128/2^shift arithmetic (Archimedean class of 1)
//!   hahn.rs           -- HahnSeries: truncated Hahn series over Q with valuation jumps
//!   surreal_cd.rs     -- CD multiply with SurrealDyadic coefficients (22 tests)
//!   finite_field_cd.rs -- CD multiply over F_p (3 tests)
//!
//! Four coefficient rings:
//!   R (real)           -- cd_kernel (f64, existing)
//!   dyadic rationals   -- surreal_cd (SurrealDyadic; a proxy inside No, not No itself)
//!   Hahn series over Q -- hahn (HahnSeries; the non-Archimedean valuation of C-1521)
//!   F_p (finite)       -- finite_field_cd (u64 mod p)
//! ```
//!
//! # Key results (claims C-1520..C-1530)
//!
//! | Claim | Result |
//! |-------|--------|
//! | C-1520 | ZD persists over F_p for all primes |
//! | C-1521 | ZD witness survives finite dyadic rescaling (Archimedean class of 1) |
//! | C-1523 | Friction is field-independent (integer associator) |
//! | C-1524 | Class ratios sector-dependent (lepton 1.53, quark 1.77) |
//! | C-1525 | Sign profiles give 21 doublets (generation-blind) |
//! | C-1526 | Cross-class coupling at 10% shifts masses by 1% |
//! | C-1528 | Subalgebra membership creates 3 generations |
//! | C-1529 | Intra-generation friction = ZERO |
//! | C-1530 | 3 generations persist at dim=32 (topological) |
//!
//! # Why a separate crate (not in cd_kernel)
//!
//! cd_kernel operates on `f64` coefficients with SIMD/x87 optimizations.
//! Dyadic and Hahn arithmetic use `i128` rationals, exact inside a stated
//! bounded domain -- a fundamentally different numerical regime. Keeping them separate prevents:
//! - Contaminating cd_kernel's zero-dependency-on-bigint design
//! - Mixing f64 and exact arithmetic in the same compilation unit
//! - Conflating the precision tiers (x87 oracle vs exact surreal)
//!
//! # Design: dyadic surreal representation
//!
//! ```text
//! Day 0: { | } = 0
//! Day 1: { 0 | } = 1,  { | 0 } = -1
//! Day 2: { 0 | 1 } = 1/2,  { 1 | } = 2,  ...
//! Day n: all dyadic rationals k/2^n for integer k
//! ```
//!
//! [`SurrealDyadic`] stores (numerator: i128, shift: u32) where the value
//! is numerator / 2^shift.  Normalized: trailing factors of 2 removed.
//! The `birthday()` method returns the Archimedean complexity proxy.
//!
//! # Relationship to other crates
//!
//! - Uses [`cd_kernel::cayley_dickson::cd_basis_mul_sign_iter`] for sign lookup
//! - The dyadic sedenion is `[SurrealDyadic; 16]` and the Hahn sedenion is
//!   `[HahnSeries; 16]`; both multiply with the same sign table as `[f64; 16]`
//! - [`hahn_cd_multiply`] reports valuation jumps through [`Valuation`], which
//!   separates a finite value, a lower bound under truncation, and an exact zero
//! - Verifies zero-divisor persistence across R, No, and F_p
//! - Complements the Rocq proofs: CDScalarExtension.v (C-1504) and
//!   ArchimedeanStratification.v (C-1527)
//!
//! # References
//!
//! - Conway, "On Numbers and Games" (1976)
//! - surreal_cayley_dickson_harmonized.md (project docs, Section 8)
//! - CDScalarExtension.v (ring axioms suffice)
//! - ArchimedeanStratification.v (ZD requires alpha^2 = beta^2)

mod dyadic;
pub mod finite_field_cd;
pub mod hahn;
mod surreal_cd;

pub use dyadic::SurrealDyadic;
pub use hahn::{
    HahnSeries, Q, Valuation, coordinate_valuation, hahn_cd_multiply, leading_residue,
    valuation_jump,
};
pub use surreal_cd::{surreal_cd_multiply, surreal_sedenion_zd_check};
