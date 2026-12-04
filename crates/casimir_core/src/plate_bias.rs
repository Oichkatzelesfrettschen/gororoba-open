// SPDX-License-Identifier: GPL-2.0-or-later
//! Paired-subsampling record of the scalar plate estimator's polygon bias.
//!
//! The estimator of [crate::energy::scalar_parallel_plates_worldline] averages
//! R^4, where R is the z extent of a Brownian polygon, and the continuum value
//! is E[R^4] = 2 pi^4 / 15. The relative bias of an n-vertex polygon is
//! b_n = 1 - E[R_n^4] / (2 pi^4 / 15). One fine bridge of N vertices, read at
//! every k-th vertex (k = N / n), gives R_n for every level n from the same
//! loop: the vertex sets nest, so R_n <= R_2n holds loop by loop and the level
//! means share their sampling noise. The covariance of the level means carries
//! that pairing, and a generalized least-squares fit of
//! b_n = c1 n^-1/2 + c2 n^-1 + c3 n^-3/2 uses it.
//!
//! The fit works in difference coordinates: row 0 is level 0 and row i is level
//! i minus level i-1. Rows are scaled by the standard deviation of the
//! transformed covariance, which puts the system in correlation units. The
//! difference map is invertible, so the generalized least-squares solution
//! equals the fit in level coordinates; the scaling conditions the arithmetic.

use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use rand_distr::StandardNormal;
use rayon::prelude::*;
use std::f64::consts::PI;
use std::fmt::Write as _;

/// Continuum value of E[R^4] for the unit Brownian bridge range: 2 pi^4 / 15.
pub const CONTINUUM_RANGE_FOURTH_MOMENT: f64 = 2.0 * PI * PI * PI * PI / 15.0;

/// Errors of the bias fit, the paired sampler and the record reader.
#[derive(Debug, Clone, PartialEq)]
pub enum PlateBiasError {
    /// Sizes, counts, levels or the term count are invalid.
    InvalidConfiguration,
    /// A matrix is not positive definite within floating-point resolution.
    NotPositiveDefinite,
    /// A loop has R_n > R_2n at the given coarse level index.
    NestingViolated {
        /// Index of the coarser level of the violated pair.
        level_index: usize,
    },
    /// A value is not finite.
    NumericalRange,
    /// The record text is malformed.
    Malformed(String),
}

impl std::fmt::Display for PlateBiasError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfiguration => formatter.write_str("invalid plate bias configuration"),
            Self::NotPositiveDefinite => formatter.write_str("matrix is not positive definite"),
            Self::NestingViolated { level_index } => {
                write!(
                    formatter,
                    "range nesting violated at level index {level_index}"
                )
            }
            Self::NumericalRange => formatter.write_str("non-finite plate bias value"),
            Self::Malformed(reason) => write!(formatter, "malformed record: {reason}"),
        }
    }
}
impl std::error::Error for PlateBiasError {}

/// Result of a generalized least-squares fit of the bias series.
#[derive(Debug, Clone, PartialEq)]
pub struct BiasFit {
    /// Coefficients of n^-1/2, n^-1, n^-3/2 (as many as terms requested).
    pub coefficients: Vec<f64>,
    /// Standard errors of the coefficients.
    pub standard_errors: Vec<f64>,
    /// Chi-squared of the whitened residual.
    pub chi2: f64,
    /// Degrees of freedom: levels minus terms.
    pub dof: usize,
}

/// Cholesky factor (lower, row-major) of a symmetric positive-definite matrix.
fn cholesky(matrix: &[f64], size: usize) -> Result<Vec<f64>, PlateBiasError> {
    let mut lower = vec![0.0; size * size];
    for row in 0..size {
        for column in 0..=row {
            let mut sum = matrix[row * size + column];
            for k in 0..column {
                sum -= lower[row * size + k] * lower[column * size + k];
            }
            if row == column {
                if !(sum.is_finite() && sum > 0.0) {
                    return Err(PlateBiasError::NotPositiveDefinite);
                }
                lower[row * size + row] = sum.sqrt();
            } else {
                lower[row * size + column] = sum / lower[column * size + column];
            }
        }
    }
    Ok(lower)
}

