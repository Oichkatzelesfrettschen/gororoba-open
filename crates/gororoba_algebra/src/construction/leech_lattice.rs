//! Leech lattice (Lambda_24) from the extended binary Golay code.
//!
//! # Coordinates
//!
//! In units of `1/sqrt(8)` the lattice consists of the integer vectors `x` for which
//! some `m` in `{0, 1}` satisfies three conditions (Conway & Sloane, Ch. 4, Sec. 11):
//!
//! ```text
//! x_k = m (mod 2) for every k
//! ((x_k - m) / 2 mod 2)_k is a Golay codeword
//! sum x_k = 4m (mod 8)
//! ```
//!
//! The Construction A lattice `{ x : x mod 2 in C_24 }` is a different lattice: it
//! contains `2 e_k`, whose scaled squared norm is 1/2.
//!
//! # Invariants
//!
//! - Even and unimodular, with minimum squared norm 4; the other 23 even unimodular
//!   lattices in 24 dimensions have vectors of squared norm 2
//! - Kissing number: 196560
//! - Covering radius: sqrt(2)
//! - Automorphism group: Co_0 (Conway's group), order 8315553613086720000
//! - Deep holes: 23 types, one for each of those 23 lattices
//!
//! # References
//!
//! - Conway & Sloane, "Sphere Packings, Lattices and Groups", Ch. 4 (1999)
//! - Cohn, Kumar, Miller, Radchenko & Viazovska (2017), "The sphere packing problem in
//!   dimension 24"
//! - Conway (1969), "A characterisation of Leech's lattice"

use super::golay_code;

/// A point in 24-dimensional space.
pub type Point24 = [f64; 24];

/// Classification of a point relative to the Leech lattice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoleType {
    /// On or very near a lattice point (distance^2 < epsilon).
    LatticePoint,
    /// In a shallow hole (0 < distance^2 < deep_threshold).
    ShallowHole,
    /// In a deep hole (distance^2 near covering radius^2 = 2).
    DeepHole,
}

/// Result of the closest vector problem.
#[derive(Debug, Clone)]
pub struct CvpResult {
    /// Nearest lattice point.
    pub nearest_point: Point24,
    /// Squared Euclidean distance to the nearest lattice point.
    pub distance_squared: f64,
    /// Classification of the target point.
    pub classification: HoleType,
}

/// Threshold for classifying as "on lattice" (distance^2 < this).
const LATTICE_EPSILON: f64 = 0.01;
/// Threshold for deep hole classification (distance^2 > this).
/// Covering radius = sqrt(2), so deep holes have dist^2 near 2.0.
const DEEP_HOLE_THRESHOLD: f64 = 1.5;
/// Largest coordinate magnitude `LeechBasis::cvp` accepts, `2^40`.
const MAX_COORDINATE: f64 = 1_099_511_627_776.0;

/// Leech lattice basis with an exact closest-vector decoder.
pub struct LeechBasis {
    /// Lattice basis vectors (24x24 row-major), minimum squared norm 4.
    basis: [Point24; 24],
    /// The 4096 Golay codewords that index the cosets searched by `cvp`.
    codewords: Vec<[u8; 24]>,
}

/// Norm squared of a 24D vector.
fn norm_sq24(a: &Point24) -> f64 {
    a.iter().map(|x| x * x).sum()
}

/// Leech lattice basis in units of `1/sqrt(8)`, as exact integers.
///
/// Rows 0..=10 are `2 g_i` for the generators `g_i` of `[I_12 | P]`, row 11 is
/// `(1, ..., 1, -3)`, rows 12..=22 are `4 e_k - 4 e_23` and row 23 is `8 e_23`.
/// The determinant has absolute value `2^36 = sqrt(8)^24`. Row 11 replaces
/// `2 g_11`, which equals twice row 11 plus an integer combination of the other rows.
pub fn leech_basis_sqrt8() -> [[i64; 24]; 24] {
    let mut rows = [[0i64; 24]; 24];
    for (i, row) in rows.iter_mut().enumerate() {
        match i {
            0..=10 => {
                row[i] = 2;
                for (x, &p) in row[12..].iter_mut().zip(&golay_code::GOLAY_P_MATRIX[i]) {
                    *x = 2 * i64::from(p);
                }
            }
            11 => {
                *row = [1; 24];
                row[23] = -3;
            }
            23 => row[23] = 8,
            _ => {
                row[i] = 4;
                row[23] = -4;
            }
        }
    }
    rows
}

