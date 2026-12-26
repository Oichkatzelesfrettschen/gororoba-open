//! Quantum Cosmology with Regularized Bounce.
//!
//! The de Broglie-Bohm trajectory of the scale factor in a dust-filled flat
//! universe is a(t) = a_b [1 + (t/t_b)^2]^{1/3} (Pinto-Neto & Fabris 2013,
//! eq. 88 at w = 0, where the lapse is 1). With x = (a/a_b)^3 it gives
//!
//!   H^2 = (4 / (9 t_b^2)) (x - 1) / x^2 = Omega_m (a^{-3} - a_b^3 a^{-6})
//!
//! in units of H_0, with Omega_m = 4 a_b^3 / (9 t_b^2). The quantum term is
//! a repulsive a^{-6} term of strength q_corr = Omega_m a_b^3. This module adds
//! a cosmological constant, which the source does not contain, and closes the
//! sum at a = 1. The bounce then satisfies q_corr = Omega_m a_b^3 +
//! Omega_Lambda a_b^6, whose last term is negligible for a_b << 1:
//!
//!   E^2(z) = Omega_m (1+z)^3 + (1 - Omega_m + q_corr) - q_corr (1+z)^6
//!
//! The evolution equation is the time derivative of this constraint, so the
//! simulation and the distance, BAO and CMB observables share one model.
//!
//! Includes:
//! - Bounce cosmology ODE simulation (RK4)
//! - Luminosity distance, distance modulus, CMB shift parameter
//! - BAO sound horizon (Eisenstein & Hu 1998)
//! - Synthetic data generation (SN Ia + BAO)
//! - Joint chi-square fitting with bounded Nelder-Mead optimization
//! - AIC/BIC model comparison vs Lambda-CDM
//!
//! # Literature
//! - Pinto-Neto & Fabris (2013), CQG 30, 143001 [arXiv:1306.0820]
//! - Ashtekar & Singh (2011), CQG 28, 213001 [LQC review]
//! - Peter & Pinto-Neto (2008), PRD 78, 063506 [Bohmian bounce]
//! - Eisenstein & Hu (1998), ApJ 496, 605 [BAO fitting formulae]

use crate::optimizer::{NelderMeadConfig, bounded_nelder_mead, bounded_nelder_mead_single};

/// Speed of light in km/s.
pub const C_KM_S: f64 = 299792.458;

/// Planck 2018 baryon density parameter Omega_b * h^2.
pub const OMEGA_B_H2: f64 = 0.02237;

/// CMB last scattering redshift.
pub const Z_STAR: f64 = 1089.0;

/// Start of a bounce cosmology run: [a, H]
#[derive(Clone, Copy, Debug)]
pub struct BounceState {
    /// Scale factor
    pub a: f64,
    /// Hubble parameter (in units of H_0)
    pub h: f64,
}

/// Parameters for bounce cosmology simulation.
#[derive(Clone, Copy, Debug)]
pub struct BounceParams {
    /// Matter density parameter Omega_m
    pub omega_m: f64,
    /// Quantum correction strength q_corr = Omega_m a_b^3 (dimensionless)
    pub q_corr: f64,
}

impl BounceParams {
    /// Omega_Lambda = 1 - Omega_m + q_corr, the value for which E(z = 0) = 1.
    pub fn omega_lambda(&self) -> f64 {
        1.0 - self.omega_m + self.q_corr
    }

    /// Smallest scale factor, where H = 0. It is 0 for q_corr = 0.
    ///
    /// The positive root y = a^3 of Omega_Lambda y^2 + Omega_m y - q_corr = 0,
    /// written so that a small q_corr loses no digits.
    pub fn bounce_scale_factor(&self) -> f64 {
        let root = (self.omega_m.powi(2) + 4.0 * self.omega_lambda() * self.q_corr).sqrt();
        (2.0 * self.q_corr / (self.omega_m + root)).cbrt()
    }
}

impl Default for BounceParams {
    fn default() -> Self {
        Self {
            omega_m: 0.3,
            q_corr: 0.001,
        }
    }
}

/// Result from bounce cosmology simulation.
#[derive(Clone, Debug)]
pub struct BounceResult {
    /// Time array (dimensionless tau = H_0 * t)
    pub time: Vec<f64>,
    /// Scale factor evolution
    pub a: Vec<f64>,
    /// Hubble parameter evolution (in units of H_0)
    pub h: Vec<f64>,
    /// Deceleration parameter q = -1 - H_dot/H^2
    pub q: Vec<f64>,
}

