//! H1 measures signed amplitude recovery through a one-parameter NFW refit.
//! Each trial fits a noisy curve and both signs of one harmonic perturbation.
//! All three residuals use the true model's scale and the same radial samples.
//! A zero-amplitude cell has undefined gain. With noise removed, only the
//! numerical fit residual remains in that cell, so its score is undefined.
//! The gate measures mean amplitude loss on synthetic curves only.

use crate::common::{
    SyntheticGalaxy, Verdict, detection_snr, fourier_power_at_wavenumbers, galaxy_with_fit_errors,
    inject_zd_signal, nfw_v_circ, predicted_wavenumbers_cd16, rms,
};
use cosmology_core::nfw_utils;
use rayon::prelude::*;

/// All H1 arms use five percent of model speed with the shared 1 km/s floor.
pub const FIT_ERROR_FRACTION: f64 = 0.05;

// ---------------------------------------------------------------------------
// Configuration
// ---------------------------------------------------------------------------

/// Parameters for the H1 experiment.
#[derive(Debug, Clone)]
pub struct H1Config {
    /// Number of synthetic galaxies per (\alpha, seed) cell.
    pub n_galaxies: usize,
    /// \alpha_zd injection amplitudes to sweep.
    pub alpha_values: Vec<f64>,
    /// RNG seeds for each independent realization.
    pub seeds: Vec<u64>,
    /// Maximum mean fractional amplitude loss in this synthetic experiment.
    pub absorption_gate_threshold: f64,
    /// Number of radial points per synthetic rotation curve.
    pub n_radial_points: usize,
    /// Fractional Gaussian noise on velocities.
    pub noise_frac: f64,
}

impl Default for H1Config {
    fn default() -> Self {
        Self {
            n_galaxies: 500,
            alpha_values: vec![0.0, 0.005, 0.01, 0.02],
            seeds: vec![1, 2, 3, 4, 5],
            absorption_gate_threshold: 0.60,
            n_radial_points: 30,
            noise_frac: FIT_ERROR_FRACTION,
        }
    }
}

// ---------------------------------------------------------------------------
// Per-galaxy result
// ---------------------------------------------------------------------------

/// Result from a single galaxy injection-recovery trial.
#[derive(Debug, Clone)]
pub struct GalaxyInjectionResult {
    /// Injected \alpha_zd.
    pub alpha_injected: f64,
    /// Fourier power of the known fractional template.
    pub injected_power: f64,
    /// Fourier power of the positive injection's paired residual change.
    pub recovered_power: f64,
    /// Projection onto the positive and negative templates, respectively.
    pub gain_positive: Option<f64>,
    pub gain_negative: Option<f64>,
    /// Peak Fourier amplitude divided by fractional residual RMS in the positive arm.
    pub snr: Option<f64>,
    pub fractional_residual_rms: f64,
}

#[derive(Debug, Clone)]
pub struct CellResult {
    pub alpha: f64,
    pub seed: u64,
    pub gain_positive: Option<f64>,
    pub gain_negative: Option<f64>,
    pub mean_gain: Option<f64>,
    /// One minus signed amplitude gain. Amplification yields negative loss.
    pub mean_absorption: Option<f64>,
    pub std_absorption: Option<f64>,
    pub mean_snr: Option<f64>,
    pub mean_fractional_residual_rms: f64,
    pub n_galaxies: usize,
}

#[derive(Debug, Clone)]
pub struct H1Result {
    pub cells: Vec<CellResult>,
    /// Equal-weight mean across the positive-amplitude cells.
    pub mean_gain: Option<f64>,
    pub mean_absorption: Option<f64>,
    pub verdict: Verdict,
    pub summary: String,
}

