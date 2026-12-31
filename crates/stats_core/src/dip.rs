//! Hartigan dip test for unimodality.
//!
//! Implements the dip statistic (Hartigan & Hartigan, 1985) which measures
//! departure from unimodality in a sample.  The dip is the maximum difference
//! between the empirical CDF and the unimodal distribution function that
//! minimizes that maximum difference.
//!
//! # Algorithm
//!
//! 1. Sort the data.
//! 2. Fit the greatest convex minorant (GCM) and least concave majorant
//!    (LCM) to opposite sides of the empirical CDF jumps.
//! 3. Narrow the modal interval and accumulate the departures outside it.
//!
//! Estimate the p-value by simulation under the uniform reference null.
//! Each draw uses a fresh sample of the same size as the observations.
//!
//! # Literature
//!
//! - Hartigan, J. A. & Hartigan, P. M. (1985). The dip test of unimodality.
//!   Annals of Statistics, 13(1), 70-84.
//! - Hartigan, P. M. (1985). Algorithm AS 217: Computation of the dip statistic.
//!   Journal of the Royal Statistical Society C, 34(3), 320-325.
//! - The envelope scan follows the corrected AS 217 reference used by
//!   Maechler, Lu, Urlus and Kolyvakis in <https://github.com/RUrlus/diptest>.

use rand::RngExt;
use rand_chacha::ChaCha8Rng;

/// Result of the Hartigan dip test.
#[derive(Debug, Clone)]
pub struct DipTestResult {
    /// The dip statistic D_n.  Larger values indicate stronger evidence
    /// against unimodality.
    pub dip_statistic: f64,
    /// Monte Carlo p-value under the uniform null with a plus-one correction.
    pub p_value: f64,
    /// Number of uniform draws used for p-value estimation.
    pub n_permutations: usize,
    /// Sample size.
    pub n_samples: usize,
}

/// Compute the Hartigan dip statistic for finite data sorted in ascending order.
///
/// AS 217 narrows a modal interval using the greatest convex minorant and
/// least concave majorant of the empirical CDF. The envelopes use opposite
/// sides of each CDF jump. Distances stay in units of (2nD) until the final
/// division. The zero-minimum convention gives a zero dip for a constant
/// sample or an exactly collinear empirical rank diagram.
///
/// # Panics
///
/// Panics if any observation is nonfinite or the input is out of order.
pub fn dip_statistic(sorted: &[f64]) -> f64 {
    assert!(
        sorted.iter().all(|x| x.is_finite()),
        "nonfinite observation"
    );
    assert!(
        sorted.windows(2).all(|pair| pair[0] <= pair[1]),
        "dip statistic requires sorted observations"
    );
    dip_sorted(sorted)
}

fn dip_sorted(sorted: &[f64]) -> f64 {
    let n = sorted.len();
    if n < 2 || sorted[0] == sorted[n - 1] {
        return 0.0;
    }
    let minorant = envelope_links(sorted, 0..n);
    let majorant = envelope_links(sorted, (0..n).rev());
    let mut gcm = Vec::with_capacity(n);
    let mut lcm = Vec::with_capacity(n);
    let (mut low, mut high) = (0, n - 1);
    let mut dip = 0.0_f64;

    while low < high {
        collect_vertices(&minorant, high, low, &mut gcm);
        collect_vertices(&majorant, low, high, &mut lcm);
        let (gap, left, right) = modal_gap(sorted, &gcm, &lcm);
        if gap < dip {
            break;
        }
        dip = dip
            .max(outside_deviation(sorted, &gcm[left..], true))
            .max(outside_deviation(sorted, &lcm[right..], false));
        let next = (gcm[left], lcm[right]);
        if next == (low, high) {
            break;
        }
        (low, high) = next;
    }
    dip / (2.0 * n as f64)
}

fn envelope_links(sorted: &[f64], indices: impl Iterator<Item = usize>) -> Vec<usize> {
    let mut links = vec![0; sorted.len()];
    let mut vertices: Vec<usize> = Vec::with_capacity(sorted.len());
    for index in indices {
        while let [.., before, last] = vertices.as_slice() {
            let old_rank = last.abs_diff(*before) as f64;
            let new_rank = index.abs_diff(*last) as f64;
            let new_step = (sorted[index] - sorted[*last]).abs();
            let old_step = (sorted[*last] - sorted[*before]).abs();
            let new_product = new_step * old_rank;
            let old_product = old_step * new_rank;
            let correct_turn = if new_product.is_finite() && old_product.is_finite() {
                new_product < old_product
            } else {
                // Only the overflowing comparison needs smaller coordinates.
                let new_half = (sorted[index] * 0.5 - sorted[*last] * 0.5).abs();
                let old_half = (sorted[*last] * 0.5 - sorted[*before] * 0.5).abs();
                new_half / new_rank < old_half / old_rank
            };
            if correct_turn {
                break;
            }
            vertices.pop();
        }
        links[index] = vertices.last().copied().unwrap_or(index);
        vertices.push(index);
    }
    links
}