/// Second derivative of the volume y = a^3 over tau = H_0 t.
///
/// The Friedmann constraint and its time derivative, which is linear, read
///
///   (dy/dtau)^2 = 9 (Omega_Lambda y^2 + Omega_m y - q_corr)
///   d^2y/dtau^2 = (9/2) Omega_m + 9 Omega_Lambda y
///
/// q_corr is the first integral and enters through the start alone, so the
/// equation has no short timescale at the bounce.
fn volume_acceleration(y: f64, params: &BounceParams) -> f64 {
    4.5 * params.omega_m + 9.0 * params.omega_lambda() * y
}

/// RK4 step for the volume y and its derivative v.
fn rk4_step((y, v): (f64, f64), dt: f64, params: &BounceParams) -> (f64, f64) {
    let rhs = |y: f64, v: f64| (v, volume_acceleration(y, params));
    let (k1_y, k1_v) = rhs(y, v);
    let (k2_y, k2_v) = rhs(y + 0.5 * dt * k1_y, v + 0.5 * dt * k1_v);
    let (k3_y, k3_v) = rhs(y + 0.5 * dt * k2_y, v + 0.5 * dt * k2_v);
    let (k4_y, k4_v) = rhs(y + dt * k3_y, v + dt * k3_v);
    (
        y + dt * (k1_y + 2.0 * k2_y + 2.0 * k3_y + k4_y) / 6.0,
        v + dt * (k1_v + 2.0 * k2_v + 2.0 * k3_v + k4_v) / 6.0,
    )
}

/// Simulate bounce cosmology using RK4 integration.
///
/// Starts at the bounce, a = `params.bounce_scale_factor()` and H = 0, and
/// evolves forward in time.
///
/// # Panics
///
/// Panics unless q_corr > 0: without the quantum term no bounce exists.
pub fn simulate_bounce(params: &BounceParams, t_end: f64, steps: usize) -> BounceResult {
    assert!(params.q_corr > 0.0, "a bounce needs q_corr > 0");
    let start = BounceState {
        a: params.bounce_scale_factor(),
        h: 0.0,
    };
    integrate(params, start, t_end, steps)
}

/// RK4 integration of the evolution equation from `start`.
fn integrate(params: &BounceParams, start: BounceState, t_end: f64, steps: usize) -> BounceResult {
    let dt = t_end / steps as f64;
    let mut run = BounceResult {
        time: Vec::with_capacity(steps + 1),
        a: Vec::with_capacity(steps + 1),
        h: Vec::with_capacity(steps + 1),
        q: Vec::with_capacity(steps + 1),
    };
    let y = start.a.powi(3);
    let mut state = (y, 3.0 * y * start.h);
    for i in 0..=steps {
        if i > 0 {
            state = rk4_step(state, dt, params);
        }
        let (y, v) = state;
        let h = v / (3.0 * y);
        let h_dot = volume_acceleration(y, params) / (3.0 * y) - 3.0 * h * h;
        run.time.push(i as f64 * dt);
        run.a.push(y.cbrt());
        run.h.push(h);
        // q = -1 - H_dot / H^2 has no value at H = 0.
        run.q.push(if h * h > 1e-10 {
            -1.0 - h_dot / (h * h)
        } else {
            0.0
        });
    }
    run
}

/// Dimensionless Hubble parameter E(z) = H(z)/H_0 for flat Lambda-CDM.
///
/// E^2(z) = Omega_m * (1+z)^3 + (1 - Omega_m)
pub fn hubble_e_lcdm(z: f64, omega_m: f64) -> f64 {
    (omega_m * (1.0 + z).powi(3) + (1.0 - omega_m)).sqrt()
}

/// Dimensionless Hubble parameter for bounce model.
///
/// E^2(z) = Omega_m (1+z)^3 + (1 - Omega_m + q_corr) - q_corr (1+z)^6
///
/// Returns NaN beyond the redshift of the bounce, which no epoch has.
pub fn hubble_e_bounce(z: f64, omega_m: f64, q_corr: f64) -> f64 {
    let y = (1.0 + z).powi(3);
    (1.0 + omega_m * (y - 1.0) - q_corr * (y * y - 1.0)).sqrt()
}

/// The q_corr whose bounce lies at redshift `z`.
///
/// Data at redshift z exist only for a smaller q_corr. The CMB at z = 1089
/// bounds it by about Omega_m / 1090^3, or 2.5e-10.
pub fn q_corr_limit(omega_m: f64, z: f64) -> f64 {
    let y = (1.0 + z).powi(3);
    (omega_m * (y - 1.0) + 1.0) / (y * y - 1.0)
}