/// 1D bounded NFW fit on a rotation curve (r, v_obs).
///
/// Performs a coarse grid search plus golden-section refinement over log_m200
/// to minimize chi-squared. Returns best-fit M_200.
fn fit_nfw_to_curve(r: &[f64], v_obs: &[f64], v_err: &[f64], z: f64) -> f64 {
    // The coarse grid spans 9 to 14 dex and brackets both ends of the 11 to 13 dex sample.
    let mut best_chi2 = f64::MAX;
    let mut best_log_m = 11.0;

    for i in -20..=80 {
        let log_m = 10.0 + 0.05 * f64::from(i);
        let chi2 = chi2_at(log_m, r, v_obs, v_err, z);
        if chi2 < best_chi2 {
            best_chi2 = chi2;
            best_log_m = log_m;
        }
    }

    // Golden-section refinement (±0.1 dex around best)
    let (mut a, mut b) = (best_log_m - 0.1, best_log_m + 0.1);
    let gr = 0.6180339887;
    for _ in 0..40 {
        let c = b - gr * (b - a);
        let d = a + gr * (b - a);
        let fc = chi2_at(c, r, v_obs, v_err, z);
        let fd = chi2_at(d, r, v_obs, v_err, z);
        if fc < fd {
            b = d;
        } else {
            a = c;
        }
    }
    10.0_f64.powf(0.5 * (a + b))
}

fn chi2_at(log_m: f64, r: &[f64], v_obs: &[f64], v_err: &[f64], z: f64) -> f64 {
    let m200 = 10.0_f64.powf(log_m);
    r.iter()
        .zip(v_obs.iter())
        .zip(v_err.iter())
        .map(|((&ri, &vo), &ve)| {
            let vm = nfw_v_circ(ri, m200, z);
            let d = (vo - vm) / ve.max(1.0);
            d * d
        })
        .sum()
}

/// The signed projection measures response along the known template. The
/// subtraction cancels the same realized noise in the two fitted curves.
fn paired_gain(baseline: &[f64], perturbed: &[f64], template: &[f64]) -> Option<f64> {
    if baseline.len() != template.len() || perturbed.len() != template.len() {
        return None;
    }
    let norm = template.iter().map(|s| s * s).sum::<f64>();
    if !norm.is_finite() || norm <= 0.0 {
        return None;
    }
    let gain = perturbed
        .iter()
        .zip(baseline)
        .zip(template)
        .map(|((&y, &b), &s)| (y - b) * s)
        .sum::<f64>()
        / norm;
    gain.is_finite().then_some(gain)
}

fn h1_galaxy(log_m200: f64, n_points: usize, noise_frac: f64, seed: u64) -> SyntheticGalaxy {
    galaxy_with_fit_errors(
        log_m200,
        0.03,
        n_points,
        noise_frac,
        FIT_ERROR_FRACTION,
        seed,
    )
}

