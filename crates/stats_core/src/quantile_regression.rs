//! Quantile Regression using Linear Programming.
//!
//! Provides:
//! - Quantile regression solver via Clarabel (Interior Point Method)
//! - Quantile periodogram computation

use clarabel::{algebra::CscMatrix, solver::*};
use std::f64::consts::PI;

/// Quantile regression result.
pub struct QuantileRegressionResult {
    pub beta: Vec<f64>,
}

/// Solve quantile regression: min sum rho_tau(y - X*beta)
///
/// Formulation as LP:
///   min tau * sum(u) + (1-tau) * sum(v)
///   s.t. X*beta + u - v = y
///        u, v >= 0
///
/// Decision variables z = [beta, u, v]  (p + n + n)
pub fn solve_quantile_regression(
    x: &[Vec<f64>], // [n][p]
    y: &[f64],      // [n]
    tau: f64,
) -> QuantileRegressionResult {
    solve_lp(x, y, None, tau).expect("invalid quantile linear program")
}

/// Minimize weighted check loss with one strictly positive finite weight per row.
/// An exact half tie can return any minimizer in the median interval.
pub fn solve_weighted_quantile_regression(
    x: &[Vec<f64>],
    y: &[f64],
    weights: &[f64],
    tau: f64,
) -> Result<QuantileRegressionResult, &'static str> {
    let n = y.len();
    if n == 0
        || x.len() != n
        || weights.len() != n
        || x[0].is_empty()
        || !(tau > 0.0 && tau < 1.0)
        || x.iter()
            .any(|row| row.len() != x[0].len() || row.iter().any(|v| !v.is_finite()))
        || y.iter().any(|v| !v.is_finite())
        || weights.iter().any(|w| !w.is_finite() || *w <= 0.0)
    {
        return Err("invalid weighted quantile design");
    }
    let max = weights.iter().copied().fold(0.0, f64::max);
    let normalized = weights.iter().map(|w| w / max).collect::<Vec<_>>();
    if normalized.iter().any(|w| *w <= f64::EPSILON) {
        return Err("weight range exceeds floating-point resolution");
    }
    solve_lp(x, y, Some(&normalized), tau)
}