/// Solve L x = rhs in place by forward substitution.
fn forward_substitute(lower: &[f64], size: usize, rhs: &mut [f64]) {
    for row in 0..size {
        let mut sum = rhs[row];
        for k in 0..row {
            sum -= lower[row * size + k] * rhs[k];
        }
        rhs[row] = sum / lower[row * size + row];
    }
}

/// Solve L^T x = rhs in place by back substitution.
fn back_substitute(lower: &[f64], size: usize, rhs: &mut [f64]) {
    for row in (0..size).rev() {
        let mut sum = rhs[row];
        for k in row + 1..size {
            sum -= lower[k * size + row] * rhs[k];
        }
        rhs[row] = sum / lower[row * size + row];
    }
}

/// Fit b_n = sum_j c_j n^{-(j+1)/2}, j < n_terms, by generalized least squares.
///
/// `mean` holds b_n per level and `covariance` the row-major covariance of
/// that mean vector. The result is the solution of the difference-coordinate,
/// correlation-scaled system described in the module header.
pub fn fit_bias_series(
    levels: &[usize],
    mean: &[f64],
    covariance: &[f64],
    n_terms: usize,
) -> Result<BiasFit, PlateBiasError> {
    let size = levels.len();
    if n_terms == 0
        || size <= n_terms
        || mean.len() != size
        || covariance.len() != size * size
        || levels.contains(&0)
        || mean
            .iter()
            .chain(covariance)
            .any(|value| !value.is_finite())
    {
        return Err(PlateBiasError::InvalidConfiguration);
    }
    let asymmetric = (0..size).any(|row| {
        (0..row).any(|column| {
            let (upper, lower) = (
                covariance[column * size + row],
                covariance[row * size + column],
            );
            (upper - lower).abs() > 1e-12 * upper.abs().max(lower.abs())
        })
    });
    if asymmetric {
        return Err(PlateBiasError::InvalidConfiguration);
    }
    // Difference map A: row 0 keeps level 0, row i is level i minus level i-1.
    let difference = |vector: &dyn Fn(usize) -> f64| -> Vec<f64> {
        (0..size)
            .map(|row| {
                if row == 0 {
                    vector(0)
                } else {
                    vector(row) - vector(row - 1)
                }
            })
            .collect()
    };
    let mut transformed = vec![0.0; size * size];
    for column in 0..size {
        let transformed_column = difference(&|row| covariance[row * size + column]);
        for (row, value) in transformed_column.into_iter().enumerate() {
            transformed[row * size + column] = value;
        }
    }
    let mut scaled_covariance = vec![0.0; size * size];
    for row in 0..size {
        let row_vector = difference(&|column| transformed[row * size + column]);
        for (column, value) in row_vector.into_iter().enumerate() {
            scaled_covariance[row * size + column] = value;
        }
    }
    let scale: Vec<f64> = (0..size)
        .map(|row| scaled_covariance[row * size + row].sqrt())
        .collect();
    if scale
        .iter()
        .any(|value| !(value.is_finite() && *value > 0.0))
    {
        return Err(PlateBiasError::NotPositiveDefinite);
    }
    for row in 0..size {
        for column in 0..size {
            scaled_covariance[row * size + column] /= scale[row] * scale[column];
        }
    }
    let lower = cholesky(&scaled_covariance, size)?;
    let mut response = difference(&|row| mean[row]);
    for (value, row_scale) in response.iter_mut().zip(&scale) {
        *value /= row_scale;
    }
    forward_substitute(&lower, size, &mut response);
    let mut design: Vec<Vec<f64>> = (0..n_terms)
        .map(|term| {
            let exponent = -(term as f64 + 1.0) / 2.0;
            let mut column = difference(&|row| (levels[row] as f64).powf(exponent));
            for (value, row_scale) in column.iter_mut().zip(&scale) {
                *value /= row_scale;
            }
            forward_substitute(&lower, size, &mut column);
            column
        })
        .collect();
    let column_norm: Vec<f64> = design
        .iter()
        .map(|column| column.iter().map(|value| value * value).sum::<f64>().sqrt())
        .collect();
    for (column, norm) in design.iter_mut().zip(&column_norm) {
        for value in column.iter_mut() {
            *value /= norm;
        }
    }
    let mut normal = vec![0.0; n_terms * n_terms];
    for i in 0..n_terms {
        for j in 0..n_terms {
            normal[i * n_terms + j] = design[i].iter().zip(&design[j]).map(|(a, b)| a * b).sum();
        }
    }
    let normal_lower = cholesky(&normal, n_terms)?;
    let mut projected: Vec<f64> = design
        .iter()
        .map(|column| column.iter().zip(&response).map(|(a, b)| a * b).sum())
        .collect();
    forward_substitute(&normal_lower, n_terms, &mut projected);
    back_substitute(&normal_lower, n_terms, &mut projected);
    let coefficients: Vec<f64> = projected
        .iter()
        .zip(&column_norm)
        .map(|(value, norm)| value / norm)
        .collect();
    let mut standard_errors = Vec::with_capacity(n_terms);
    for term in 0..n_terms {
        let mut unit = vec![0.0; n_terms];
        unit[term] = 1.0;
        forward_substitute(&normal_lower, n_terms, &mut unit);
        back_substitute(&normal_lower, n_terms, &mut unit);
        standard_errors.push(unit[term].sqrt() / column_norm[term]);
    }
    let chi2: f64 = (0..size)
        .map(|row| {
            let fitted: f64 = (0..n_terms)
                .map(|term| design[term][row] * projected[term])
                .sum();
            (response[row] - fitted).powi(2)
        })
        .sum();
    if !chi2.is_finite()
        || coefficients
            .iter()
            .chain(&standard_errors)
            .any(|v| !v.is_finite())
    {
        return Err(PlateBiasError::NumericalRange);
    }
    Ok(BiasFit {
        coefficients,
        standard_errors,
        chi2,
        dof: size - n_terms,
    })
}