/// Whether the expansion since the bounce covers redshift `z`.
pub(crate) fn bounce_covers(z: f64, omega_m: f64, q_corr: f64) -> bool {
    q_corr == 0.0 || (q_corr > 0.0 && q_corr < q_corr_limit(omega_m, z))
}

/// Whether redshift `z` lies at the bounce or before it. A quadrature samples
/// no end point, so an integral up to such a redshift can come out finite.
fn beyond_bounce(z: f64, omega_m: f64, q_corr: f64) -> bool {
    q_corr > 0.0 && q_corr >= q_corr_limit(omega_m, z)
}

/// Largest fraction of [`q_corr_limit`] that a fit tries. 1/E has an
/// integrable singularity at the bounce, and at this fraction the 80-node
/// rule of [`cmb_shift_parameter`] still holds 2e-6.
pub(crate) const MAX_Q_FRACTION: f64 = 0.99;

/// Luminosity distance d_L(z) in Mpc.
///
/// d_L(z) = (c/H_0) * (1+z) * integral_0^z dz' / E(z')
///
/// Returns NaN from the redshift of the bounce on, which no epoch has.
pub fn luminosity_distance(z: f64, omega_m: f64, h0: f64, q_corr: f64) -> f64 {
    if z <= 0.0 {
        return 0.0;
    }
    if beyond_bounce(z, omega_m, q_corr) {
        return f64::NAN;
    }

    let integral = crate::gl_integrate(
        |zp| {
            if q_corr == 0.0 {
                1.0 / hubble_e_lcdm(zp, omega_m)
            } else {
                1.0 / hubble_e_bounce(zp, omega_m, q_corr)
            }
        },
        0.0,
        z,
        50,
    );

    (C_KM_S / h0) * (1.0 + z) * integral
}

/// Distance modulus mu(z) = 5 * log10(d_L / 10 pc).
pub fn distance_modulus(z: f64, omega_m: f64, h0: f64, q_corr: f64) -> f64 {
    let d_l = luminosity_distance(z, omega_m, h0, q_corr);
    // f64::max returns the other operand for NaN, which would hide a redshift beyond the bounce.
    if d_l.is_nan() {
        return f64::NAN;
    }
    let d_l_pc = d_l * 1e6; // Mpc to pc
    5.0 * (d_l_pc.max(1e-30) / 10.0).log10()
}

/// CMB shift parameter R = sqrt(Omega_m) * d_C(z_*) * H_0 / c.
///
/// Returns NaN when the bounce does not precede `z_star`.
pub fn cmb_shift_parameter(omega_m: f64, q_corr: f64, z_star: f64) -> f64 {
    if beyond_bounce(z_star, omega_m, q_corr) {
        return f64::NAN;
    }
    // In u = ln(1+z) the integrand stays smooth from z = 0 to z = 1089.
    let integral = crate::gl_integrate(
        |u| {
            let z = u.exp_m1();
            let e = if q_corr == 0.0 {
                hubble_e_lcdm(z, omega_m)
            } else {
                hubble_e_bounce(z, omega_m, q_corr)
            };
            (1.0 + z) / e
        },
        0.0,
        z_star.ln_1p(),
        80,
    );

    omega_m.sqrt() * integral
}

/// BAO sound horizon r_d via Eisenstein & Hu (1998) fitting formula.
///
/// r_d ~ 147.05 * (Omega_m * h^2 / 0.1326)^{-0.255}
///       * (Omega_b * h^2 / 0.02273)^{-0.128}  in `Mpc`
pub fn bao_sound_horizon(omega_m: f64, h0: f64) -> f64 {
    let h = h0 / 100.0;
    let omega_mh2 = omega_m * h * h;
    147.05 * (omega_mh2 / 0.1326).powf(-0.255) * (OMEGA_B_H2 / 0.02273).powf(-0.128)
}

/// Fit result for cosmological model.
#[derive(Clone, Debug)]
pub struct FitResult {
    pub omega_m: f64,
    pub h0: f64,
    pub q_corr: f64,
    pub chi2: f64,
    pub n_params: usize,
    pub aic: f64,
    pub bic: f64,
}

/// Chi-square for distance modulus data.
pub fn chi2_distance_modulus(
    z: &[f64],
    mu_obs: &[f64],
    mu_err: &[f64],
    omega_m: f64,
    h0: f64,
    q_corr: f64,
) -> f64 {
    z.iter()
        .zip(mu_obs.iter())
        .zip(mu_err.iter())
        .map(|((&zi, &obs), &err)| {
            let model = distance_modulus(zi, omega_m, h0, q_corr);
            let residual = (obs - model) / err;
            residual * residual
        })
        .sum()
}