fn solve_lp(
    x: &[Vec<f64>],
    y: &[f64],
    weights: Option<&[f64]>,
    tau: f64,
) -> Result<QuantileRegressionResult, &'static str> {
    let n = y.len();
    let p = x[0].len();

    // Objective: c'z
    // Both signs of a residual carry the same observation weight.
    let mut c = vec![0.0; p + 2 * n];
    for i in 0..n {
        c[p + i] = tau * weights.map_or(1., |w| w[i]);
        c[p + n + i] = (1.0 - tau) * weights.map_or(1., |w| w[i]);
        if weights.is_some() && (c[p + i] == 0.0 || c[p + n + i] == 0.0) {
            return Err("weighted objective underflow");
        }
    }

    // Matrix A in CSC format
    // A_eq = [X I -I] (n rows)
    // A_ineq = [0 -I_{2n}] (2n rows) to enforce u, v >= 0 via NonnegativeCone

    let mut a_total_data = Vec::new();
    let mut a_total_indices = Vec::new();
    let mut a_total_indptr = vec![0];

    // beta columns
    for j in 0..p {
        for (i, row) in x.iter().enumerate().take(n) {
            a_total_data.push(row[j]);
            a_total_indices.push(i);
        }
        // no entries in A_ineq for beta
        a_total_indptr.push(a_total_data.len());
    }

    // u columns
    for j in 0..n {
        // A_eq part: X*beta + 1*u ... = y
        a_total_data.push(1.0);
        a_total_indices.push(j);

        // A_ineq part: -1*u <= 0
        a_total_data.push(-1.0);
        a_total_indices.push(n + j);

        a_total_indptr.push(a_total_data.len());
    }

    // v columns
    for j in 0..n {
        // A_eq part: X*beta - 1*v = y
        a_total_data.push(-1.0);
        a_total_indices.push(j);

        // A_ineq part: -1*v <= 0
        a_total_data.push(-1.0);
        a_total_indices.push(n + n + j);

        a_total_indptr.push(a_total_data.len());
    }

    let a_total_csc = CscMatrix::new(
        3 * n,
        p + 2 * n,
        a_total_indptr,
        a_total_indices,
        a_total_data,
    );

    let mut b_total = y.to_vec();
    b_total.extend(vec![0.0; 2 * n]);

    // Cones must specify f64 explicitly
    let total_cones = [ZeroConeT::<f64>(n), NonnegativeConeT::<f64>(2 * n)];

    let p_mat = CscMatrix::new(
        p + 2 * n,
        p + 2 * n,
        vec![0; p + 2 * n + 1], // all zeros for LP
        vec![],
        vec![],
    );

    let settings = DefaultSettings {
        verbose: weights.is_none(),
        ..DefaultSettings::default()
    };
    let mut solver = DefaultSolver::new(&p_mat, &c, &a_total_csc, &b_total, &total_cones, settings)
        .map_err(|_| "invalid linear program")?;

    solver.solve();

    if weights.is_none() {
        return Ok(QuantileRegressionResult {
            beta: solver.variables.x[..p].to_vec(),
        });
    }
    if solver.solution.status != SolverStatus::Solved
        || !solver.solution.obj_val.is_finite()
        || solver.solution.x.iter().any(|v| !v.is_finite())
    {
        return Err("quantile solver did not converge");
    }
    let beta = solver.solution.x[0..p].to_vec();

    Ok(QuantileRegressionResult { beta })
}

/// Compute quantile periodogram at a single frequency.
pub fn quantile_periodogram_at_freq(signal: &[f64], freq: f64, tau: f64) -> f64 {
    let n = signal.len();
    let mut x = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f64;
        x.push(vec![
            1.0,
            (2.0 * PI * freq * t).cos(),
            (2.0 * PI * freq * t).sin(),
        ]);
    }

    let res = solve_quantile_regression(&x, signal, tau);
    // Q(f, tau) = beta_c^2 + beta_s^2
    res.beta[1] * res.beta[1] + res.beta[2] * res.beta[2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weighted_location_and_rejections() {
        let x = vec![vec![1.0]; 3];
        let y = [4., 2., 3.];
        let fit = |w: &[f64], t| solve_weighted_quantile_regression(&x, &y, w, t);
        assert!(fit(&[1., 1e300, 1.], 0.5).is_err());
        assert!((fit(&[1., 5., 2.], 0.5).unwrap().beta[0] - 2.).abs() < 1e-6);
        assert!((fit(&[1., 1., 1.], 0.8).unwrap().beta[0] - 4.).abs() < 1e-6);
        for bad in [0., -1., f64::NAN, f64::INFINITY, f64::from_bits(1)] {
            assert!(fit(&[1., bad, 1.], 0.5).is_err());
        }
        assert!(fit(&[1.], 0.5).is_err());
        assert!(fit(&[1.; 3], 1.).is_err());
        assert!(solve_weighted_quantile_regression(&[], &[], &[], 0.5).is_err());
    }

    #[test]
    fn test_quantile_regression_simple() {
        // y = 2 + 0.5*x
        let x = vec![
            vec![1.0, 1.0],
            vec![1.0, 2.0],
            vec![1.0, 3.0],
            vec![1.0, 4.0],
            vec![1.0, 5.0],
        ];
        let y = vec![2.5, 3.0, 3.5, 4.0, 4.5];

        let res = solve_quantile_regression(&x, &y, 0.5);
        assert!((res.beta[0] - 2.0).abs() < 1e-5);
        assert!((res.beta[1] - 0.5).abs() < 1e-5);
    }
}
