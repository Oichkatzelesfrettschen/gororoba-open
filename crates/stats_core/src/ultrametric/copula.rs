// SPDX-License-Identifier: MIT
//! Nulls that keep each column and part of the dependence between columns.
//!
//! Shuffled columns are independent, so a test against them rejects any dependence. Both nulls here draw normal scores and
//! give each column its own values back by rank, so every marginal distribution is exact.
//!
//! - Without a bandwidth the scores are normal with the correlations of the data (Gaussian copula). A dependence that the
//!   pair correlations do not carry, such as y = |x|, is lost.
//! - With a bandwidth h the scores of the data are blurred: (z + h e) / sqrt(1 + h^2), where e is normal with the
//!   correlations of the data. Structure wider than h stays in the null and structure narrower than h is lost. So the test
//!   rejects narrow groups and also a thin smooth curve, and it seldom sees a hierarchy whose groups overlap.

use super::baire::matrix_free_fraction;
use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use rand_distr::StandardNormal;
use statrs::distribution::{ContinuousCDF, Normal};

/// Null fitted to one table.
pub struct CopulaNull {
    n: usize,
    d: usize,
    /// Values of each column in ascending order, column-major.
    sorted: Vec<f64>,
    /// Normal scores of the data, column-major.
    scores: Vec<f64>,
    /// Lower Cholesky factor of the correlations of the scores, row-major.
    factor: Vec<f64>,
    bandwidth: Option<f64>,
}

/// Ultrametric fraction of a table against one null.
#[derive(Debug, Clone, Copy)]
pub struct NullComparison {
    pub fraction: f64,
    pub null_mean: f64,
    pub null_std: f64,
    /// One-sided: share of nulls that reach the fraction.
    pub p_value: f64,
}

/// Normal-reference bandwidth of a product kernel in units of the standard deviation (Silverman 1986, section 4.3).
pub fn reference_bandwidth(n: usize, d: usize) -> f64 {
    let d = d as f64;
    (4.0 / ((d + 2.0) * n as f64)).powf(1.0 / (d + 4.0))
}

impl CopulaNull {
    /// `cols` is column-major with `n` rows and `d` columns of finite values.
    pub fn new(cols: &[f64], n: usize, d: usize, bandwidth: Option<f64>) -> Self {
        assert!(n >= 3 && d >= 1 && cols.len() == n * d, "a table of n by d");
        assert!(cols.iter().all(|v| v.is_finite()), "finite values");
        assert!(bandwidth.is_none_or(|h| h > 0.0), "a positive bandwidth");
        let normal = Normal::standard();
        let mut sorted = Vec::with_capacity(n * d);
        let mut scores = vec![0.0; n * d];
        for (c, col) in cols.chunks_exact(n).enumerate() {
            let mut order: Vec<usize> = (0..n).collect();
            order.sort_by(|&a, &b| col[a].total_cmp(&col[b]));
            // Equal values share the score of their mean rank, so their order in the table adds no dependence.
            let mut first = 0;
            while first < n {
                let mut end = first + 1;
                while end < n && col[order[end]] == col[order[first]] {
                    end += 1;
                }
                let rank = (first + end) as f64 / 2.0;
                let score = normal.inverse_cdf(rank / n as f64);
                for &row in &order[first..end] {
                    scores[c * n + row] = score;
                }
                first = end;
            }
            sorted.extend(order.iter().map(|&row| col[row]));
            let column = &mut scores[c * n..(c + 1) * n];
            // Shared scores can leave a mean other than zero.
            let mean = column.iter().sum::<f64>() / n as f64;
            column.iter_mut().for_each(|z| *z -= mean);
            let scale = (column.iter().map(|z| z * z).sum::<f64>() / n as f64).sqrt();
            if scale > 0.0 {
                column.iter_mut().for_each(|z| *z /= scale);
            }
        }
        let factor = correlation_factor(&scores, n, d);
        Self {
            n,
            d,
            sorted,
            scores,
            factor,
            bandwidth,
        }
    }

    /// Draw one table, column-major.
    pub fn sample(&self, rng: &mut ChaCha8Rng) -> Vec<f64> {
        let (n, d) = (self.n, self.d);
        let mut out = vec![0.0; n * d];
        let mut noise = vec![0.0_f64; d];
        let mut rows: Vec<usize> = (0..n).collect();
        rows.shuffle(rng);
        for (row, &source) in rows.iter().enumerate() {
            noise
                .iter_mut()
                .for_each(|e| *e = rng.sample(StandardNormal));
            for c in 0..d {
                let e: f64 = (0..=c).map(|k| self.factor[c * d + k] * noise[k]).sum();
                // The common scale leaves the ranks as they are.
                out[c * n + row] = match self.bandwidth {
                    Some(h) => self.scores[c * n + source] + h * e,
                    None => e,
                };
            }
        }
        let mut order: Vec<usize> = (0..n).collect();
        for (col, sorted) in out.chunks_exact_mut(n).zip(self.sorted.chunks_exact(n)) {
            order.sort_by(|&a, &b| col[a].total_cmp(&col[b]));
            for (&row, &value) in order.iter().zip(sorted) {
                col[row] = value;
            }
        }
        out
    }
}