fn run_single_galaxy(
    log_m200_true: f64,
    alpha: f64,
    seed: u64,
    n_points: usize,
    noise_frac: f64,
) -> GalaxyInjectionResult {
    let galaxy = h1_galaxy(log_m200_true, n_points, noise_frac, seed);
    let z = galaxy.meta.z;
    let m200_true = 10.0_f64.powf(log_m200_true);
    let r_s = nfw_utils::nfw_params_from_mass(m200_true, z).r_s_kpc;
    let r: Vec<_> = galaxy.rotation_curve.iter().map(|p| p.r_kpc).collect();
    let x: Vec<_> = r.iter().map(|&ri| ri / r_s).collect();
    let v_model: Vec<_> = r.iter().map(|&ri| nfw_v_circ(ri, m200_true, z)).collect();
    let v_err: Vec<_> = galaxy.rotation_curve.iter().map(|p| p.v_err).collect();
    let mut template = vec![0.0; x.len()];
    inject_zd_signal(&x, &mut template, alpha, seed.wrapping_add(1_000_000));

    // Every arm shares the true model denominator. Only the fitted mass varies.
    let residuals = |sign: f64| -> Vec<f64> {
        let observed: Vec<_> = galaxy
            .rotation_curve
            .iter()
            .zip(&v_model)
            .zip(&template)
            .map(|((p, &vm), &s)| p.v_obs + sign * vm * s)
            .collect();
        let mass = fit_nfw_to_curve(&r, &observed, &v_err, z);
        r.iter()
            .zip(observed)
            .zip(&v_model)
            .map(|((&ri, vo), &vm)| (vo - nfw_v_circ(ri, mass, z)) / vm)
            .collect()
    };
    let baseline = residuals(0.0);
    let positive = if alpha > 0.0 {
        residuals(1.0)
    } else {
        baseline.clone()
    };
    let gain_positive = paired_gain(&baseline, &positive, &template);
    let gain_negative = if alpha > 0.0 {
        paired_gain(&baseline, &residuals(-1.0), &template).map(|g| -g)
    } else {
        None
    };
    let change: Vec<_> = positive.iter().zip(&baseline).map(|(p, b)| p - b).collect();
    let wavenumbers = predicted_wavenumbers_cd16();
    let power = |series: &[f64]| fourier_power_at_wavenumbers(&x, series, &wavenumbers);
    GalaxyInjectionResult {
        alpha_injected: alpha,
        injected_power: power(&template).iter().sum(),
        recovered_power: power(&change).iter().sum(),
        gain_positive,
        gain_negative,
        snr: (noise_frac > 0.0 || alpha > 0.0).then(|| detection_snr(&power(&positive), &positive)),
        fractional_residual_rms: rms(&positive),
    }
}

fn cell(config: &H1Config, alpha: f64, seed: u64) -> CellResult {
    let dm = 2.0 / (config.n_galaxies as f64 - 1.0).max(1.0);
    let results: Vec<_> = (0..config.n_galaxies)
        .map(|i| {
            run_single_galaxy(
                11.0 + dm * i as f64,
                alpha,
                seed.wrapping_mul(100_000).wrapping_add(i as u64),
                config.n_radial_points,
                config.noise_frac,
            )
        })
        .collect();
    let n = results.len() as f64;
    let gain_positive = results
        .iter()
        .map(|r| r.gain_positive)
        .sum::<Option<f64>>()
        .map(|s| s / n);
    let gain_negative = results
        .iter()
        .map(|r| r.gain_negative)
        .sum::<Option<f64>>()
        .map(|s| s / n);
    let mean_gain = gain_positive.zip(gain_negative).map(|(p, m)| (p + m) / 2.0);
    let std_absorption = mean_gain.and_then(|mean| {
        let sum = results
            .iter()
            .map(|r| {
                let gain = (r.gain_positive? + r.gain_negative?) / 2.0;
                Some((gain - mean).powi(2))
            })
            .sum::<Option<f64>>()?;
        Some((sum / n).sqrt())
    });
    CellResult {
        alpha,
        seed,
        gain_positive,
        gain_negative,
        mean_gain,
        mean_absorption: mean_gain.map(|g| 1.0 - g),
        std_absorption,
        mean_snr: results
            .iter()
            .map(|r| r.snr)
            .sum::<Option<f64>>()
            .map(|s| s / n),
        mean_fractional_residual_rms: results
            .iter()
            .map(|r| r.fractional_residual_rms)
            .sum::<f64>()
            / n,
        n_galaxies: results.len(),
    }
}

fn verdict_for_loss(loss: Option<f64>, limit: f64) -> Verdict {
    match loss {
        Some(value) if value.is_finite() && value <= limit => Verdict::Pass,
        Some(value) if value.is_finite() => Verdict::Fail,
        _ => Verdict::Uncertain,
    }
}

