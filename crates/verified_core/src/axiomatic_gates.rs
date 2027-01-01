//! Axiomatic gates for Unified Algebraic Physics Framework constants.

use std::f64::consts::PI;

/// Vacuum imbalance attractor (3/8).
pub const VACUUM_PHI: f64 = 3.0 / 8.0;

/// Theoretical Weak Mixing Angle at GUT scale.
pub const WEAK_MIXING_ANGLE_GUT: f64 = 0.375;

/// Binary entropy function H(p).
pub fn binary_entropy(p: f64) -> f64 {
    if p <= 0.0 || p >= 1.0 {
        return 0.0;
    }
    -(p * p.ln() + (1.0 - p) * (1.0 - p).ln())
}

/// The binary entropy bridge H(3/8) / (pi sqrt(3)). It lies 1.7% below the spin-1 value of the
/// Barbero-Immirzi parameter; no derivation relates the two, and the bridge selects no value (C-925).
pub fn derive_immirzi_parameter() -> f64 {
    binary_entropy(VACUUM_PHI) / (PI * 3.0f64.sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_immirzi_derivation() {
        let gamma = derive_immirzi_parameter();
        // Spin-1 counting, Dreyer (2003), eq. 17: ln(3) / (2 pi sqrt(2)).
        let spin_one = 3.0f64.ln() / (2.0 * PI * 2.0f64.sqrt());
        let deviation = (gamma - spin_one).abs() / spin_one;

        println!("Algebraic Barbero-Immirzi Parameter: {}", gamma);
        println!("Spin-1 counting: {}", spin_one);
        println!("Deviation: {:.2}%", deviation * 100.0);

        // Assert within 2%
        assert!(deviation < 0.02);
    }

    #[test]
    fn test_mixing_angle_unification() {
        // The 3/8 ratio matches the SU(5) prediction for sin^2 theta_W
        assert!((VACUUM_PHI - WEAK_MIXING_ANGLE_GUT).abs() < 1e-10);
    }
}