fn correlation_factor(scores: &[f64], n: usize, d: usize) -> Vec<f64> {
    let column = |c: usize| &scores[c * n..(c + 1) * n];
    let mut factor = vec![0.0; d * d];
    for i in 0..d {
        for j in 0..=i {
            // One on the diagonal, or zero for a constant column.
            let target = column(i)
                .iter()
                .zip(column(j))
                .map(|(a, b)| a * b)
                .sum::<f64>()
                / n as f64;
            let rest: f64 = (0..j).map(|k| factor[i * d + k] * factor[j * d + k]).sum();
            factor[i * d + j] = if i == j {
                (target - rest).max(0.0).sqrt()
            } else if factor[j * d + j] > 1e-9 {
                (target - rest) / factor[j * d + j]
            } else {
                0.0
            };
        }
    }
    factor
}

/// Compare the ultrametric fraction of a table with tables that `draw` returns. All fractions read one sample of triples.
pub fn compare_with_null(
    cols: &[f64],
    (n, d): (usize, usize),
    n_triples: usize,
    n_permutations: usize,
    seed: u64,
    mut draw: impl FnMut(&mut ChaCha8Rng) -> Vec<f64>,
) -> NullComparison {
    assert!(
        n_triples > 0 && n_permutations > 0,
        "triples and permutations"
    );
    assert!(n >= 3 && cols.len() == n * d, "a table of n by d");
    let fraction = matrix_free_fraction(cols, n, d, n_triples, seed, 0.05);
    let mut rng = ChaCha8Rng::seed_from_u64(seed.wrapping_add(6_000_000));
    let nulls: Vec<f64> = (0..n_permutations)
        .map(|_| matrix_free_fraction(&draw(&mut rng), n, d, n_triples, seed, 0.05))
        .collect();
    let null_mean = nulls.iter().sum::<f64>() / n_permutations as f64;
    let variance =
        nulls.iter().map(|f| (f - null_mean).powi(2)).sum::<f64>() / n_permutations as f64;
    let reached = nulls.iter().filter(|&&f| f >= fraction).count();
    NullComparison {
        fraction,
        null_mean,
        null_std: variance.sqrt(),
        p_value: (reached as f64 + 1.0) / (n_permutations as f64 + 1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = 400;

    fn normal(rng: &mut ChaCha8Rng) -> f64 {
        rng.sample(StandardNormal)
    }

    fn table(seed: u64, mut row: impl FnMut(&mut ChaCha8Rng) -> [f64; 2]) -> Vec<f64> {
        let mut rng = ChaCha8Rng::seed_from_u64(70_000 + seed);
        let rows: Vec<[f64; 2]> = (0..N).map(|_| row(&mut rng)).collect();
        let mut cols: Vec<f64> = (0..2)
            .flat_map(|c| rows.iter().map(move |r| r[c]))
            .collect();
        for col in cols.chunks_exact_mut(N) {
            let low = col.iter().copied().fold(f64::INFINITY, f64::min);
            let high = col.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            col.iter_mut().for_each(|v| *v = (*v - low) / (high - low));
        }
        cols
    }

    /// Tables of 60 with a p-value at or below 0.05 under shuffled columns, the copula and the blurred scores.
    fn rejected(name: &str, make: impl Fn(u64) -> Vec<f64>) -> [usize; 3] {
        let mut count = [0; 3];
        for seed in 0..60 {
            let cols = make(seed);
            let copula = CopulaNull::new(&cols, N, 2, None);
            let blurred = CopulaNull::new(&cols, N, 2, Some(0.25 * reference_bandwidth(N, 2)));
            let p = |draw: &mut dyn FnMut(&mut ChaCha8Rng) -> Vec<f64>| {
                compare_with_null(&cols, (N, 2), 20_000, 19, seed, draw).p_value
            };
            let all = [
                p(&mut |rng| {
                    let mut out = cols.clone();
                    out.chunks_exact_mut(N).for_each(|col| col.shuffle(rng));
                    out
                }),
                p(&mut |rng| copula.sample(rng)),
                p(&mut |rng| blurred.sample(rng)),
            ];
            for (c, p) in count.iter_mut().zip(all) {
                *c += usize::from(p <= 0.05);
            }
        }
        println!("{name}: shuffled, copula, blurred reject {count:?} of 60");
        count
    }

    #[test]
    fn a_sample_keeps_every_column() {
        let cols = table(1, |rng| [normal(rng).round(), normal(rng)]);
        for bandwidth in [None, Some(0.3)] {
            let null = CopulaNull::new(&cols, N, 2, bandwidth);
            let sample = null.sample(&mut ChaCha8Rng::seed_from_u64(5));
            assert_ne!(sample, cols);
            for (a, b) in cols.chunks_exact(N).zip(sample.chunks_exact(N)) {
                let sorted = |col: &[f64]| {
                    let mut v = col.to_vec();
                    v.sort_by(f64::total_cmp);
                    v
                };
                assert_eq!(sorted(a), sorted(b));
            }
        }
    }

    #[test]
    fn tied_scores_are_centered() {
        // Nine zeros in ten leave the scores of the ranks a mean of about 0.05.
        let cols = table(2, |rng| [0, 1].map(|_| f64::from(rng.random_bool(0.1))));
        let null = CopulaNull::new(&cols, N, 2, None);
        for scores in null.scores.chunks_exact(N) {
            assert!(scores.iter().sum::<f64>().abs() / (N as f64) < 1e-12);
        }
        let constant = CopulaNull::new(&[vec![1.0; N], cols[..N].to_vec()].concat(), N, 2, None);
        assert_eq!(constant.factor[..3], [0.0; 3]);
        assert!((constant.factor[3] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn the_blur_rejects_a_thin_ring_and_keeps_an_overlapping_hierarchy() {
        let [_, _, blurred] = rejected("ring", |seed| {
            table(seed, |rng| {
                let (sine, cosine) = rng.random_range(0.0..std::f64::consts::TAU).sin_cos();
                [cosine + 0.01 * normal(rng), sine + 0.01 * normal(rng)]
            })
        });
        assert!(blurred >= 50);
        // Two groups of two groups that overlap.
        let [shuffled, copula, blurred] = rejected("overlapping hierarchy", |seed| {
            table(seed, |rng| {
                let sign = |rng: &mut ChaCha8Rng| if rng.random_bool(0.5) { 1.0 } else { -1.0 };
                let (outer, inner) = (sign(rng), 0.5 * sign(rng));
                [
                    outer + inner + 0.5 * normal(rng),
                    outer - inner + 0.5 * normal(rng),
                ]
            })
        });
        // The copula is rejected too, so the correlation of the columns does not explain the excess.
        assert!(shuffled >= 50 && copula >= 50 && blurred <= 20);
    }

    #[test]
    fn independent_columns_hold_every_level() {
        let count = rejected("independent", |seed| {
            table(seed, |rng| [normal(rng), normal(rng)])
        });
        assert!(count.iter().all(|&c| c <= 9));
    }

    #[test]
    fn correlated_columns_hold_the_copula_and_the_blur() {
        let [_, copula, blurred] = rejected("correlated", |seed| {
            table(seed, |rng| {
                let x = normal(rng);
                [x, 0.8 * x + 0.6 * normal(rng)]
            })
        });
        assert!(copula <= 9 && blurred <= 9);
        // A correlation lowers the fraction, which the one-sided test passes over, so the draws are read as well.
        let cols = table(3, |rng| {
            let x = normal(rng);
            [x, 0.8 * x + 0.6 * normal(rng)]
        });
        let correlation = |cols: &[f64]| {
            let null = CopulaNull::new(cols, N, 2, None);
            null.factor[2]
        };
        let expected = correlation(&cols);
        assert!((expected - 0.8).abs() < 0.06, "{expected}");
        for bandwidth in [None, Some(0.25 * reference_bandwidth(N, 2))] {
            let null = CopulaNull::new(&cols, N, 2, bandwidth);
            let mut rng = ChaCha8Rng::seed_from_u64(6);
            let mean = (0..50)
                .map(|_| correlation(&null.sample(&mut rng)))
                .sum::<f64>()
                / 50.0;
            assert!((mean - expected).abs() < 0.02, "{mean} for {expected}");
        }
    }

    #[test]
    fn a_curved_dependence_holds_the_blur_alone() {
        let [shuffled, copula, blurred] = rejected("y = |x| + e", |seed| {
            table(seed, |rng| {
                let x = normal(rng);
                [x, x.abs() + 0.5 * normal(rng)]
            })
        });
        assert!(shuffled >= 50 && copula >= 50 && blurred <= 9);
    }

    #[test]
    fn nested_groups_are_seen_by_every_null() {
        let count = rejected("nested groups", |seed| {
            let mut place = ChaCha8Rng::seed_from_u64(80_000 + seed);
            let mut centers = Vec::new();
            for _ in 0..4 {
                let a = [normal(&mut place), normal(&mut place)];
                centers.extend([(); 4].map(|()| a.map(|v| v + 0.2 * normal(&mut place))));
            }
            table(seed, |rng| {
                centers[rng.random_range(0..16)].map(|v| v + 0.04 * normal(rng))
            })
        });
        assert!(count.iter().all(|&c| c >= 50));
    }
}
