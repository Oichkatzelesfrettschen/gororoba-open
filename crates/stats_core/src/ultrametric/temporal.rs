//! Temporal cascade analysis for repeating transient sources.
//!
//! Analyzes the temporal structure of repeating Fast Radio Bursts (FRBs)
//! and other transient sources to detect Self-Organized Criticality (SOC)
//! patterns and ultrametric hierarchy in waiting-time distributions.
//!
//! # Physical Motivation
//!
//! If FRB emission is driven by SOC (e.g., magnetospheric reconnection
//! avalanches), the waiting times and energies should exhibit:
//! 1. Power-law distributions (scale invariance)
//! 2. Long-range temporal correlations (Hurst exponent H > 0.5)
//! 3. Hierarchical/ultrametric temporal structure (nested avalanches)
//!
//! # Algorithm
//!
//! 1. Extract waiting times dt_i = t_{i+1} - t_i from burst timestamps
//! 2. Compute waiting-time statistics (mean, median, coefficient of variation)
//! 3. Estimate Hurst exponent via R/S analysis (log-scaling method from `gororoba_algebra`)
//! 4. Build distance matrix in (log_dt, log_energy) space
//! 5. Run ultrametric fraction test on the distance matrix
//! 6. Run dendrogram analysis on the distance matrix
//!
//! # References
//!
//! - Aschwanden (2011): SOC in astrophysics
//! - Cheng et al. (2020): FRB 121102 waiting time distributions
//! - Wang & Zhang (2019): FRB energy distributions

use rand::prelude::*;
use rand_chacha::ChaCha8Rng;

use crate::claims_gates::Verdict;

/// Statistics of waiting-time distribution.
#[derive(Debug, Clone)]
pub struct WaitingTimeStats {
    /// Number of bursts.
    pub n_bursts: usize,
    /// Number of waiting times (n_bursts - 1).
    pub n_intervals: usize,
    /// Mean waiting time (same units as input timestamps).
    pub mean_dt: f64,
    /// Median waiting time.
    pub median_dt: f64,
    /// Standard deviation of waiting times.
    pub std_dt: f64,
    /// Coefficient of variation (std/mean). CV >> 1 indicates clustered bursts.
    pub cv: f64,
    /// Minimum waiting time.
    pub min_dt: f64,
    /// Maximum waiting time.
    pub max_dt: f64,
}

/// Complete temporal cascade analysis result.
#[derive(Debug, Clone)]
pub struct CascadeAnalysis {
    /// Source identifier.
    pub source_id: String,
    /// Number of bursts analyzed.
    pub n_bursts: usize,
    /// Number of bursts with a measured energy, each one point of the distance matrix.
    pub n_points: usize,
    /// Waiting time statistics.
    pub waiting_time_stats: WaitingTimeStats,
    /// Hurst exponent from R/S analysis of waiting times.
    /// H > 0.5 indicates long-range temporal correlations (persistence).
    /// H = 0.5 is random walk (no memory).
    /// H < 0.5 indicates anti-persistence.
    pub hurst_exponent: f64,
    /// Ultrametric fraction in (log_dt, log_energy) space.
    pub ultrametric_fraction: f64,
    /// Mean ultrametric fraction with the energies permuted against the waiting times.
    pub null_fraction_mean: f64,
    /// P-value for ultrametric test.
    pub p_value: f64,
    /// Verdict.
    pub verdict: Verdict,
}