/// Whether `x / sqrt(8)` is a Leech lattice vector.
pub fn is_leech_vector_sqrt8(x: &[i64; 24]) -> bool {
    let m = x[0].rem_euclid(2);
    x.iter().all(|v| v.rem_euclid(2) == m)
        && golay_code::is_golay_codeword(&x.map(|v| u8::from((v - m).rem_euclid(4) == 2)))
        && x.iter().map(|v| v.rem_euclid(8)).sum::<i64>() % 8 == 4 * m
}

impl LeechBasis {
    /// Create the basis and the coset table of the decoder.
    pub fn new() -> Self {
        Self {
            basis: leech_basis_sqrt8().map(|row| row.map(|x| x as f64 / 8f64.sqrt())),
            codewords: golay_code::golay_codewords(),
        }
    }

    /// Exact closest lattice vector.
    ///
    /// A parity `m` and a codeword `c` fix each coordinate modulo 4 (units of
    /// `1/sqrt(8)`), so each coordinate rounds independently. The rounded sum is a
    /// multiple of 4; when it misses `4m` modulo 8, the coordinate with the cheapest
    /// second choice moves by 4. The minimum over the 8192 pairs `(m, c)` is the closest
    /// vector, at most the covering radius `sqrt(2)` away.
    ///
    /// # Panics
    ///
    /// When a coordinate is NaN or exceeds `MAX_COORDINATE` in absolute value. Within that
    /// range the rounded coordinates and their sum are exact integers in `f64`.
    pub fn cvp(&self, target: &Point24) -> CvpResult {
        assert!(
            target.iter().all(|x| x.abs() <= MAX_COORDINATE),
            "cvp target outside [-{MAX_COORDINATE}, {MAX_COORDINATE}]"
        );
        let t = target.map(|x| x * 8f64.sqrt());
        // For each coordinate and residue modulo 4: the nearest integer of that residue,
        // the second nearest, their squared distances.
        let choices = t.map(|x| {
            [0.0, 1.0, 2.0, 3.0].map(|r| {
                let near = r + 4.0 * ((x - r) / 4.0).round();
                let next = if x > near { near + 4.0 } else { near - 4.0 };
                (near, next, (x - near).powi(2), (x - next).powi(2))
            })
        });

        let mut best = (f64::INFINITY, [0.0; 24]);
        for m in 0..2usize {
            for word in &self.codewords {
                let mut dist_sq = 0.0;
                let mut sum = 0.0;
                let mut swap = (f64::INFINITY, 0);
                for (k, (choice, &c)) in choices.iter().zip(word).enumerate() {
                    let (near, _, near_sq, next_sq) = choice[m + 2 * usize::from(c)];
                    dist_sq += near_sq;
                    sum += near;
                    if next_sq - near_sq < swap.0 {
                        swap = (next_sq - near_sq, k);
                    }
                }
                let moved = (sum - 4.0 * m as f64).rem_euclid(8.0) != 0.0;
                if moved {
                    dist_sq += swap.0;
                }
                if dist_sq < best.0 {
                    let mut point = [0.0; 24];
                    for (k, x) in point.iter_mut().enumerate() {
                        let choice = choices[k][m + 2 * usize::from(word[k])];
                        *x = if moved && k == swap.1 {
                            choice.1
                        } else {
                            choice.0
                        };
                    }
                    best = (dist_sq, point);
                }
            }
        }

        let nearest_point = best.1.map(|x| x / 8f64.sqrt());
        let distance_squared = best.0 / 8.0;
        let classification = if distance_squared < LATTICE_EPSILON {
            HoleType::LatticePoint
        } else if distance_squared > DEEP_HOLE_THRESHOLD {
            HoleType::DeepHole
        } else {
            HoleType::ShallowHole
        };

        CvpResult {
            nearest_point,
            distance_squared,
            classification,
        }
    }