/// Sampling plan of the paired-subsampling estimator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PairedSamplingPlan {
    /// Vertices of the fine bridge; a power of two.
    pub fine_points: usize,
    /// Smallest subsampled level; a power of two of at least 3 dividing the fine count.
    pub coarse_points: usize,
    /// Number of batches.
    pub n_batches: usize,
    /// Loops averaged in each batch.
    pub loops_per_batch: usize,
    /// ChaCha seed; loop k of the run draws stream k.
    pub seed: u64,
}

/// Per-batch means of R_n^4 at every level.
#[derive(Debug, Clone, PartialEq)]
pub struct BatchMeans {
    /// Level vertex counts, ascending, each twice the previous.
    pub levels: Vec<usize>,
    /// Loops averaged in each batch.
    pub loops_per_batch: usize,
    /// Batch-major means: entry batch * levels.len() + level.
    pub means: Vec<f64>,
}

impl PairedSamplingPlan {
    fn levels(&self) -> Result<Vec<usize>, PlateBiasError> {
        let valid = self.fine_points.is_power_of_two()
            && self.coarse_points.is_power_of_two()
            && self.coarse_points >= 4
            && self.coarse_points < self.fine_points
            && self.n_batches >= 2
            && self.loops_per_batch >= 1;
        if !valid {
            return Err(PlateBiasError::InvalidConfiguration);
        }
        let mut levels = Vec::new();
        let mut level = self.coarse_points;
        while level <= self.fine_points {
            levels.push(level);
            level *= 2;
        }
        Ok(levels)
    }
}