/// Compute waiting-time statistics from sorted burst timestamps.
pub fn waiting_time_statistics(timestamps: &[f64]) -> WaitingTimeStats {
    let n = timestamps.len();
    assert!(n >= 2, "Need at least 2 bursts for waiting times");

    let mut dts: Vec<f64> = timestamps
        .windows(2)
        .map(|w| w[1] - w[0])
        .filter(|&dt| dt > 0.0) // Filter out simultaneous bursts
        .collect();

    let n_intervals = dts.len();
    if n_intervals == 0 {
        return WaitingTimeStats {
            n_bursts: n,
            n_intervals: 0,
            mean_dt: 0.0,
            median_dt: 0.0,
            std_dt: 0.0,
            cv: 0.0,
            min_dt: 0.0,
            max_dt: 0.0,
        };
    }

    let mean_dt = dts.iter().sum::<f64>() / n_intervals as f64;
    let var_dt = dts.iter().map(|dt| (dt - mean_dt).powi(2)).sum::<f64>() / n_intervals as f64;
    let std_dt = var_dt.sqrt();

    dts.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median_dt = dts[n_intervals / 2];
    let min_dt = dts[0];
    let max_dt = dts[n_intervals - 1];

    let cv = if mean_dt > 0.0 { std_dt / mean_dt } else { 0.0 };

    WaitingTimeStats {
        n_bursts: n,
        n_intervals,
        mean_dt,
        median_dt,
        std_dt,
        cv,
        min_dt,
        max_dt,
    }
}

/// Estimate the Hurst exponent from a time series using R/S analysis.
///
/// Uses `gororoba_algebra::hurst_rs_analysis` (log-scaling R/S method).
/// Returns H in [0, 1]. H > 0.5 indicates persistence (long memory).
///
/// Falls back to 0.5 (null hypothesis) if:
/// - Series is too short (< 10 points)
/// - R/S regression fails (degenerate data)
/// - The result is NaN or infinite
pub fn estimate_hurst(series: &[f64]) -> f64 {
    if series.len() < 10 {
        return 0.5; // Not enough data; return null hypothesis
    }

    match gororoba_algebra::hurst_rs_analysis(series, 10, series.len() / 2) {
        Some(r) if r.hurst.is_finite() => r.hurst.clamp(0.0, 1.0),
        _ => 0.5, // Fallback to null if regression fails
    }
}

/// Order of the gaps between the bursts of one source.
#[derive(Debug, Clone, Copy)]
pub struct GapOrder {
    /// Ultrametric fraction of the burst times.
    pub fraction: f64,
    /// Mean fraction with the gaps in random order.
    pub null_fraction_mean: f64,
    /// One-sided p-value: the share of orders that reach the fraction. NaN with fewer than three bursts.
    pub p_value: f64,
}

/// Test the order of the gaps between bursts against random orders of the same gaps.
///
/// On a line the merge heights of single linkage are the gaps, so a null that keeps the gaps reads their order alone. A
/// renewal process gives a p-value that holds its level, and equal gaps or few bursts a larger one. Runs of short gaps give
/// a small one, whether a cascade or a change of the burst rate makes them, so a small p-value does not name a hierarchy.
pub fn gap_order_test(
    timestamps: &[f64],
    n_triples: usize,
    n_permutations: usize,
    seed: u64,
) -> GapOrder {
    assert!(timestamps.is_sorted(), "timestamps in ascending order");
    assert!(
        n_triples > 0 && n_permutations > 0,
        "at least one triple and one permutation"
    );
    let n = timestamps.len();
    if n < 3 {
        return GapOrder {
            fraction: f64::NAN,
            null_fraction_mean: f64::NAN,
            p_value: f64::NAN,
        };
    }
    let mut gaps: Vec<f64> = timestamps.windows(2).map(|w| w[1] - w[0]).collect();
    let fraction = |gaps: &[f64]| {
        let mut distances = Vec::with_capacity(n * (n - 1) / 2);
        for i in 0..gaps.len() {
            let mut length = 0.0;
            for gap in &gaps[i..] {
                length += gap;
                distances.push(length);
            }
        }
        super::ultrametric_fraction_from_matrix(&distances, n, n_triples, seed)
    };
    let observed = fraction(&gaps);
    let mut rng = ChaCha8Rng::seed_from_u64(seed.wrapping_add(4_000_000));
    let (mut sum, mut reached) = (0.0, 0_usize);
    for _ in 0..n_permutations {
        gaps.shuffle(&mut rng);
        let null = fraction(&gaps);
        sum += null;
        reached += usize::from(null >= observed);
    }
    GapOrder {
        fraction: observed,
        null_fraction_mean: sum / n_permutations as f64,
        p_value: (reached as f64 + 1.0) / (n_permutations as f64 + 1.0),
    }
}

