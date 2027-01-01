//! # The Casimir Force Model
//!
//! ## Method
//!
//! `quantum_core::casimir` models a sphere-plate-sphere device after Xu et al. (2022).
//! For a perfectly conducting sphere of radius $R$ at a distance $d \ll R$ from a plate,
//! the proximity force approximation gives
//!
//! $$F = -\frac{\pi^3 \hbar c R}{360\, d^3}.$$
//!
//! `casimir_force_with_corrections` multiplies it by a factor for finite
//! conductivity and one for temperature.
//!
//! ## Registry claims
//!
//! - C-749 (Verified): tabulated optical data of gold, silver and copper pass through the
//!   Kramers-Kronig transform to the imaginary frequency axis.
//! - C-1535 (Closed/Negative-Result): no quadratic Casimir value or dimension of an
//!   exceptional group matches the tested flux counts. The name is shared; the quantity
//!   is unrelated to the force.
//!
//! ## Withdrawn
//!
//! - A weakening of the force at short distance caused by sedenion zero divisors. No
//!   coupling between the algebra and the field modes was given, so the statement
//!   predicted no number.
//! - A deviation from the corrected force as evidence for that model. A deviation first
//!   measures the missing corrections.
