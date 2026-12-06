// SPDX-License-Identifier: MIT
//! Ideal temporal double switch: impedance Z1 -> Z2 -> Z1 in a homogeneous medium.
//!
//! Model. The medium is lossless, nondispersive and unbounded, and each switch is
//! instantaneous and source-free, so the wavenumber k is conserved and D and B are
//! continuous across a switch. In wave-action coordinates (forward and backward
//! amplitudes normalized so that |a+|^2 - |a-|^2 is conserved) one switch from Z1 to
//! Z2 is the hyperbolic rotation `S(r) = [[cosh r, sinh r], [sinh r, cosh r]]` with
//! r = ln(Z2 / Z1) / 2. The interval between the switches advances the forward and
//! backward waves by e^(-i phi) and e^(+i phi), phi = omega_2 T. The double switch is
//!
//!   M = S(-r) diag(e^(-i phi), e^(i phi)) S(r),
//!
//! fixed up to the mode and sign convention of the two amplitudes. Its lower-left
//! entry is beta = i sinh(2r) sin(phi), so |beta|^2 = sinh^2(2r) sin^2(phi): the
//! backward wave vanishes at phi = 0 and pi (dark) and peaks at phi = pi/2 (bright).
//! M conserves wave action, M^dagger sigma_z M = sigma_z, so |alpha|^2 - |beta|^2 = 1;
//! the drive supplies the energy difference, which this normalization does not track.
//!
//! Scope. The map is the established ideal temporal slab, used here as a calibration
//! control: the dark and bright values are the paired fixtures against which a model
//! with finite switching time, dispersion or loss is compared. The microwave
//! time-interface measurements of Moussa et al., Nature Physics 19(6) (2023),
//! doi:10.1038/s41567-023-01975-y, are the external comparison and stay untested here,
//! since that comparison needs the measured complex phase or a sweep of the slab duration.
//! The observable is the phase-sensitive backward amplitude; the sum of the two
//! single-switch reflected intensities is phase-blind and cannot produce the dark point.

use num_complex::Complex64;

/// A 2 x 2 complex matrix acting on (forward, backward) wave-action amplitudes.
pub type Transfer = [[Complex64; 2]; 2];

/// Squeeze parameter r = ln(Z2 / Z1) / 2 of a switch from impedance Z1 to Z2.
///
/// # Panics
///
/// Panics unless both impedances are finite and positive.
#[must_use]
pub fn switch_squeeze(z1: f64, z2: f64) -> f64 {
    assert!(
        z1.is_finite() && z2.is_finite() && z1 > 0.0 && z2 > 0.0,
        "impedances must be finite and positive: z1 = {z1}, z2 = {z2}"
    );
    (z2 / z1).ln() / 2.0
}

/// One instantaneous switch, `S(r) = [[cosh r, sinh r], [sinh r, cosh r]]`.
#[must_use]
pub fn switch(r: f64) -> Transfer {
    let c = Complex64::new(r.cosh(), 0.0);
    let s = Complex64::new(r.sinh(), 0.0);
    [[c, s], [s, c]]
}

/// Free evolution of the forward and backward waves over phase phi.
#[must_use]
pub fn propagate(phi: f64) -> Transfer {
    let zero = Complex64::new(0.0, 0.0);
    [
        [Complex64::from_polar(1.0, -phi), zero],
        [zero, Complex64::from_polar(1.0, phi)],
    ]
}

/// The product a b of two transfer maps (b acts first).
#[must_use]
pub fn compose(a: &Transfer, b: &Transfer) -> Transfer {
    let mut out = [[Complex64::new(0.0, 0.0); 2]; 2];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = a[i][0] * b[0][j] + a[i][1] * b[1][j];
        }
    }
    out
}

/// The double switch Z1 -> Z2 -> Z1 with phase phi = omega_2 T accumulated at Z2.
#[must_use]
pub fn double_switch(z1: f64, z2: f64, phi: f64) -> Transfer {
    let r = switch_squeeze(z1, z2);
    compose(&switch(-r), &compose(&propagate(phi), &switch(r)))
}

/// |beta|^2, the backward wave produced from a unit forward wave.
#[must_use]
pub fn backward_power(m: &Transfer) -> f64 {
    m[1][0].norm_sqr()
}

/// |alpha|^2 - |beta|^2 for a unit forward input; 1 for a wave-action-conserving map.
#[must_use]
pub fn wave_action(m: &Transfer) -> f64 {
    m[0][0].norm_sqr() - m[1][0].norm_sqr()
}