fn collect_vertices(links: &[usize], mut from: usize, to: usize, vertices: &mut Vec<usize>) {
    vertices.clear();
    vertices.push(from);
    while from != to {
        from = links[from];
        vertices.push(from);
    }
}

fn modal_gap(sorted: &[f64], gcm: &[usize], lcm: &[usize]) -> (f64, usize, usize) {
    let last_gcm = gcm.len() - 1;
    let last_lcm = lcm.len() - 1;
    if last_gcm == 1 && last_lcm == 1 {
        return (0.0, last_gcm, last_lcm);
    }

    let mut best = (0.0_f64, last_gcm, last_lcm);
    let (mut lower, mut upper) = (last_gcm - 1, 1);
    loop {
        let g = gcm[lower];
        let l = lcm[upper];
        let (point, start, stop, left, right, sign) = if g > l {
            (l, gcm[lower + 1], g, lower + 1, upper, 1.0)
        } else {
            (g, lcm[upper - 1], l, lower, upper, -1.0)
        };
        let width = sorted[stop] - sorted[start];
        if width > 0.0 {
            let fraction = interval_fraction(sorted[start], sorted[point], sorted[stop], width);
            let gap = sign * ((point - start) as f64 + sign - fraction * (stop - start) as f64);
            if gap >= best.0 {
                best = (gap, left, right);
            }
        }
        if g > l {
            upper = (upper + 1).min(last_lcm);
        } else {
            lower = lower.saturating_sub(1);
        }
        if gcm[lower] == lcm[upper] {
            break;
        }
    }
    best
}

fn interval_fraction(start: f64, point: f64, stop: f64, width: f64) -> f64 {
    if width.is_finite() {
        (point - start) / width
    } else {
        // Both positive differences share the same factor of two.
        (point * 0.5 - start * 0.5) / (stop * 0.5 - start * 0.5)
    }
}

fn outside_deviation(sorted: &[f64], vertices: &[usize], minorant: bool) -> f64 {
    let sign = if minorant { 1.0 } else { -1.0 };
    let mut worst = 0.0_f64;
    for pair in vertices.windows(2) {
        let start = pair[0].min(pair[1]);
        let stop = pair[0].max(pair[1]);
        worst = worst.max(1.0);
        let width = sorted[stop] - sorted[start];
        if stop - start > 1 && width > 0.0 {
            for rank in start + 1..stop {
                let fraction = interval_fraction(sorted[start], sorted[rank], sorted[stop], width);
                let gap = sign * ((rank - start) as f64 + sign - fraction * (stop - start) as f64);
                worst = worst.max(gap);
            }
        }
    }
    worst
}