/// Fourth powers of the z extent at every level for one fine z-bridge.
///
/// The bridge follows the z coordinate of [crate::vloop::generate_unit_loop]:
/// Gaussian increments of variance 2/N with their sample mean removed, summed
/// from zero. Vertex i of level n is fine vertex i * N / n; the extent is
/// invariant under the recentering the full loop generator applies.
fn level_range_fourth_powers<R: RngExt>(
    fine_points: usize,
    levels: &[usize],
    rng: &mut R,
    positions: &mut Vec<f64>,
    out: &mut [f64],
) -> Result<(), PlateBiasError> {
    let scale = (2.0 / fine_points as f64).sqrt();
    let increments = &mut *positions;
    increments.clear();
    let mut total = 0.0;
    for _ in 0..fine_points {
        let value = rng.sample::<f64, _>(StandardNormal) * scale;
        total += value;
        increments.push(value);
    }
    let mean = total / fine_points as f64;
    let mut position = 0.0;
    for value in increments.iter_mut() {
        let vertex = position;
        position += *value - mean;
        *value = vertex;
    }
    let mut previous = f64::INFINITY;
    for (index, (&level, slot)) in levels.iter().zip(out.iter_mut()).enumerate().rev() {
        let stride = fine_points / level;
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for vertex in positions.iter().step_by(stride) {
            low = low.min(*vertex);
            high = high.max(*vertex);
        }
        let range = high - low;
        if range > previous {
            return Err(PlateBiasError::NestingViolated { level_index: index });
        }
        previous = range;
        *slot = range.powi(4);
    }
    Ok(())
}

/// Draw the paired batch means of R_n^4 for every level of the plan.
///
/// Each loop draws one fine bridge and reads all levels from it, so the level
/// means of a batch share their loops. Batches run through Rayon; loop k draws
/// ChaCha8 stream k of the seed, so the result does not depend on the worker
/// schedule.
pub fn sample_paired_batch_means(plan: &PairedSamplingPlan) -> Result<BatchMeans, PlateBiasError> {
    let levels = plan.levels()?;
    let width = levels.len();
    let batches: Vec<Result<Vec<f64>, PlateBiasError>> = (0..plan.n_batches)
        .into_par_iter()
        .map(|batch| {
            let mut positions = Vec::with_capacity(plan.fine_points);
            let mut sums = vec![0.0; width];
            let mut fourth = vec![0.0; width];
            for within in 0..plan.loops_per_batch {
                let mut rng = ChaCha8Rng::seed_from_u64(plan.seed);
                rng.set_stream((batch * plan.loops_per_batch + within) as u64);
                level_range_fourth_powers(
                    plan.fine_points,
                    &levels,
                    &mut rng,
                    &mut positions,
                    &mut fourth,
                )?;
                for (sum, value) in sums.iter_mut().zip(&fourth) {
                    *sum += value;
                }
            }
            for sum in &mut sums {
                *sum /= plan.loops_per_batch as f64;
            }
            Ok(sums)
        })
        .collect();
    let mut means = Vec::with_capacity(plan.n_batches * width);
    for batch in batches {
        means.extend(batch?);
    }
    Ok(BatchMeans {
        levels,
        loops_per_batch: plan.loops_per_batch,
        means,
    })
}