/// Run the full temporal cascade analysis for a repeating source.
///
/// `source_id`: identifier for the source (e.g., "FRB20220912A").
/// `timestamps`: sorted burst arrival times (MJD or seconds).
/// `energies`: burst energies or fluences in the order of `timestamps`; `None` where none was measured.
///             Such a burst counts for the waiting times and gives no point.
/// `n_triples`: number of triples for ultrametric test.
/// `n_permutations`: permutations of the energies against the waiting times.
/// `seed`: RNG seed.
///
/// The null holds both marginal distributions and breaks the link between energy and waiting time, so the test reads that
/// link alone: a hierarchy of the waiting times by themselves is the same in the data and in each draw. The p-value holds
/// its level when the energies are exchangeable; serial correlation in both series makes it too small. With fewer than
/// three points it is NaN and the verdict `Uncertain`.
pub fn analyze_temporal_cascade(
    source_id: &str,
    timestamps: &[f64],
    energies: &[Option<f64>],
    n_triples: usize,
    n_permutations: usize,
    seed: u64,
) -> CascadeAnalysis {
    let n = timestamps.len();
    assert!(n >= 3, "Need at least 3 bursts for cascade analysis");
    assert_eq!(energies.len(), n, "one energy entry for each burst");
    assert!(timestamps.is_sorted(), "timestamps in ascending order");
    assert!(
        n_triples > 0 && n_permutations > 0,
        "at least one triple and one permutation"
    );

    // 1. Waiting time statistics
    let wt_stats = waiting_time_statistics(timestamps);

    // 2. Hurst exponent on waiting times
    let waiting_times: Vec<f64> = timestamps
        .windows(2)
        .map(|w| w[1] - w[0])
        .filter(|&dt| dt > 0.0)
        .collect();
    let hurst_exp = estimate_hurst(&waiting_times);

    // 3. Build distance matrix in (log_dt, log_energy) space
    // Each burst i with an energy is represented by (log(dt_before), log(energy_i))
    // For the first burst, use dt_after instead of dt_before
    let (log_dt, mut log_energy): (Vec<f64>, Vec<f64>) = (0..n)
        .filter_map(|i| {
            let energy = energies[i].filter(|e| e.is_finite() && *e > 0.0)?;
            let dt = timestamps[i.max(1)] - timestamps[i.max(1) - 1];
            Some((dt.max(1e-10).ln(), energy.ln()))
        })
        .unzip();
    let n_points = log_dt.len();
    if n_points < 3 {
        return CascadeAnalysis {
            source_id: source_id.to_string(),
            n_bursts: n,
            n_points,
            waiting_time_stats: wt_stats,
            hurst_exponent: hurst_exp,
            ultrametric_fraction: f64::NAN,
            null_fraction_mean: f64::NAN,
            p_value: f64::NAN,
            verdict: Verdict::Uncertain,
        };
    }

    // 4. Ultrametric fraction. One seed for the data and each permutation keeps the same triples, so the fraction is a
    // fixed function of the points.
    let fraction = |log_energy: &[f64]| {
        let mut dist_matrix = Vec::with_capacity(n_points * (n_points - 1) / 2);
        for i in 0..n_points {
            for j in (i + 1)..n_points {
                dist_matrix.push((log_dt[i] - log_dt[j]).hypot(log_energy[i] - log_energy[j]));
            }
        }
        super::ultrametric_fraction_from_matrix(&dist_matrix, n_points, n_triples, seed)
    };
    let obs_frac = fraction(&log_energy);

    // 5. Null: permute the energies against the waiting times.
    let mut rng = ChaCha8Rng::seed_from_u64(seed.wrapping_add(3_000_000));
    let null_fracs: Vec<f64> = (0..n_permutations)
        .map(|_| {
            log_energy.shuffle(&mut rng);
            fraction(&log_energy)
        })
        .collect();

    let null_mean = null_fracs.iter().sum::<f64>() / n_permutations as f64;

    // One-sided p-value: fraction of null >= observed
    let n_ge = null_fracs.iter().filter(|&&f| f >= obs_frac).count();
    let p_value = (n_ge as f64 + 1.0) / (n_permutations as f64 + 1.0);

    let verdict = if p_value < 0.05 {
        Verdict::Pass
    } else {
        Verdict::Fail
    };

    CascadeAnalysis {
        source_id: source_id.to_string(),
        n_bursts: n,
        n_points,
        waiting_time_stats: wt_stats,
        hurst_exponent: hurst_exp,
        ultrametric_fraction: obs_frac,
        null_fraction_mean: null_mean,
        p_value,
        verdict,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_waiting_time_statistics_basic() {
        let timestamps = vec![0.0, 1.0, 3.0, 6.0, 10.0];
        let stats = waiting_time_statistics(&timestamps);

        assert_eq!(stats.n_bursts, 5);
        assert_eq!(stats.n_intervals, 4);
        // dt = [1, 2, 3, 4], mean = 2.5
        assert!((stats.mean_dt - 2.5).abs() < 1e-10);
        assert!((stats.min_dt - 1.0).abs() < 1e-10);
        assert!((stats.max_dt - 4.0).abs() < 1e-10);
    }

    #[test]
    fn test_waiting_time_cv_clustered() {
        // Highly clustered bursts: short intervals interspersed with long gaps
        let timestamps = vec![0.0, 0.1, 0.2, 100.0, 100.1, 100.2];
        let stats = waiting_time_statistics(&timestamps);

        // CV should be >> 1 for clustered data
        assert!(
            stats.cv > 1.0,
            "Clustered bursts should have CV >> 1, got {}",
            stats.cv
        );
    }

    #[test]
    fn test_hurst_exponent_range() {
        // Random walk should give H ~ 0.5
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        let series: Vec<f64> = (0..100).map(|_| rng.random_range(0.0..1.0)).collect();

        let h = estimate_hurst(&series);
        assert!(
            (0.0..=1.0).contains(&h),
            "Hurst exponent should be in [0,1], got {}",
            h
        );
    }

    #[test]
    fn test_cascade_analysis_smoke() {
        // Synthetic repeating source with regular intervals
        let timestamps: Vec<f64> = (0..20).map(|i| i as f64 * 1.0).collect();
        let energies: Vec<Option<f64>> = (0..20).map(|i| Some((i as f64 + 1.0) * 10.0)).collect();

        let result = analyze_temporal_cascade(
            "TEST_SOURCE",
            &timestamps,
            &energies,
            1_000,
            20, // Small for speed
            42,
        );

        assert_eq!(result.source_id, "TEST_SOURCE");
        assert_eq!(result.n_bursts, 20);
        assert!(result.ultrametric_fraction >= 0.0 && result.ultrametric_fraction <= 1.0);
        assert!(result.p_value >= 0.0 && result.p_value <= 1.0);
    }

    #[test]
    fn test_cascade_no_energies() {
        let timestamps: Vec<f64> = (0..10).map(|i| i as f64 * 2.0).collect();
        let mut energies = vec![None; 10];
        energies[3] = Some(1.0);
        energies[4] = Some(f64::NAN);
        let result = analyze_temporal_cascade("NO_ENERGY", &timestamps, &energies, 500, 10, 42);
        assert_eq!((result.n_bursts, result.n_points), (10, 1));
        assert!(result.p_value.is_nan());
        assert_eq!(result.verdict, Verdict::Uncertain);
    }

    /// 30 bursts after gaps of two sizes. With `linked` the energy has the size of the gap before it, else any size.
    fn synthetic_p_value(seed: u64, linked: bool) -> f64 {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let (mut time, mut timestamps, mut energies) = (0.0, vec![0.0], vec![None]);
        for _ in 0..30 {
            let level = if rng.random_bool(0.5) { 6.0 } else { -6.0 };
            time += (level + rng.random_range(-0.5_f64..0.5)).exp();
            timestamps.push(time);
            let log_energy: f64 = if linked {
                level + rng.random_range(-0.5..0.5)
            } else {
                rng.random_range(-6.0..6.0)
            };
            energies.push(Some(log_energy.exp()));
        }
        analyze_temporal_cascade("SYNTHETIC", &timestamps, &energies, 900, 99, seed).p_value
    }

    /// A null that draws the data again gives 1/(n+1) or 1 alone, and one that draws energies of two sizes gives 1.
    #[test]
    fn test_cascade_p_value_is_calibrated() {
        let p: Vec<f64> = (0..200)
            .map(|seed| synthetic_p_value(seed, false))
            .collect();
        let low = p.iter().filter(|p| **p < 0.05).count();
        assert!((2..=20).contains(&low), "{low} of 200 below 0.05");
        let inner = p.iter().filter(|p| **p > 0.05 && **p < 0.95).count();
        assert!(inner > 150, "{inner} of 200 between 0.05 and 0.95");
    }

    /// Weak bursts in quick succession and strong ones after long gaps: two clusters, which the permutation splits in four.
    #[test]
    fn test_cascade_p_value_sees_a_hierarchy() {
        for seed in 0..20 {
            let p = synthetic_p_value(seed, true);
            assert!(p < 0.05, "seed {seed}: {p}");
        }
    }

    /// Share of 100 synthetic sources with a gap-order p-value at or below 0.05.
    fn gap_order_rate(gaps: impl Fn(&mut ChaCha8Rng) -> Vec<f64>) -> usize {
        (0..100)
            .filter(|&seed| {
                let mut rng = ChaCha8Rng::seed_from_u64(seed);
                let mut times = vec![0.0];
                for gap in gaps(&mut rng) {
                    times.push(times[times.len() - 1] + gap);
                }
                gap_order_test(&times, 1_000, 99, 10_000 + seed).p_value <= 0.05
            })
            .count()
    }

    fn exponential(rng: &mut ChaCha8Rng) -> f64 {
        -(1.0 - rng.random_range(0.0..1.0_f64)).ln()
    }

    #[test]
    fn test_gap_order_is_calibrated_on_renewal_gaps() {
        let rate = gap_order_rate(|rng| (0..40).map(|_| exponential(rng)).collect());
        assert!(rate <= 13, "{rate} of 100");
        let rate = gap_order_rate(|rng| (0..40).map(|_| exponential(rng).powi(3)).collect());
        assert!(rate <= 13, "{rate} of 100");
    }

    /// Each level of a binary cascade scales all the gaps below it.
    /// 2^levels gaps whose scales split in two at each level.
    fn cascade_gaps(rng: &mut ChaCha8Rng, levels: u32) -> Vec<f64> {
        let mut log_gaps = vec![0.0_f64; 1 << levels];
        for level in 1..=levels {
            for block in log_gaps.chunks_mut(1 << (levels - level)) {
                let step = if rng.random_bool(0.5) { 1.0 } else { -1.0 };
                block.iter_mut().for_each(|gap| *gap += step);
            }
        }
        log_gaps.into_iter().map(f64::exp).collect()
    }

    #[test]
    fn test_gap_order_sees_a_cascade() {
        let rate = gap_order_rate(|rng| cascade_gaps(rng, 6));
        assert!(rate >= 50, "{rate} of 100");
    }

    /// Seventeen bursts hide most cascades, so a large p-value of a short source says little.
    #[test]
    fn test_gap_order_misses_most_cascades_of_a_short_source() {
        let rate = gap_order_rate(|rng| cascade_gaps(rng, 4));
        println!("cascades seen with 17 bursts: {rate} of 100");
        assert!(rate < 50, "{rate} of 100");
    }

    /// One change of the burst rate is seen as well, so the test does not tell it from a cascade.
    #[test]
    fn test_gap_order_sees_a_rate_change() {
        let rate = gap_order_rate(|rng| {
            (0..60)
                .map(|i| exponential(rng) * if i < 30 { 1.0 } else { 10.0 })
                .collect()
        });
        assert!(rate >= 50, "{rate} of 100");
    }

    #[test]
    fn test_gap_order_needs_three_bursts() {
        assert!(gap_order_test(&[0.0, 1.0], 10, 10, 1).p_value.is_nan());
    }
}