    /// Batch CVP on multiple target points.
    pub fn decode_batch(&self, targets: &[Point24]) -> Vec<CvpResult> {
        targets.iter().map(|t| self.cvp(t)).collect()
    }

    /// Return a reference to the lattice basis.
    pub fn basis(&self) -> &[Point24; 24] {
        &self.basis
    }
}

impl Default for LeechBasis {
    fn default() -> Self {
        Self::new()
    }
}

/// Project a signal chunk onto 24D space.
///
/// If the chunk length is exactly 24, use it directly.
/// If shorter, zero-pad. If longer, average consecutive samples
/// to reduce to 24 dimensions.
///
/// The result `u` has norm 1, or is 0 for a chunk of norm at most 1e-30. A nonzero
/// lattice vector `v` has `|v| >= 2`, so `|u - v| >= |v| - 1 >= 1 = |u - 0|`: every unit
/// vector lies at squared distance exactly 1 from the lattice, and `LeechBasis::cvp`
/// classifies every one as `HoleType::ShallowHole`. The classification of a normalized
/// chunk carries no information about the signal.
///
/// # Panics
///
/// When the norm of the averaged chunk is NaN or infinite.
pub fn project_signal_chunk(chunk: &[f64]) -> Point24 {
    let mut point = [0.0f64; 24];
    if chunk.is_empty() {
        return point;
    }

    if chunk.len() <= 24 {
        // Zero-pad
        for (i, &v) in chunk.iter().enumerate() {
            point[i] = v;
        }
    } else {
        // Average bins to reduce to 24
        let bin_size = chunk.len() as f64 / 24.0;
        for (i, p) in point.iter_mut().enumerate() {
            let start = (i as f64 * bin_size) as usize;
            let end = ((i + 1) as f64 * bin_size).min(chunk.len() as f64) as usize;
            if end > start {
                let sum: f64 = chunk[start..end].iter().sum();
                *p = sum / (end - start) as f64;
            }
        }
    }

    // Normalize to unit sphere (if nonzero)
    let norm = norm_sq24(&point).sqrt();
    assert!(norm.is_finite(), "signal chunk with a non-finite norm");
    if norm > 1e-30 {
        for v in &mut point {
            *v /= norm;
        }
    }

    point
}

/// Compute hole statistics for a batch of CVP results.
#[derive(Debug, Clone)]
pub struct HoleStatistics {
    pub total: usize,
    pub lattice_points: usize,
    pub shallow_holes: usize,
    pub deep_holes: usize,
    pub mean_distance_sq: f64,
    pub max_distance_sq: f64,
}

impl HoleStatistics {
    pub fn from_results(results: &[CvpResult]) -> Self {
        let total = results.len();
        let mut lattice_points = 0;
        let mut shallow_holes = 0;
        let mut deep_holes = 0;
        let mut sum_dist = 0.0;
        let mut max_dist = 0.0f64;

        for r in results {
            match r.classification {
                HoleType::LatticePoint => lattice_points += 1,
                HoleType::ShallowHole => shallow_holes += 1,
                HoleType::DeepHole => deep_holes += 1,
            }
            sum_dist += r.distance_squared;
            max_dist = max_dist.max(r.distance_squared);
        }

        Self {
            total,
            lattice_points,
            shallow_holes,
            deep_holes,
            mean_distance_sq: if total > 0 {
                sum_dist / total as f64
            } else {
                0.0
            },
            max_distance_sq: max_dist,
        }
    }

    pub fn lattice_fraction(&self) -> f64 {
        if self.total > 0 {
            self.lattice_points as f64 / self.total as f64
        } else {
            0.0
        }
    }

    pub fn shallow_fraction(&self) -> f64 {
        if self.total > 0 {
            self.shallow_holes as f64 / self.total as f64
        } else {
            0.0
        }
    }

    pub fn deep_fraction(&self) -> f64 {
        if self.total > 0 {
            self.deep_holes as f64 / self.total as f64
        } else {
            0.0
        }
    }
}