/// Level means b_n and the covariance of those means, from batch means.
///
/// The covariance of the mean is the sample covariance of the batch means
/// divided by the batch count, rescaled by (2 pi^4 / 15)^-2. Returns the mean
/// vector and the row-major covariance.
pub fn bias_mean_and_covariance(
    batch_means: &BatchMeans,
) -> Result<(Vec<f64>, Vec<f64>), PlateBiasError> {
    let width = batch_means.levels.len();
    if width == 0 || batch_means.means.is_empty() || !batch_means.means.len().is_multiple_of(width)
    {
        return Err(PlateBiasError::InvalidConfiguration);
    }
    let n_batches = batch_means.means.len() / width;
    if n_batches < 2 {
        return Err(PlateBiasError::InvalidConfiguration);
    }
    let batch = |index: usize| &batch_means.means[index * width..(index + 1) * width];
    let mut average = vec![0.0; width];
    for index in 0..n_batches {
        for (sum, value) in average.iter_mut().zip(batch(index)) {
            *sum += value / n_batches as f64;
        }
    }
    let mut covariance = vec![0.0; width * width];
    for index in 0..n_batches {
        for row in 0..width {
            let dr = batch(index)[row] - average[row];
            for column in 0..width {
                covariance[row * width + column] += dr * (batch(index)[column] - average[column]);
            }
        }
    }
    let norm = CONTINUUM_RANGE_FOURTH_MOMENT.powi(2) * (n_batches - 1) as f64 * n_batches as f64;
    for value in &mut covariance {
        *value /= norm;
    }
    let mean: Vec<f64> = average
        .iter()
        .map(|value| 1.0 - value / CONTINUUM_RANGE_FOURTH_MOMENT)
        .collect();
    if mean
        .iter()
        .chain(&covariance)
        .any(|value| !value.is_finite())
    {
        return Err(PlateBiasError::NumericalRange);
    }
    Ok((mean, covariance))
}

/// A retained bias record: levels, mean vector and covariance of the mean.
#[derive(Debug, Clone, PartialEq)]
pub struct BiasRecord {
    /// Level vertex counts.
    pub levels: Vec<usize>,
    /// b_n per level.
    pub mean: Vec<f64>,
    /// Row-major covariance of the mean.
    pub covariance: Vec<f64>,
}

/// Parse the tab-separated record layout: `#` comment lines, a `levels` row,
/// a `b_mean` row and one `cov_<n>` row per level.
pub fn parse_bias_record(text: &str) -> Result<BiasRecord, PlateBiasError> {
    let malformed = |reason: &str| PlateBiasError::Malformed(reason.to_string());
    let rows: Vec<Vec<&str>> = text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| line.split('\t').collect())
        .collect();
    let width = rows.first().map_or(0, |row| row.len().saturating_sub(1));
    if width == 0 || rows.len() != width + 2 || rows.iter().any(|row| row.len() != width + 1) {
        return Err(malformed("row or column count"));
    }
    if rows[0][0] != "levels" || rows[1][0] != "b_mean" {
        return Err(malformed("row labels"));
    }
    let levels = rows[0][1..]
        .iter()
        .map(|cell| cell.parse::<usize>().map_err(|_| malformed("level")))
        .collect::<Result<Vec<_>, _>>()?;
    let number = |cell: &&str| cell.parse::<f64>().map_err(|_| malformed("number"));
    let mean = rows[1][1..]
        .iter()
        .map(number)
        .collect::<Result<Vec<_>, _>>()?;
    let mut covariance = Vec::with_capacity(width * width);
    for (index, row) in rows[2..].iter().enumerate() {
        if row[0] != format!("cov_{}", levels[index]) {
            return Err(malformed("covariance label"));
        }
        for cell in &row[1..] {
            covariance.push(number(cell)?);
        }
    }
    Ok(BiasRecord {
        levels,
        mean,
        covariance,
    })
}

