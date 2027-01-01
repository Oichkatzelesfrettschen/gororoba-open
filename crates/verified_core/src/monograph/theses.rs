//! # Falsifiable Postulates and Their Outcomes
//!
//! | Postulate | Outcome |
//! | :--- | :--- |
//! | The algebra fixes the Barbero-Immirzi parameter | C-925 (Refuted) |
//! | Box-kites form a stabilizer code of distance 3 | C-950 (Refuted) |
//! | Dispersion measures of fast radio bursts are ultrametric | C-071 (Refuted) |
//! | Comoving positions of bursts are ultrametric | C-436 (Refuted) |
//!
//! ## What the gates check
//!
//! - `verified_core::axiomatic_gates::tests::test_immirzi_derivation` checks the arithmetic
//!   value $H(3/8)/(\pi\sqrt{3}) \approx 0.1216$ and its distance of 1.7% from the value of
//!   Dreyer (2003).
//! - `verified_core::axiomatic_gates::tests::test_mixing_angle_unification` compares two
//!   constants of the source, both set to 3/8. It tests no prediction.
//! - `quantum_core::qec_boxkite::BoxKiteStabilizer` implements the checks that C-950
//!   (Refuted) examines.
//!
//! ## Withdrawn
//!
//! - The weak mixing angle as a consequence of the sedenions. In $SU(5)$ the value 3/8 comes
//!   from the charges of one multiplet, and the quotient 15/40 was built to equal it.