pub fn run_h1(config: &H1Config) -> H1Result {
    let valid = config.n_galaxies > 0
        && config.n_radial_points > 1
        && config.noise_frac.is_finite()
        && config.noise_frac >= 0.0
        && config
            .alpha_values
            .iter()
            .all(|a| a.is_finite() && *a >= 0.0)
        && (0.0..=1.0).contains(&config.absorption_gate_threshold);
    let tasks: Vec<_> = config
        .alpha_values
        .iter()
        .flat_map(|&a| config.seeds.iter().map(move |&s| (a, s)))
        .collect();
    let cells: Vec<_> = if valid {
        tasks.par_iter().map(|&(a, s)| cell(config, a, s)).collect()
    } else {
        Vec::new()
    };
    let controls: Vec<_> = cells.iter().filter(|c| c.alpha > 0.0).collect();
    let mean_gain = if controls.is_empty() {
        None
    } else {
        controls
            .iter()
            .map(|c| c.mean_gain)
            .sum::<Option<f64>>()
            .map(|sum| sum / controls.len() as f64)
            .filter(|g| g.is_finite())
    };
    let mean_absorption = mean_gain.map(|g| 1.0 - g);
    let verdict = verdict_for_loss(mean_absorption, config.absorption_gate_threshold);
    let summary = format!(
        "Synthetic prefit signed gain={mean_gain:?}, amplitude loss={mean_absorption:?}, limit={}, positive cells={}, galaxies/cell={}, verdict={verdict:?}",
        config.absorption_gate_threshold,
        controls.len(),
        config.n_galaxies
    );
    H1Result {
        cells,
        mean_gain,
        mean_absorption,
        verdict,
        summary,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::generate_synthetic_galaxy;

    #[test]
    fn removing_noise_preserves_fit_weights_and_exposes_the_numerical_floor() {
        let noisy = h1_galaxy(12.0, 30, 0.05, 42);
        let exact = h1_galaxy(12.0, 30, 0.0, 42);
        assert_eq!(noisy.rotation_curve.len(), 30);
        assert_eq!(exact.rotation_curve.len(), 30);
        assert_ne!(
            noisy.rotation_curve[0].v_obs.to_bits(),
            exact.rotation_curve[0].v_obs.to_bits()
        );
        for (a, b) in noisy.rotation_curve.iter().zip(&exact.rotation_curve) {
            assert_eq!(a.r_kpc.to_bits(), b.r_kpc.to_bits());
            assert_eq!(a.v_err.to_bits(), b.v_err.to_bits());
            assert_eq!(b.v_err.to_bits(), (0.05 * b.v_obs).max(1.0).to_bits());
        }
        let config = H1Config {
            n_galaxies: 3,
            seeds: vec![42],
            alpha_values: vec![0.0, 0.01],
            noise_frac: 0.0,
            ..H1Config::default()
        };
        let result = run_h1(&config);
        let baseline = &result.cells[0];
        assert_eq!(baseline.mean_snr, None);
        assert!(baseline.mean_fractional_residual_rms < 1e-8);
        assert!(result.cells[1].mean_snr.is_some());
        assert!(result.cells[1].mean_gain.is_some());
        assert!(run_single_galaxy(12.0, 0.0, 42, 30, 0.05).snr.is_some());
    }

    #[test]
    fn six_point_fit_allows_excursions_beyond_the_simulated_mass_range() {
        for log_mass in [10.9, 13.1] {
            let galaxy = h1_galaxy(log_mass, 6, 0.0, 42);
            let points = &galaxy.rotation_curve;
            let radii: Vec<_> = points.iter().map(|p| p.r_kpc).collect();
            let speeds: Vec<_> = points.iter().map(|p| p.v_obs).collect();
            let errors: Vec<_> = points.iter().map(|p| p.v_err).collect();
            let fit = fit_nfw_to_curve(&radii, &speeds, &errors, 0.03);
            assert!((fit.log10() - log_mass).abs() < 1e-8);
        }
    }

    #[test]
    fn paired_projection_preserves_sign_and_amplification() {
        let baseline = [4.1, -5.0, 2.2];
        let signal = [0.003, -0.001, 0.002];
        for (expected, expected_verdict) in [
            (1.0, Verdict::Pass),
            (0.0, Verdict::Fail),
            (-1.0, Verdict::Fail),
            (1.25, Verdict::Pass),
        ] {
            let response: Vec<_> = baseline
                .iter()
                .zip(signal)
                .map(|(&b, s)| b + expected * s)
                .collect();
            let actual = paired_gain(&baseline, &response, &signal).unwrap();
            assert!((actual - expected).abs() < 1e-9);
            let verdict = verdict_for_loss(Some(1.0 - actual), 0.60);
            assert_eq!(verdict, expected_verdict);
        }
        assert_eq!(paired_gain(&baseline, &baseline, &[0.0; 3]), None);
        assert_eq!(paired_gain(&baseline, &baseline[..2], &signal), None);
        assert_eq!(paired_gain(&baseline, &[f64::NAN; 3], &signal), None);
    }

    #[test]
    fn empty_or_zero_only_cannot_certify_recovery() {
        let config = H1Config {
            n_galaxies: 2,
            alpha_values: vec![0.0],
            seeds: vec![7],
            ..H1Config::default()
        };
        let result = run_h1(&config);
        assert_eq!(result.cells[0].mean_gain, None);
        assert_eq!(result.mean_absorption, None);
        assert_eq!(result.verdict, Verdict::Uncertain);
        for incomplete in [
            H1Config {
                seeds: vec![],
                ..H1Config::default()
            },
            H1Config {
                n_galaxies: 0,
                ..H1Config::default()
            },
            H1Config {
                alpha_values: vec![],
                ..H1Config::default()
            },
            H1Config {
                n_radial_points: 0,
                ..H1Config::default()
            },
        ] {
            assert_eq!(run_h1(&incomplete).verdict, Verdict::Uncertain);
        }
    }

    #[test]
    fn both_signs_use_the_same_template_and_noise() {
        let config = H1Config {
            n_galaxies: 10,
            alpha_values: vec![0.0, 0.01],
            seeds: vec![42],
            ..H1Config::default()
        };
        let result = run_h1(&config);
        assert_eq!(result.cells.len(), 2);
        let c = &result.cells[1];
        assert!(c.gain_positive.unwrap() > 0.4);
        assert!(c.gain_negative.unwrap() > 0.4);
        assert_eq!(result.verdict, Verdict::Pass);
        let trial = |noise| run_single_galaxy(12.0, 0.02, 42, 30, noise);
        assert_eq!(
            trial(0.0).injected_power.to_bits(),
            trial(0.05).injected_power.to_bits()
        );
        let zero = run_single_galaxy(12.0, 0.0, 42, 30, 0.05);
        assert_eq!(zero.injected_power.to_bits(), 0.0_f64.to_bits());
        assert_eq!(zero.gain_positive, None);
    }

    /// Verify that fit_nfw_to_curve can recover the input mass.
    #[test]
    fn test_nfw_fit_recovery() {
        let log_m_true = 12.0;
        let z = 0.03;
        let galaxy = generate_synthetic_galaxy(log_m_true, z, 30, 0.01, 999);
        let r: Vec<f64> = galaxy.rotation_curve.iter().map(|p| p.r_kpc).collect();
        let v: Vec<f64> = galaxy.rotation_curve.iter().map(|p| p.v_obs).collect();
        let e: Vec<f64> = galaxy.rotation_curve.iter().map(|p| p.v_err).collect();
        let m_fit = fit_nfw_to_curve(&r, &v, &e, z);
        let log_m_fit = m_fit.log10();
        // Should recover within ~0.2 dex
        assert!(
            (log_m_fit - log_m_true).abs() < 0.3,
            "NFW fit should recover input mass: got {:.2} vs {:.2}",
            log_m_fit,
            log_m_true
        );
    }
}