// ---------------------------------------------------------------------------
// Synthetic Data Generation
// ---------------------------------------------------------------------------

/// Synthetic supernova data for fitting tests.
#[derive(Clone, Debug)]
pub struct SyntheticSnData {
    pub z: Vec<f64>,
    pub mu_obs: Vec<f64>,
    pub mu_err: Vec<f64>,
}

/// Synthetic BAO data for fitting tests.
#[derive(Clone, Debug)]
pub struct SyntheticBaoData {
    pub z_eff: Vec<f64>,
    pub dv_rd_obs: Vec<f64>,
    pub dv_rd_err: Vec<f64>,
}

/// Generate synthetic Type Ia supernova data following Lambda-CDM.
///
/// Mimics Pantheon+ distribution: redshifts in [0.01, 2.3] with
/// Gaussian distance modulus errors of 0.10-0.15 mag.
pub fn generate_synthetic_sn_data(
    n_sn: usize,
    omega_m_true: f64,
    h0_true: f64,
    seed: u64,
) -> SyntheticSnData {
    use rand::prelude::*;
    use rand_distr::Normal;

    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);

    // Uniform redshifts in [0.01, 2.3], then sorted
    let mut z: Vec<f64> = (0..n_sn)
        .map(|_| rng.random::<f64>() * 2.29 + 0.01)
        .collect();
    z.sort_by(|a: &f64, b: &f64| a.partial_cmp(b).unwrap());

    let mu_true: Vec<f64> = z
        .iter()
        .map(|&zi| distance_modulus(zi, omega_m_true, h0_true, 0.0))
        .collect();

    // Errors uniform in [0.10, 0.15]
    let mu_err: Vec<f64> = (0..n_sn)
        .map(|_| rng.random::<f64>() * 0.05 + 0.10)
        .collect();

    let mu_obs: Vec<f64> = mu_true
        .iter()
        .zip(mu_err.iter())
        .map(|(&mt, &me)| {
            let noise = Normal::new(0.0, me).unwrap();
            mt + rng.sample(noise)
        })
        .collect();

    SyntheticSnData { z, mu_obs, mu_err }
}

/// Generate synthetic BAO data mimicking DESI DR1 measurements.
///
/// Returns distance ratios D_V(z)/r_d at effective redshifts.
pub fn generate_synthetic_bao_data(omega_m_true: f64, h0_true: f64, seed: u64) -> SyntheticBaoData {
    use rand::prelude::*;
    use rand_distr::Normal;

    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);

    let z_eff = vec![0.30, 0.51, 0.71, 0.93, 1.32, 1.49, 2.33];
    let r_d = bao_sound_horizon(omega_m_true, h0_true);

    let dv_rd_true: Vec<f64> = z_eff
        .iter()
        .map(|&zi| {
            let d_l = luminosity_distance(zi, omega_m_true, h0_true, 0.0);
            let d_c = d_l / (1.0 + zi);
            let e_val = hubble_e_lcdm(zi, omega_m_true);
            let d_h = C_KM_S / (h0_true * e_val);
            let d_v = (zi * d_c * d_c * d_h).powf(1.0 / 3.0);
            d_v / r_d
        })
        .collect();

    // 2% errors
    let dv_rd_err: Vec<f64> = dv_rd_true.iter().map(|&v| 0.02 * v).collect();

    let dv_rd_obs: Vec<f64> = dv_rd_true
        .iter()
        .zip(dv_rd_err.iter())
        .map(|(&vt, &ve)| {
            let noise = Normal::new(0.0, ve).unwrap();
            vt + rng.sample(noise)
        })
        .collect();

    SyntheticBaoData {
        z_eff,
        dv_rd_obs,
        dv_rd_err,
    }
}

// ---------------------------------------------------------------------------
// Chi-square Functions for Joint SN + BAO Fitting
// ---------------------------------------------------------------------------

/// Chi-square for supernova distance modulus data with parameter bounds.
///
/// Returns 1e10 for out-of-bounds parameters.
pub fn chi2_sn(omega_m: f64, h0: f64, q_corr: f64, sn: &SyntheticSnData) -> f64 {
    let z_max = sn.z.iter().copied().fold(0.0, f64::max);
    if !(0.01..=0.99).contains(&omega_m)
        || !(50.0..=90.0).contains(&h0)
        || !bounce_covers(z_max, omega_m, q_corr)
    {
        return 1e10;
    }
    chi2_distance_modulus(&sn.z, &sn.mu_obs, &sn.mu_err, omega_m, h0, q_corr)
}