/// Theta series coefficient: number of lattice vectors at given norm.
///
/// First few values for the Leech lattice:
/// theta_0 = 1, theta_4 = 196560, theta_6 = 16773120, theta_8 = 398034000
///
/// Only returns known values; returns None for norms > 8 or odd norms.
pub fn theta_series_coefficient(norm: usize) -> Option<u64> {
    match norm {
        0 => Some(1),
        2 => Some(0), // No vectors of norm 2 (defining property)
        4 => Some(196_560),
        6 => Some(16_773_120),
        8 => Some(398_034_000),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(a: &[i64; 24], b: &[i64; 24]) -> i64 {
        a.iter().zip(b).map(|(x, y)| x * y).sum()
    }

    fn scaled(x: &[i64; 24]) -> Point24 {
        x.map(|v| v as f64 / 8f64.sqrt())
    }

    /// Fraction-free (Bareiss) determinant.
    fn determinant(rows: &[[i64; 24]; 24]) -> i128 {
        let mut a = rows.map(|row| row.map(i128::from));
        let (mut sign, mut previous) = (1, 1);
        for k in 0..23 {
            let Some(pivot) = (k..24).find(|&i| a[i][k] != 0) else {
                return 0;
            };
            if pivot != k {
                a.swap(pivot, k);
                sign = -sign;
            }
            let top = a[k];
            for row in a.iter_mut().skip(k + 1) {
                let lead = row[k];
                for (x, t) in row.iter_mut().zip(&top).skip(k + 1) {
                    *x = (*x * top[k] - lead * t) / previous;
                }
            }
            previous = top[k];
        }
        sign * a[23][23]
    }

    /// Every integer vector of squared length `8 * norm`, `norm <= 4`, that passes
    /// `is_leech_vector_sqrt8`.
    ///
    /// An even vector is `2y` with `|y|^2 = 2 norm <= 8`, and the odd support of `y` is a
    /// codeword, so it is empty or one of the octads. An odd vector has 24 odd squares
    /// summing to at most 32, so at most one entry is 3 or -3 and the rest are 1 or -1.
    fn short_vectors(norm: i64) -> Vec<[i64; 24]> {
        let mut found = Vec::new();
        let mut keep = |x: [i64; 24]| {
            if dot(&x, &x) == 8 * norm && is_leech_vector_sqrt8(&x) {
                found.push(x);
            }
        };
        for i in 0..24 {
            for s in [-4, 4] {
                let mut x = [0; 24];
                x[i] = s;
                keep(x);
                for j in 0..i {
                    for t in [-4, 4] {
                        let mut y = x;
                        y[j] = t;
                        keep(y);
                    }
                }
            }
        }
        for word in golay_code::golay_codewords() {
            if golay_code::hamming_weight(&word) == 8 {
                for signs in 0u32..256 {
                    let mut bit = 0;
                    keep(word.map(|c| {
                        if c == 0 {
                            return 0;
                        }
                        bit += 1;
                        if signs >> (bit - 1) & 1 == 1 { -2 } else { 2 }
                    }));
                }
            }
            let units = word.map(|c| if c == 1 { -1 } else { 1 });
            keep(units);
            for k in 0..24 {
                let mut x = units;
                x[k] *= -3;
                keep(x);
            }
        }
        found
    }

    #[test]
    fn test_basis_is_even_unimodular() {
        let rows = leech_basis_sqrt8();
        assert_eq!(determinant(&rows).abs(), 1 << 36);
        for a in &rows {
            assert!(is_leech_vector_sqrt8(a));
            assert_eq!(dot(a, a) % 16, 0);
            for b in &rows {
                assert_eq!(dot(a, b) % 8, 0);
            }
        }
    }

    #[test]
    fn test_minimal_vectors() {
        assert_eq!(short_vectors(1).len(), 0);
        assert_eq!(short_vectors(2).len(), 0);
        assert_eq!(short_vectors(3).len(), 0);
        let minimal = short_vectors(4);
        assert_eq!(Some(minimal.len() as u64), theta_series_coefficient(4));
        // A unimodular lattice is its own dual, so integral products with every basis
        // row put each vector in the span of the basis.
        let rows = leech_basis_sqrt8();
        for x in &minimal {
            assert!(rows.iter().all(|row| dot(x, row) % 8 == 0));
        }
    }

    #[test]
    fn test_construction_a_vector_is_rejected() {
        let mut x = [0; 24];
        x[0] = 2;
        assert!(!is_leech_vector_sqrt8(&x));
    }

    #[test]
    fn test_cvp_returns_multiples_of_basis_rows() {
        let basis = LeechBasis::new();
        for row in &leech_basis_sqrt8() {
            for factor in -4..=4 {
                let result = basis.cvp(&scaled(&row.map(|x| factor * x)));
                assert!(result.distance_squared < 1e-20);
                assert_eq!(result.classification, HoleType::LatticePoint);
            }
        }
    }

    #[test]
    fn test_cvp_deep_hole() {
        // Half of the norm-8 vector 8 e_0 / sqrt(8) is a deep hole.
        let mut x = [0; 24];
        x[0] = 4;
        let result = LeechBasis::new().cvp(&scaled(&x));
        assert!((result.distance_squared - 2.0).abs() < 1e-12);
        assert_eq!(result.classification, HoleType::DeepHole);
    }

    #[test]
    fn test_cvp_beats_every_minimal_neighbor() {
        use rand::{RngExt, SeedableRng};
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(24);
        let basis = LeechBasis::new();
        let minimal = short_vectors(4);
        for _ in 0..20 {
            let target: Point24 = std::array::from_fn(|_| rng.random_range(-3.0..3.0));
            let result = basis.cvp(&target);
            let offset: Point24 = std::array::from_fn(|k| target[k] - result.nearest_point[k]);
            assert!((norm_sq24(&offset) - result.distance_squared).abs() < 1e-9);
            assert!(result.distance_squared <= 2.0 + 1e-9);
            let point = result
                .nearest_point
                .map(|x| (x * 8f64.sqrt()).round() as i64);
            assert!(is_leech_vector_sqrt8(&point));
            for u in &minimal {
                let along: f64 = offset.iter().zip(&scaled(u)).map(|(x, y)| x * y).sum();
                assert!(4.0 - 2.0 * along >= -1e-9);
            }
        }
    }

    #[test]
    fn test_unit_vectors_are_at_distance_one() {
        let basis = LeechBasis::new();
        for i in 0..24 {
            let chunk: Vec<f64> = (0..48).map(|j| ((i * 48 + j) as f64).sin()).collect();
            let result = basis.cvp(&project_signal_chunk(&chunk));
            assert!((result.distance_squared - 1.0).abs() < 1e-9);
            assert_eq!(result.classification, HoleType::ShallowHole);
        }
    }

    #[test]
    #[should_panic(expected = "cvp target outside")]
    fn test_cvp_rejects_nan() {
        let mut target = [0.0; 24];
        target[7] = f64::NAN;
        LeechBasis::new().cvp(&target);
    }

    #[test]
    #[should_panic(expected = "cvp target outside")]
    fn test_cvp_rejects_inexact_range() {
        let mut target = [0.0; 24];
        target[7] = 2.0 * MAX_COORDINATE;
        LeechBasis::new().cvp(&target);
    }

    #[test]
    fn test_membership_over_the_i64_range() {
        assert!(is_leech_vector_sqrt8(&[1 << 60; 24]));
        assert!(is_leech_vector_sqrt8(&[i64::MIN; 24]));
        // Sum 24 (2^63 - 1) = -24 = 0 modulo 8, where the odd class needs 4.
        assert!(!is_leech_vector_sqrt8(&[i64::MAX; 24]));
    }

    #[test]
    fn test_cvp_is_exact_near_the_range_limit() {
        // The row (1, ..., 1, -3) translated by 2^41 (1, ..., 1), in units of 1/sqrt(8).
        let mut x = [(1i64 << 41) + 1; 24];
        x[23] -= 4;
        assert!(is_leech_vector_sqrt8(&x));
        let target = x.map(|v| v as f64 / 8f64.sqrt());
        assert!(
            target
                .iter()
                .all(|v| *v > MAX_COORDINATE / 2.0 && *v <= MAX_COORDINATE)
        );
        let result = LeechBasis::new().cvp(&target);
        assert_eq!(result.classification, HoleType::LatticePoint);
        let found = result
            .nearest_point
            .map(|v| (v * 8f64.sqrt()).round() as i64);
        assert_eq!(found, x);
    }

    #[test]
    #[should_panic(expected = "non-finite norm")]
    fn test_project_signal_rejects_nan() {
        project_signal_chunk(&[1.0, f64::NAN]);
    }

    #[test]
    fn test_cvp_origin() {
        let basis = LeechBasis::new();
        // Origin is a lattice point (zero vector)
        let result = basis.cvp(&[0.0; 24]);
        assert!(
            result.distance_squared < 1e-10,
            "Origin should be a lattice point, dist^2={}",
            result.distance_squared
        );
    }

    #[test]
    fn test_cvp_batch_consistency() {
        let basis = LeechBasis::new();
        let targets = vec![[0.0; 24], [1.0; 24], [0.5; 24]];
        let batch = basis.decode_batch(&targets);
        for (i, t) in targets.iter().enumerate() {
            let single = basis.cvp(t);
            assert!(
                (batch[i].distance_squared - single.distance_squared).abs() < 1e-12,
                "Batch and single CVP should agree for target {}",
                i
            );
        }
    }

    #[test]
    fn test_theta_series_known_values() {
        assert_eq!(theta_series_coefficient(0), Some(1));
        assert_eq!(theta_series_coefficient(2), Some(0));
        assert_eq!(theta_series_coefficient(4), Some(196_560));
        assert_eq!(theta_series_coefficient(6), Some(16_773_120));
        assert_eq!(theta_series_coefficient(8), Some(398_034_000));
    }

    #[test]
    fn test_project_signal_exact_24() {
        let chunk: Vec<f64> = (0..24).map(|i| (i + 1) as f64).collect();
        let point = project_signal_chunk(&chunk);
        // Should be normalized to unit sphere
        let norm = norm_sq24(&point).sqrt();
        assert!(
            (norm - 1.0).abs() < 1e-10,
            "Projected point should be on unit sphere, norm={}",
            norm
        );
    }

    #[test]
    fn test_project_signal_short() {
        let chunk = [1.0, 2.0, 3.0];
        let point = project_signal_chunk(&chunk);
        // Should be zero-padded and normalized
        let norm = norm_sq24(&point).sqrt();
        assert!(
            (norm - 1.0).abs() < 1e-10,
            "Short chunk projection should be normalized, norm={}",
            norm
        );
        // Last elements should be zero (before normalization scale)
        // Actually after normalization they're all scaled, but the
        // zero-padded ones contribute 0/norm = 0
        assert!(point[23].abs() < 1e-10, "Padded element should be ~0");
    }

    #[test]
    fn test_project_signal_long() {
        let chunk: Vec<f64> = (0..48).map(|i| (i + 1) as f64).collect();
        let point = project_signal_chunk(&chunk);
        let norm = norm_sq24(&point).sqrt();
        assert!(
            (norm - 1.0).abs() < 1e-10,
            "Long chunk projection should be normalized"
        );
    }

    #[test]
    fn test_hole_statistics() {
        let results = vec![
            CvpResult {
                nearest_point: [0.0; 24],
                distance_squared: 0.001,
                classification: HoleType::LatticePoint,
            },
            CvpResult {
                nearest_point: [0.0; 24],
                distance_squared: 1.0,
                classification: HoleType::ShallowHole,
            },
            CvpResult {
                nearest_point: [0.0; 24],
                distance_squared: 1.8,
                classification: HoleType::DeepHole,
            },
        ];
        let stats = HoleStatistics::from_results(&results);
        assert_eq!(stats.total, 3);
        assert_eq!(stats.lattice_points, 1);
        assert_eq!(stats.shallow_holes, 1);
        assert_eq!(stats.deep_holes, 1);
        assert!((stats.lattice_fraction() - 1.0 / 3.0).abs() < 1e-10);
    }
}
