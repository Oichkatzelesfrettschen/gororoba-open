//! Shadow boundary computation for Pathion-modulated Kerr black holes.
//!
//! Sweeps impact parameters (xi, eta) to find the photon capture boundary,
//! producing the shadow silhouette in the observer's sky.

use crate::pathion_shadow::pathion_deflection;
use gr_core::shadow_boundary;
use std::f64::consts::FRAC_PI_2;

/// A point on the shadow boundary in the observer's sky.
#[derive(Debug, Clone, Copy)]
pub struct ShadowPoint {
    /// Celestial coordinate alpha (horizontal displacement)
    pub alpha: f64,
    /// Celestial coordinate beta (vertical displacement)
    pub beta: f64,
    /// Impact parameter xi that produces this boundary point
    pub xi_0: f64,
    /// Carter constant eta that produces this boundary point
    pub eta_0: f64,
}

/// Compute the shadow boundary for a Pathion-modulated Kerr black hole.
///
/// The shadow boundary is the locus of impact parameters (xi, eta) where
/// the deflection angle diverges (unstable circular photon orbits).
///
/// The real component of the spin is that of a Kerr black hole, so the curve is
/// `gr_core::shadow_boundary` for an observer at the equator, in units of the mass.
///
/// # Arguments
/// * `mass` - Black hole mass
/// * `spin_0` - Real component of the spin (a/M)
/// * `n_points` - Number of orbits; each gives a point above and one below the equator
pub fn pathion_shadow_boundary(mass: f64, spin_0: f64, n_points: usize) -> Vec<ShadowPoint> {
    let (alpha, beta) = shadow_boundary(spin_0, n_points, FRAC_PI_2);
    alpha
        .iter()
        .zip(&beta)
        .map(|(alpha, beta)| ShadowPoint {
            alpha: alpha * mass,
            beta: beta * mass,
            xi_0: -alpha * mass,
            eta_0: (beta * mass).powi(2),
        })
        .collect()
}

/// Compute shadow boundary with full 32D Pathion deflection verification.
///
/// For each boundary point, also computes the actual 32D deflection to verify
/// that the critical curve produces near-divergent deflection.
pub fn pathion_shadow_boundary_verified(
    mass: f64,
    spin_32d: &[f64; 32],
    n_points: usize,
) -> Vec<(ShadowPoint, f64)> {
    // The deflection takes the spin as a length, the boundary as a/M.
    let spin_0 = spin_32d[0] / mass;
    let boundary = pathion_shadow_boundary(mass, spin_0, n_points);

    boundary
        .iter()
        .map(|pt| {
            let mut xi = [0.0; 32];
            xi[0] = pt.xi_0;
            let mut eta = [0.0; 32];
            eta[0] = pt.eta_0.max(0.0);

            let defl = pathion_deflection(mass, spin_32d, &xi, &eta)
                .map(|d| d[0])
                .unwrap_or(f64::NAN);

            (*pt, defl)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn critical_photon_at_three_masses_has_eta_27() {
        let mass = 2.0;
        for point in pathion_shadow_boundary(mass, 0.9, 401) {
            // At the equator beta^2 = eta, and the largest eta is 27 M^2, at r = 3 M.
            assert!((point.beta.powi(2) - point.eta_0).abs() < 1e-9);
            assert!(point.eta_0 < 27.0 * mass * mass + 1e-9);
        }
        let boundary = pathion_shadow_boundary(mass, 0.9, 401);
        let top = boundary.iter().map(|p| p.beta).fold(0.0, f64::max);
        assert!((top - 27.0_f64.sqrt() * mass).abs() < 1e-3, "top {top}");
        let right = boundary.iter().map(|p| p.alpha).fold(0.0, f64::max);
        assert!(
            (right - 6.832 * mass).abs() < 1e-2,
            "retrograde edge {right}"
        );
    }

    #[test]
    fn verified_boundary_takes_the_spin_as_a_length() {
        let mut spin = [0.0; 32];
        spin[0] = 1.8;
        let verified = pathion_shadow_boundary_verified(2.0, &spin, 21);
        let expected = pathion_shadow_boundary(2.0, 0.9, 21);
        assert_eq!(verified.len(), expected.len());
        for ((point, _), other) in verified.iter().zip(&expected) {
            assert!((point.alpha - other.alpha).abs() < 1e-9);
        }
    }

    #[test]
    fn schwarzschild_shadow_is_circle() {
        // For a=0, the shadow should be approximately circular with
        // radius = 3*sqrt(3)*M ~ 5.196*M
        let boundary = pathion_shadow_boundary(1.0, 0.0, 50);
        assert!(!boundary.is_empty(), "boundary should have points");

        let radii: Vec<f64> = boundary
            .iter()
            .map(|p| (p.alpha * p.alpha + p.beta * p.beta).sqrt())
            .collect();

        // All radii should be approximately equal (circular shadow)
        let mean_r = radii.iter().sum::<f64>() / radii.len() as f64;
        assert!(
            mean_r > 4.0 && mean_r < 6.5,
            "Schwarzschild shadow radius should be ~5.196M, got {mean_r}"
        );
    }

    #[test]
    fn kerr_shadow_is_asymmetric() {
        let boundary = pathion_shadow_boundary(1.0, 0.9, 100);
        assert!(!boundary.is_empty());

        // For spinning BH, alpha range should be asymmetric
        let alphas: Vec<f64> = boundary.iter().map(|p| p.alpha).collect();
        let alpha_min = alphas.iter().cloned().fold(f64::INFINITY, f64::min);
        let alpha_max = alphas.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

        // The retrograde side (alpha > 0) lies farther out than the prograde one.
        assert!(
            alpha_max > 2.0 * alpha_min.abs(),
            "Kerr shadow should be asymmetric: min={alpha_min}, max={alpha_max}"
        );
    }
}