/// Chi-square for BAO distance ratio data.
pub fn chi2_bao(omega_m: f64, h0: f64, q_corr: f64, bao: &SyntheticBaoData) -> f64 {
    let z_max = bao.z_eff.iter().copied().fold(0.0, f64::max);
    if !(0.01..=0.99).contains(&omega_m)
        || !(50.0..=90.0).contains(&h0)
        || !bounce_covers(z_max, omega_m, q_corr)
    {
        return 1e10;
    }

    let r_d = bao_sound_horizon(omega_m, h0);

    bao.z_eff
        .iter()
        .zip(bao.dv_rd_obs.iter())
        .zip(bao.dv_rd_err.iter())
        .map(|((&zi, &obs), &err)| {
            let d_l = luminosity_distance(zi, omega_m, h0, q_corr);
            let d_c = d_l / (1.0 + zi);
            let e_val = if q_corr == 0.0 {
                hubble_e_lcdm(zi, omega_m)
            } else {
                hubble_e_bounce(zi, omega_m, q_corr)
            };
            let d_h = C_KM_S / (h0 * e_val);
            let d_v = (zi * d_c * d_c * d_h).powf(1.0 / 3.0);
            let model = d_v / r_d;
            let residual = (obs - model) / err;
            residual * residual
        })
        .sum()
}

// ---------------------------------------------------------------------------
// Model Fitting Pipeline
// ---------------------------------------------------------------------------

/// Starting points [omega_m, h0, q fraction] of the bounce fits: the
/// Lambda-CDM edge, and two points inside the allowed range of q_corr.
pub(crate) fn q_fraction_guesses() -> Vec<Vec<f64>> {
    [0.0, 0.3, 0.8]
        .iter()
        .map(|&f| vec![0.3, 70.0, f])
        .collect()
}

/// Joint fit of SN + BAO data for a given model.
///
/// For "lcdm": fits [omega_m, h0] (q_corr = 0).
/// For "bounce": fits [omega_m, h0, q_corr].
///
/// Returns a FitResult with best-fit parameters, chi2, AIC, and BIC.
///
/// # Panics
///
/// Panics for the bounce model when no datum has a positive redshift, since
/// q_corr then has no limit.
pub fn fit_model(sn: &SyntheticSnData, bao: &SyntheticBaoData, is_bounce: bool) -> FitResult {
    let n_data = sn.z.len() + bao.z_eff.len();

    if is_bounce {
        // The third parameter is q_corr over its limit at the largest data redshift.
        let z_max = sn.z.iter().chain(&bao.z_eff).copied().fold(0.0, f64::max);
        assert!(z_max > 0.0, "a bounce fit needs a positive redshift");
        let q_of = |p: &[f64]| p[2] * q_corr_limit(p[0], z_max);
        let objective =
            |p: &[f64]| chi2_sn(p[0], p[1], q_of(p), sn) + chi2_bao(p[0], p[1], q_of(p), bao);
        let config = NelderMeadConfig {
            bounds: vec![(0.1, 0.5), (60.0, 80.0), (0.0, MAX_Q_FRACTION)],
            max_iter: 2000,
            tol: 1e-8,
            ..Default::default()
        };
        let guesses = q_fraction_guesses();
        let (best, chi2_val) = bounded_nelder_mead(objective, &guesses, &config);
        let n_params = 3;
        let aic = chi2_val + 2.0 * n_params as f64;
        let bic = chi2_val + n_params as f64 * (n_data as f64).ln();
        FitResult {
            omega_m: best[0],
            h0: best[1],
            q_corr: q_of(&best),
            chi2: chi2_val,
            n_params,
            aic,
            bic,
        }
    } else {
        let objective = |p: &[f64]| chi2_sn(p[0], p[1], 0.0, sn) + chi2_bao(p[0], p[1], 0.0, bao);
        let config = NelderMeadConfig {
            bounds: vec![(0.1, 0.5), (60.0, 80.0)],
            max_iter: 2000,
            tol: 1e-8,
            ..Default::default()
        };
        let (best, chi2_val) = bounded_nelder_mead_single(&objective, &[0.3, 70.0], &config);
        let n_params = 2;
        let aic = chi2_val + 2.0 * n_params as f64;
        let bic = chi2_val + n_params as f64 * (n_data as f64).ln();
        FitResult {
            omega_m: best[0],
            h0: best[1],
            q_corr: 0.0,
            chi2: chi2_val,
            n_params,
            aic,
            bic,
        }
    }
}