/// Closed form sinh^2(2r) sin^2(phi) of the double-switch backward power.
#[must_use]
pub fn double_switch_backward_power(z1: f64, z2: f64, phi: f64) -> f64 {
    let r = switch_squeeze(z1, z2);
    (2.0 * r).sinh().powi(2) * phi.sin().powi(2)
}

/// The phase-blind model: the two single-switch reflected intensities added,
/// |beta_1|^2 |alpha_2|^2 + |alpha_1|^2 |beta_2|^2 = 2 sinh^2(r) cosh^2(r). It does not
/// depend on phi and equals the phase average sinh^2(2r) / 2 of the coherent power.
#[must_use]
pub fn incoherent_backward_power(z1: f64, z2: f64) -> f64 {
    let r = switch_squeeze(z1, z2);
    let (c2, s2) = (r.cosh().powi(2), r.sinh().powi(2));
    2.0 * s2 * c2
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    const TOL: f64 = 1e-14;

    #[test]
    fn dark_and_bright_fixtures_at_impedance_ratio_two() {
        let expected = [
            (0.0, 0.0),
            (FRAC_PI_4, 9.0 / 32.0),
            (FRAC_PI_2, 9.0 / 16.0),
            (PI, 0.0),
        ];
        for (phi, power) in expected {
            let m = double_switch(1.0, 2.0, phi);
            assert!(
                (backward_power(&m) - power).abs() < TOL,
                "phi = {phi}: {}",
                backward_power(&m)
            );
        }
    }

    #[test]
    fn matrix_matches_closed_form_and_conserves_wave_action() {
        for ratio in [0.25, 0.5, 1.5, 2.0, 7.0] {
            for step in 0..=16 {
                let phi = f64::from(step) * PI / 8.0;
                let m = double_switch(1.0, ratio, phi);
                let closed = double_switch_backward_power(1.0, ratio, phi);
                assert!(
                    (backward_power(&m) - closed).abs() < 1e-12 * (1.0 + closed),
                    "{ratio} {phi}"
                );
                assert!(
                    (wave_action(&m) - 1.0).abs() < 1e-12 * (1.0 + closed),
                    "{ratio} {phi}"
                );
                // sinh(2r) = sinh(ln(Z2 / Z1)) = (ratio - 1 / ratio) / 2, independent of switch_squeeze.
                let lower_left = Complex64::new(0.0, 0.5 * (ratio - 1.0 / ratio) * phi.sin());
                assert!(
                    (m[1][0] - lower_left).norm() < 1e-12 * (1.0 + closed),
                    "{ratio} {phi}"
                );
            }
        }
    }

    #[test]
    fn squeeze_sign_and_bright_amplitude_at_impedance_ratio_two() {
        assert!((switch_squeeze(1.0, 2.0) - std::f64::consts::LN_2 / 2.0).abs() < TOL);
        let beta = double_switch(1.0, 2.0, FRAC_PI_2)[1][0];
        assert!(
            beta.re.abs() < TOL && (beta.im - 0.75).abs() < TOL,
            "{beta}"
        );
    }

    #[test]
    fn matched_impedance_produces_no_backward_wave() {
        for step in 0..8 {
            let m = double_switch(3.0, 3.0, f64::from(step));
            assert!(backward_power(&m) < TOL);
        }
    }

    #[test]
    fn single_switch_reflection_is_the_mismatch_formula() {
        // |beta|^2 = sinh^2 r = (Z2 - Z1)^2 / (4 Z1 Z2) for one switch.
        for (z1, z2) in [(1.0, 2.0), (2.0, 1.0), (1.0, 5.0)] {
            let single = switch(switch_squeeze(z1, z2));
            let formula = (z2 - z1) * (z2 - z1) / (4.0 * z1 * z2);
            assert!((backward_power(&single) - formula).abs() < TOL, "{z1} {z2}");
        }
    }

    #[test]
    fn phase_blind_sum_misses_the_dark_point() {
        // The incoherent sum of the two reflections is phi-independent and nonzero,
        // so it fails the phi = 0 fixture that the coherent map passes.
        let incoherent = incoherent_backward_power(1.0, 2.0);
        assert!((incoherent - 9.0 / 32.0).abs() < TOL, "{incoherent}");
        assert!(backward_power(&double_switch(1.0, 2.0, 0.0)) < TOL);
        assert!(incoherent > 0.25);
        let r = switch_squeeze(1.0, 2.0);
        assert!((incoherent - (2.0 * r).sinh().powi(2) / 2.0).abs() < TOL);
    }

    #[test]
    #[should_panic(expected = "impedances must be finite and positive")]
    fn nonpositive_impedance_is_rejected() {
        let _ = switch_squeeze(0.0, 1.0);
    }
}