/// Run the Hartigan dip test against the uniform reference null.
///
/// # Arguments
/// * `data` - Sample data (any order; will be sorted internally).
/// * `n_perm` - Number of uniform draws for p-value estimation.
/// * `rng` - Deterministic RNG for reproducibility.
///
/// # Returns
/// `DipTestResult` with the dip statistic, p-value, and metadata.
///
/// # Panics
/// Panics if `data` is empty or contains a nonfinite observation.
pub fn hartigan_dip_test(data: &[f64], n_perm: usize, rng: &mut ChaCha8Rng) -> DipTestResult {
    assert!(!data.is_empty(), "data must not be empty");

    let n = data.len();

    assert!(data.iter().all(|x| x.is_finite()), "nonfinite observation");
    let mut sorted = data.to_vec();
    sorted.sort_unstable_by(f64::total_cmp);

    let observed_dip = dip_sorted(&sorted);

    if n < 2 || n_perm == 0 {
        return DipTestResult {
            dip_statistic: observed_dip,
            p_value: 1.0,
            n_permutations: 0,
            n_samples: n,
        };
    }

    // Reuse the draw buffer across simulations.
    let mut count_ge = 0_usize;

    for _ in 0..n_perm {
        sorted.fill_with(|| rng.random::<f64>());
        sorted.sort_unstable_by(f64::total_cmp);
        if dip_sorted(&sorted) >= observed_dip {
            count_ge += 1;
        }
    }

    let p_value = (count_ge as f64 + 1.0) / (n_perm as f64 + 1.0);

    DipTestResult {
        dip_statistic: observed_dip,
        p_value,
        n_permutations: n_perm,
        n_samples: n,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    #[test]
    fn squared_uniform_midpoints_respect_the_unimodal_cdf_bound() {
        // The CDF sqrt(x) maps these points to the midpoints of the eight
        // empirical jumps. Its maximum CDF error is exactly 1/16.
        let data: Vec<_> = (0..8)
            .map(|index| ((f64::from(index) + 0.5) / 8.0).powi(2))
            .collect();
        assert!((dip_statistic(&data) - 1.0 / 16.0).abs() < 1e-14);
    }

    #[test]
    fn gaps_and_ties_match_two_separated_point_masses() {
        let data = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        assert_eq!(dip_statistic(&data), 0.25);
        let extreme = [
            -f64::MAX,
            -f64::MAX,
            -f64::MAX,
            f64::MAX,
            f64::MAX,
            f64::MAX,
        ];
        assert_eq!(dip_statistic(&extreme), 0.25);
    }

    #[test]
    fn test_uniform_small_dip() {
        // Uniform data is unimodal -> small dip statistic
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        let n = 200;
        let mut data: Vec<f64> = (0..n).map(|_| rng.random::<f64>()).collect();
        data.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let dip = dip_statistic(&data);
        // For uniform(0,1) with n=200, expected dip is ~0.01-0.03
        assert!(
            dip < 0.10,
            "Uniform data should have small dip, got {}",
            dip
        );
    }

    #[test]
    fn test_bimodal_large_dip() {
        // Bimodal: N(0,1) + N(5,1) mixture -> large dip, p < 0.01
        let mut rng = ChaCha8Rng::seed_from_u64(123);
        let n = 200;
        let mut data = Vec::with_capacity(n);

        for _ in 0..(n / 2) {
            // N(0, 0.5)
            let u1: f64 = rng.random::<f64>();
            let u2: f64 = rng.random::<f64>();
            let z = (-2.0_f64 * u1.ln()).sqrt() * (2.0_f64 * std::f64::consts::PI * u2).cos();
            data.push(z * 0.5);
        }
        for _ in 0..(n / 2) {
            // N(5, 0.5)
            let u1: f64 = rng.random::<f64>();
            let u2: f64 = rng.random::<f64>();
            let z = (-2.0_f64 * u1.ln()).sqrt() * (2.0_f64 * std::f64::consts::PI * u2).cos();
            data.push(5.0 + z * 0.5);
        }

        let mut test_rng = ChaCha8Rng::seed_from_u64(456);
        let result = hartigan_dip_test(&data, 1000, &mut test_rng);

        assert!(
            result.dip_statistic > 0.05,
            "Bimodal data should have large dip, got {}",
            result.dip_statistic
        );
        assert!(
            result.p_value < 0.01,
            "Bimodal data should have p < 0.01, got {}",
            result.p_value
        );
    }

    #[test]
    fn test_single_sample() {
        // N=1 edge case
        let data = vec![42.0];
        let mut rng = ChaCha8Rng::seed_from_u64(0);
        let result = hartigan_dip_test(&data, 100, &mut rng);

        assert_eq!(result.dip_statistic, 0.0);
        assert_eq!(result.n_samples, 1);
    }

    #[test]
    fn test_deterministic_seeding() {
        // Same seed -> same result
        let data: Vec<f64> = (0..50).map(|i| i as f64 / 50.0).collect();

        let mut rng1 = ChaCha8Rng::seed_from_u64(999);
        let result1 = hartigan_dip_test(&data, 500, &mut rng1);

        let mut rng2 = ChaCha8Rng::seed_from_u64(999);
        let result2 = hartigan_dip_test(&data, 500, &mut rng2);

        assert_eq!(result1.dip_statistic, result2.dip_statistic);
        assert_eq!(result1.p_value, result2.p_value);
    }

    #[test]
    fn outlier_preserves_distinct_small_values() {
        let a = f64::MIN_POSITIVE;
        let b = f64::from_bits(a.to_bits() + 4);
        for outlier in [1e100, f64::MAX] {
            let data = [a, a, a, b, b, b, outlier];
            assert!((dip_statistic(&data) - 3.0 / 14.0).abs() < 1e-14);
        }
    }

    #[test]
    fn reference_distinguishes_three_point_geometries() {
        assert_eq!(dip_statistic(&[0.0, 0.5, 1.0]), 0.0);
        assert!((dip_statistic(&[0.0, 0.1, 1.0]) - 1.0 / 6.0).abs() < 1e-14);
    }

    #[test]
    fn test_two_point_sample() {
        // N=2: two distinct points form a unimodal distribution
        // The dip should be 0 (any two-point sample is trivially unimodal)
        let data = vec![0.0, 1.0];
        let dip = dip_statistic(&data);
        assert!(
            dip < 0.01,
            "N=2 dip should be near zero (trivially unimodal), got {}",
            dip
        );
    }
}