/// Run the full observational fitting pipeline.
///
/// 1. Generate synthetic SN Ia and BAO data from Lambda-CDM truth.
/// 2. Fit Lambda-CDM model (2 params: Omega_m, H_0).
/// 3. Fit bounce model (3 params: Omega_m, H_0, q_corr).
/// 4. Compare AIC/BIC.
///
/// Returns (lcdm_result, bounce_result, delta_bic).
pub fn run_observational_fit(seed: u64) -> (FitResult, FitResult, f64) {
    let sn = generate_synthetic_sn_data(200, 0.315, 67.4, seed);
    let bao = generate_synthetic_bao_data(0.315, 67.4, seed + 100);

    let lcdm = fit_model(&sn, &bao, false);
    let bounce = fit_model(&sn, &bao, true);

    let delta_bic = bounce.bic - lcdm.bic;

    (lcdm, bounce, delta_bic)
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_hubble_e_lcdm_at_z0() {
        // At z=0, E(0) = sqrt(Omega_m + (1 - Omega_m)) = 1
        let e = hubble_e_lcdm(0.0, 0.3);
        assert_relative_eq!(e, 1.0, epsilon = 1e-12);
    }

    #[test]
    fn test_hubble_e_bounce_reduces_to_lcdm() {
        // With q_corr=0, bounce model equals LCDM
        for &z in &[0.0, 0.5, 1.0, 2.0] {
            let e_lcdm = hubble_e_lcdm(z, 0.3);
            let e_bounce = hubble_e_bounce(z, 0.3, 0.0);
            assert_relative_eq!(e_lcdm, e_bounce, epsilon = 1e-12);
        }
    }

    #[test]
    fn test_luminosity_distance_increases_with_z() {
        let d1 = luminosity_distance(0.5, 0.3, 70.0, 0.0);
        let d2 = luminosity_distance(1.0, 0.3, 70.0, 0.0);
        let d3 = luminosity_distance(2.0, 0.3, 70.0, 0.0);

        assert!(d1 > 0.0);
        assert!(d2 > d1);
        assert!(d3 > d2);
    }

    #[test]
    fn test_luminosity_distance_typical_values() {
        // At z=1, d_L ~ 6800 Mpc for standard cosmology
        let d_l = luminosity_distance(1.0, 0.3, 70.0, 0.0);
        assert!(d_l > 5000.0 && d_l < 8000.0, "d_L = {} Mpc", d_l);
    }

    #[test]
    fn test_distance_modulus_positive() {
        let mu = distance_modulus(0.1, 0.3, 70.0, 0.0);
        assert!(mu > 30.0, "mu = {}", mu);
    }

    #[test]
    fn test_cmb_shift_parameter_is_converged() {
        for omega_m in [0.1, 0.3, 0.5] {
            for fraction in [0.0, 0.5, MAX_Q_FRACTION] {
                let q_corr = fraction * q_corr_limit(omega_m, 1089.0);
                // 400 panels of 8 nodes in ln(1+z), against one rule of 80 nodes.
                let width = 1090.0_f64.ln() / 400.0;
                let panels: f64 = (0..400)
                    .map(|i| {
                        crate::gl_integrate(
                            |u| u.exp() / hubble_e_bounce(u.exp_m1(), omega_m, q_corr),
                            f64::from(i) * width,
                            f64::from(i + 1) * width,
                            8,
                        )
                    })
                    .sum();
                let r = cmb_shift_parameter(omega_m, q_corr, 1089.0);
                assert_relative_eq!(r, omega_m.sqrt() * panels, max_relative = 2e-6);
            }
        }
    }

    #[test]
    fn test_bao_sound_horizon() {
        let r_d = bao_sound_horizon(0.315, 67.4);
        // Should be around 147 Mpc for Planck 2018 parameters
        assert!(r_d > 140.0 && r_d < 155.0, "r_d = {} Mpc", r_d);
    }

    #[test]
    fn test_hubble_today_is_one_for_every_q_corr() {
        for &q in &[0.0, 1e-10, 1e-3, 0.05] {
            assert_relative_eq!(hubble_e_bounce(0.0, 0.3, q), 1.0, epsilon = 1e-14);
        }
    }

    #[test]
    fn test_no_epoch_before_the_bounce() {
        let params = BounceParams::default();
        let z_b = 1.0 / params.bounce_scale_factor() - 1.0;
        assert_relative_eq!(
            q_corr_limit(params.omega_m, z_b),
            params.q_corr,
            max_relative = 1e-10
        );
        assert!(hubble_e_bounce(0.99 * z_b, 0.3, params.q_corr) > 0.0);
        assert!(hubble_e_bounce(1.01 * z_b, 0.3, params.q_corr).is_nan());
        assert!(distance_modulus(1.01 * z_b, 0.3, 70.0, params.q_corr).is_nan());
        let sn = SyntheticSnData {
            z: vec![1.01 * z_b],
            mu_obs: vec![40.0],
            mu_err: vec![0.1],
        };
        assert_relative_eq!(chi2_sn(0.3, 70.0, params.q_corr, &sn), 1e10);
    }

    #[test]
    fn test_distances_stop_at_the_bounce() {
        let params = BounceParams::default();
        let z_b = 1.0 / params.bounce_scale_factor() - 1.0;
        // The quadrature nodes stay below the bounce at both relative distances.
        for excess in [1e-8, 1e-4] {
            let z = z_b * (1.0 + excess);
            assert!(luminosity_distance(z, 0.3, 70.0, params.q_corr).is_nan());
            assert!(distance_modulus(z, 0.3, 70.0, params.q_corr).is_nan());
            assert!(cmb_shift_parameter(0.3, params.q_corr, z).is_nan());
        }
        let z = z_b * (1.0 - 1e-4);
        assert!(luminosity_distance(z, 0.3, 70.0, params.q_corr) > 0.0);
        assert!(cmb_shift_parameter(0.3, params.q_corr, z) > 0.0);
    }

    #[test]
    fn test_coarse_output_steps_resolve_a_small_bounce() {
        for q_corr in [1e-14, 1e-10, 1e-6, 1e-3] {
            let params = BounceParams {
                omega_m: 0.3,
                q_corr,
            };
            let omega_l = params.omega_lambda();
            let y_b = params.bounce_scale_factor().powi(3);
            // 1000 steps to tau = 10, the default of bounce-cosmology simulate.
            let run = simulate_bounce(&params, 10.0, 1000);
            for i in 1..run.a.len() {
                let s = (1.5 * omega_l.sqrt() * run.time[i]).sinh();
                let exact = (y_b + (2.0 * y_b + params.omega_m / omega_l) * s * s).cbrt();
                assert_relative_eq!(run.a[i], exact, max_relative = 1e-6);
                let y = exact.powi(3);
                let e_sq = params.omega_m / y + omega_l - q_corr / (y * y);
                let q_exact =
                    0.5 * (params.omega_m / y - 2.0 * omega_l - 4.0 * q_corr / (y * y)) / e_sq;
                assert_relative_eq!(run.q[i], q_exact, epsilon = 1e-5, max_relative = 1e-5);
            }
        }
    }

    /// Largest relative distance between H of the integrated evolution
    /// equation and E(z) at the same scale factor.
    fn constraint_drift(params: &BounceParams, start: BounceState) -> f64 {
        let run = integrate(params, start, 1.5, 30_000);
        assert!(*run.a.last().unwrap() > 1.0, "the run must pass a = 1");
        run.a
            .iter()
            .zip(&run.h)
            .skip(1)
            .map(|(&a, &h)| {
                let e = hubble_e_bounce(1.0 / a - 1.0, params.omega_m, params.q_corr);
                (h / e - 1.0).abs()
            })
            .fold(0.0, f64::max)
    }

    #[test]
    fn test_evolution_equation_keeps_the_friedmann_constraint() {
        for &q_corr in &[1e-3, 1e-2] {
            let params = BounceParams {
                omega_m: 0.3,
                q_corr,
            };
            let run = simulate_bounce(&params, 1.5, 30_000);
            // Beside the bounce H and E both vanish, so the comparison starts at a = 1.01 a_b.
            let past = run
                .a
                .iter()
                .position(|&a| a > 1.01 * run.a[0])
                .expect("the run leaves the bounce");
            let start = BounceState {
                a: run.a[past],
                h: run.h[past],
            };
            assert!(constraint_drift(&params, start) < 1e-6);
        }

        let lcdm = BounceParams {
            omega_m: 0.3,
            q_corr: 0.0,
        };
        let start = BounceState {
            a: 0.2,
            h: hubble_e_lcdm(4.0, 0.3),
        };
        assert!(constraint_drift(&lcdm, start) < 1e-6);
    }

    #[test]
    fn test_bounce_simulation_matches_the_exact_solution() {
        // y = a^3 obeys (dy/dtau)^2 = 9 (Omega_Lambda y^2 + Omega_m y - q_corr), so
        // y = [sqrt(D) cosh(3 sqrt(Omega_Lambda) tau) - Omega_m] / (2 Omega_Lambda).
        let params = BounceParams::default();
        let (om, ol) = (params.omega_m, params.omega_lambda());
        let root = (om * om + 4.0 * ol * params.q_corr).sqrt();
        let run = simulate_bounce(&params, 1.5, 30_000);
        assert_eq!(run.h[0], 0.0);
        for i in (0..run.time.len()).step_by(3_000) {
            let y = (root * (3.0 * ol.sqrt() * run.time[i]).cosh() - om) / (2.0 * ol);
            assert_relative_eq!(run.a[i], y.cbrt(), max_relative = 1e-8);
        }
    }

    #[test]
    #[should_panic(expected = "a bounce needs q_corr > 0")]
    fn test_no_bounce_without_the_quantum_term() {
        let params = BounceParams {
            omega_m: 0.3,
            q_corr: 0.0,
        };
        simulate_bounce(&params, 1.0, 10);
    }

    #[test]
    fn test_cmb_shift_parameter() {
        let r = cmb_shift_parameter(0.315, 0.0, Z_STAR);
        // Planck 2018: R ~ 1.75
        assert!(r > 1.5 && r < 2.0, "R = {}", r);
    }

    #[test]
    fn test_chi2_calculation() {
        let z = vec![0.1, 0.5, 1.0];
        let mu_true: Vec<f64> = z
            .iter()
            .map(|&zi| distance_modulus(zi, 0.3, 70.0, 0.0))
            .collect();
        let mu_err = vec![0.1, 0.1, 0.1];

        // With true parameters, chi2 should be 0
        let chi2 = chi2_distance_modulus(&z, &mu_true, &mu_err, 0.3, 70.0, 0.0);
        assert_relative_eq!(chi2, 0.0, epsilon = 1e-8);
    }

    #[test]
    fn test_synthetic_sn_data_generation() {
        let sn = generate_synthetic_sn_data(50, 0.315, 67.4, 42);
        assert_eq!(sn.z.len(), 50);
        assert_eq!(sn.mu_obs.len(), 50);
        assert_eq!(sn.mu_err.len(), 50);

        // Redshifts should be sorted and in range
        assert!(sn.z[0] >= 0.01);
        assert!(sn.z[49] <= 2.30);
        for w in sn.z.windows(2) {
            assert!(w[1] >= w[0], "Redshifts not sorted");
        }

        // Errors should be in [0.10, 0.15]
        for &e in &sn.mu_err {
            assert!((0.10..=0.15).contains(&e), "mu_err={e} out of range");
        }
    }

    #[test]
    fn test_synthetic_bao_data_generation() {
        let bao = generate_synthetic_bao_data(0.315, 67.4, 142);
        assert_eq!(bao.z_eff.len(), 7);
        assert_eq!(bao.dv_rd_obs.len(), 7);
        assert_eq!(bao.dv_rd_err.len(), 7);

        // D_V/r_d should be positive
        for &v in &bao.dv_rd_obs {
            assert!(v > 0.0, "D_V/r_d should be positive, got {v}");
        }
    }

    #[test]
    fn test_lcdm_chi2_per_dof_reasonable() {
        let sn = generate_synthetic_sn_data(50, 0.315, 67.4, 42);
        let bao = generate_synthetic_bao_data(0.315, 67.4, 142);
        let result = fit_model(&sn, &bao, false);

        let n_data = sn.z.len() + bao.z_eff.len();
        let dof = n_data - result.n_params;
        let chi2_per_dof = result.chi2 / dof as f64;

        assert!(
            chi2_per_dof > 0.3 && chi2_per_dof < 3.0,
            "chi2/dof = {chi2_per_dof:.2}, expected in [0.3, 3.0]"
        );
    }

    #[test]
    fn test_bounce_delta_bic_threshold() {
        let sn = generate_synthetic_sn_data(50, 0.315, 67.4, 42);
        let bao = generate_synthetic_bao_data(0.315, 67.4, 142);

        let lcdm = fit_model(&sn, &bao, false);
        let bounce = fit_model(&sn, &bao, true);

        let delta_bic = bounce.bic - lcdm.bic;
        // Bounce should NOT be strongly preferred over LCDM for LCDM-generated data
        assert!(
            delta_bic > -10.0,
            "delta_BIC = {delta_bic:.2}, bounce too strongly preferred"
        );
    }
}