/// Format a record in the layout `parse_bias_record` reads, after `comment` lines.
pub fn format_bias_record(record: &BiasRecord, comment_lines: &[String]) -> String {
    let width = record.levels.len();
    let mut text = String::new();
    for line in comment_lines {
        let _ = writeln!(text, "# {line}");
    }
    let join = |cells: Vec<String>| cells.join("\t");
    let _ = writeln!(
        text,
        "levels\t{}",
        join(record.levels.iter().map(ToString::to_string).collect())
    );
    let _ = writeln!(
        text,
        "b_mean\t{}",
        join(record.mean.iter().map(|v| format!("{v:e}")).collect())
    );
    for (row, level) in record.levels.iter().enumerate() {
        let cells = (0..width)
            .map(|column| format!("{:e}", record.covariance[row * width + column]))
            .collect();
        let _ = writeln!(text, "cov_{level}\t{}", join(cells));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const REFERENCE_TSV: &str = include_str!("../tests/data/paired_subsampling_n32768.tsv");

    fn close(value: f64, reference: f64) -> bool {
        (value - reference).abs() <= 1e-9 * reference.abs()
    }

    #[test]
    fn reference_record_reproduces_gls_coefficients() {
        let record = parse_bias_record(REFERENCE_TSV).unwrap();
        assert_eq!(
            record.levels,
            [64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768]
        );
        let fit = fit_bias_series(&record.levels, &record.mean, &record.covariance, 3).unwrap();
        // Reference: Python generalized least squares on the same record, with
        // the same difference-coordinate, correlation-scaled system.
        let coefficients = [3.24291477552313, -4.078668356065432, 2.0081278746136206];
        let errors = [
            0.0009524928776883341,
            0.024811826976201695,
            0.14900277854654653,
        ];
        for term in 0..3 {
            assert!(close(fit.coefficients[term], coefficients[term]), "{fit:?}");
            assert!(close(fit.standard_errors[term], errors[term]), "{fit:?}");
        }
        assert!(close(fit.chi2, 6.885501038528027), "{fit:?}");
        assert_eq!(fit.dof, 7);
        // Hypothesis value -180 zeta(3) zeta(1/2) / pi^4.
        assert!((fit.coefficients[0] - 3.243817).abs() < 1.5 * fit.standard_errors[0]);
    }

    #[test]
    fn dropping_pairing_or_a_term_moves_the_fit() {
        let record = parse_bias_record(REFERENCE_TSV).unwrap();
        let width = record.levels.len();
        let full = fit_bias_series(&record.levels, &record.mean, &record.covariance, 3).unwrap();
        let mut unpaired = vec![0.0; width * width];
        for level in 0..width {
            unpaired[level * width + level] = record.covariance[level * width + level];
        }
        let diagonal = fit_bias_series(&record.levels, &record.mean, &unpaired, 3).unwrap();
        // Python reference for the unpaired fit: C = 3.27430, error 0.01235, chi2 1.638.
        assert!(close(diagonal.coefficients[0], 3.2742950529448844));
        assert!(close(diagonal.chi2, 1.6380823937572608));
        assert!((diagonal.standard_errors[0] - 0.01235).abs() < 5e-6);
        assert!(diagonal.standard_errors[0] > 10.0 * full.standard_errors[0]);
        assert!((diagonal.chi2 - full.chi2).abs() > 1.0);
        let two = fit_bias_series(&record.levels, &record.mean, &record.covariance, 2).unwrap();
        assert!(close(two.chi2, 188.51818273215292));
        assert!(two.chi2 > 20.0 * two.dof as f64);
        assert!((two.coefficients[0] - full.coefficients[0]).abs() > 5.0 * full.standard_errors[0]);
    }

    #[test]
    fn fit_rejects_invalid_inputs() {
        let record = parse_bias_record(REFERENCE_TSV).unwrap();
        let (levels, mean, covariance) = (&record.levels, &record.mean, &record.covariance);
        assert!(fit_bias_series(levels, mean, covariance, 0).is_err());
        assert!(fit_bias_series(levels, &mean[1..], covariance, 3).is_err());
        let mut asymmetric = covariance.clone();
        asymmetric[1] *= 1.5;
        assert_eq!(
            fit_bias_series(levels, mean, &asymmetric, 3),
            Err(PlateBiasError::InvalidConfiguration)
        );
        let indefinite = vec![0.0; covariance.len()];
        assert_eq!(
            fit_bias_series(levels, mean, &indefinite, 3),
            Err(PlateBiasError::NotPositiveDefinite)
        );
    }

    #[test]
    fn record_text_round_trips() {
        let record = parse_bias_record(REFERENCE_TSV).unwrap();
        let comments = vec!["round trip".to_string()];
        let text = format_bias_record(&record, &comments);
        let parsed = parse_bias_record(&text).unwrap();
        assert_eq!(parsed, record);
        // Shortest round-trip float formatting makes the text a fixed point.
        assert_eq!(format_bias_record(&parsed, &comments), text);
        assert!(parse_bias_record("levels\t4\n").is_err());
    }

    #[test]
    fn sampler_nests_levels_and_bias_decreases_with_refinement() {
        let plan = PairedSamplingPlan {
            fine_points: 1024,
            coarse_points: 64,
            n_batches: 20,
            loops_per_batch: 200,
            seed: 20_261_203,
        };
        let batches = sample_paired_batch_means(&plan).unwrap();
        assert_eq!(batches.levels, [64, 128, 256, 512, 1024]);
        let (mean, covariance) = bias_mean_and_covariance(&batches).unwrap();
        assert!(mean.windows(2).all(|pair| pair[1] < pair[0]), "{mean:?}");
        assert!(mean[0] > 0.2 && mean[0] < 0.5, "{mean:?}");
        // Paired levels share one bridge, so the coarsest and finest batch
        // means are strongly correlated; independent draws give about zero.
        let width = mean.len();
        let correlation =
            covariance[width - 1] / (covariance[0] * covariance[width * width - 1]).sqrt();
        assert!(correlation > 0.9, "{correlation}");
        // The result does not depend on the worker schedule.
        let single = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .unwrap();
        let again = single.install(|| sample_paired_batch_means(&plan).unwrap());
        assert_eq!(again, batches);
    }

    #[test]
    fn nesting_check_rejects_an_inverted_level_order() {
        let mut violations = 0;
        for seed in 0..8_u64 {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            let mut positions = Vec::new();
            let mut out = [0.0; 2];
            if level_range_fourth_powers(16, &[16, 8], &mut rng, &mut positions, &mut out).is_err()
            {
                violations += 1;
            }
        }
        assert!(violations >= 6, "{violations}");
    }

    #[test]
    fn plan_validation_rejects_bad_levels() {
        let plan = PairedSamplingPlan {
            fine_points: 1000,
            coarse_points: 64,
            n_batches: 4,
            loops_per_batch: 4,
            seed: 1,
        };
        assert_eq!(
            sample_paired_batch_means(&plan),
            Err(PlateBiasError::InvalidConfiguration)
        );
    }

    const RUST_RECORD_TSV: &str =
        include_str!("../tests/data/paired_subsampling_rust_seed2026120401.tsv");

    #[test]
    fn retained_rust_record_refits_and_agrees_with_reference() {
        let record = parse_bias_record(RUST_RECORD_TSV).unwrap();
        let fit = fit_bias_series(&record.levels, &record.mean, &record.covariance, 3).unwrap();
        // Measured by the example plate_bias_record: seed 2026120401, 8000
        // batches of 1000 loops at N = 32768.
        assert!(close(fit.coefficients[0], 3.2436023562559404), "{fit:?}");
        assert!(
            close(fit.standard_errors[0], 0.0009595465748167193),
            "{fit:?}"
        );
        assert!(close(fit.chi2, 2.4146269322826086), "{fit:?}");
        // Independent seeds: the two fits agree within three combined errors.
        let reference = parse_bias_record(REFERENCE_TSV).unwrap();
        let other =
            fit_bias_series(&reference.levels, &reference.mean, &reference.covariance, 3).unwrap();
        let combined = fit.standard_errors[0].hypot(other.standard_errors[0]);
        assert!((fit.coefficients[0] - other.coefficients[0]).abs() < 3.0 * combined);
    }
}
