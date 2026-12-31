// SPDX-License-Identifier: GPL-2.0-or-later
//! Counts and samples behind registry claims on commutators, zero-divisor products and brackets.

use super::{
    associator::random_unit_vec, cd_associator, cd_basis_mul_sign_iter, cd_multiply, cd_norm_sq,
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

/// For independent uniform unit vectors E|[a,b]|^2 = 4 c / D^2, with c the ordered basis pairs that do not commute.
#[test]
fn test_mean_square_commutator_from_basis_pairs() {
    for dim in [2usize, 4, 8, 16, 32, 64, 128, 256] {
        let noncommuting = (0..dim * dim)
            .filter(|k| {
                let (p, q) = (k / dim, k % dim);
                cd_basis_mul_sign_iter(dim, p, q) != cd_basis_mul_sign_iter(dim, q, p)
            })
            .count();
        assert_eq!(noncommuting, (dim - 1) * (dim - 2), "pairs at {dim}");
    }
    // The same count from the products: two units that do not commute have a commutator of squared norm 4.
    for dim in [2usize, 4, 8, 16, 32] {
        let unit = |i: usize| {
            let mut e = vec![0.0; dim];
            e[i] = 1.0;
            e
        };
        let mut sum = 0.0;
        for (p, q) in (0..dim * dim).map(|k| (k / dim, k % dim)) {
            let (ab, ba) = (
                cd_multiply(&unit(p), &unit(q)),
                cd_multiply(&unit(q), &unit(p)),
            );
            sum += ab
                .iter()
                .zip(&ba)
                .map(|(x, y)| (x - y).powi(2))
                .sum::<f64>();
        }
        assert_eq!(
            sum,
            4.0 * ((dim - 1) * (dim - 2)) as f64,
            "commutators at {dim}"
        );
    }
}

/// The 84 zero divisors e_i + s e_j of the sedenions: norm ratios of their products, and the parts of the graph whose
/// edges have a ratio above 1.
#[test]
fn test_zero_divisor_product_graph_has_fourteen_parts() {
    let mut elements = Vec::new();
    for i in 1..8 {
        for j in (9..16).filter(|j| *j != i + 8) {
            for sign in [1.0, -1.0] {
                let mut x = vec![0.0; 16];
                (x[i], x[j]) = (1.0, sign);
                elements.push(x);
            }
        }
    }
    assert_eq!(elements.len(), 84);
    let mut part: Vec<usize> = (0..84).collect();
    // Unordered pairs by the squared norm of the product over the product of the squared norms: 0, 1, 2.
    let mut pairs = [0usize; 3];
    for i in 0..84 {
        for j in i + 1..84 {
            let square = cd_norm_sq(&cd_multiply(&elements[i], &elements[j])) / 4.0;
            let ratio = [0.0, 1.0, 2.0].iter().position(|value| *value == square);
            pairs[ratio.expect("squared ratio 0, 1 or 2")] += 1;
            if square > 1.0 {
                let (from, to) = (part[j], part[i]);
                part.iter_mut()
                    .filter(|p| **p == from)
                    .for_each(|p| *p = to);
            }
        }
    }
    assert_eq!(pairs, [168, 3150, 168]);
    part.sort_unstable();
    let sizes: Vec<usize> = part.chunk_by(|a, b| a == b).map(<[usize]>::len).collect();
    assert_eq!(sizes, [6; 14]);
}

/// E|A(x,x,y)|^2 / E|A(x,y,z)|^2 for random unit vectors is near D(D-8) / (2(D+2)(D+6)).
#[test]
fn test_alternativity_ratio_of_random_units() {
    let mut rng = ChaCha8Rng::seed_from_u64(7);
    for dim in [8usize, 16, 128] {
        let (mut twice, mut thrice) = (0.0, 0.0);
        for _ in 0..1000 {
            let [x, y, z] = std::array::from_fn(|_| random_unit_vec(dim, &mut rng));
            twice += cd_norm_sq(&cd_associator(&x, &x, &y));
            thrice += cd_norm_sq(&cd_associator(&x, &y, &z));
        }
        let d = dim as f64;
        let expected = d * (d - 8.0) / (2.0 * (d + 2.0) * (d + 6.0));
        let ratio = twice / thrice;
        assert!(
            (ratio - expected).abs() < 0.05 * expected + 1e-12,
            "ratio {ratio}, not {expected} at {dim}"
        );
    }
}

/// The mean of |A(a,b,c)| for random unit vectors rises with D and its coefficient of variation falls.
#[test]
fn test_associator_norm_concentrates() {
    let mut rng = ChaCha8Rng::seed_from_u64(11);
    for (dim, mean, variation) in [(8usize, 1.09, 0.31), (64, 1.40, 0.12), (256, 1.41, 0.064)] {
        let norms: Vec<f64> = (0..1000)
            .map(|_| {
                let [a, b, c] = std::array::from_fn(|_| random_unit_vec(dim, &mut rng));
                cd_norm_sq(&cd_associator(&a, &b, &c)).sqrt()
            })
            .collect();
        let average = norms.iter().sum::<f64>() / 1000.0;
        let variance = norms.iter().map(|x| (x - average).powi(2)).sum::<f64>() / 999.0;
        let spread = variance.sqrt() / average;
        assert!((average - mean).abs() < 0.04, "mean {average} at {dim}");
        assert!(
            (spread / variation - 1.0).abs() < 0.15,
            "variation {spread} at {dim}"
        );
    }
}

/// The mean of |[A, B]| / (|A| |B|) for two associators of random unit vectors, and their mean cosine.
#[test]
fn test_bracket_of_two_associators_nears_two() {
    let mut rng = ChaCha8Rng::seed_from_u64(123);
    let mut last = 0.0;
    // The associator is (ab)c - a(bc) in this order.
    let [a, b, c] = std::array::from_fn(|_| random_unit_vec(16, &mut rng));
    let left = cd_multiply(&cd_multiply(&a, &b), &c);
    let right = cd_multiply(&a, &cd_multiply(&b, &c));
    for (k, value) in cd_associator(&a, &b, &c).iter().enumerate() {
        assert!((value - (left[k] - right[k])).abs() < 1e-12);
    }
    for (dim, low, high) in [(8usize, 1.75, 1.9), (32, 1.9, 1.98), (128, 1.95, 2.0)] {
        let mut associator = || {
            let [a, b, c] = std::array::from_fn(|_| random_unit_vec(dim, &mut rng));
            cd_associator(&a, &b, &c)
        };
        let (mut ratio, mut cosine) = (0.0, 0.0);
        let samples = 200;
        for _ in 0..samples {
            let (a, b) = (associator(), associator());
            let scale = (cd_norm_sq(&a) * cd_norm_sq(&b)).sqrt();
            let (ab, ba) = (cd_multiply(&a, &b), cd_multiply(&b, &a));
            let bracket: f64 = ab.iter().zip(&ba).map(|(x, y)| (x - y).powi(2)).sum();
            ratio += bracket.sqrt() / scale / f64::from(samples);
            let dot: f64 = a.iter().zip(&b).map(|(x, y)| x * y).sum();
            cosine += dot / scale / f64::from(samples);
        }
        assert!(ratio > low && ratio < high, "ratio {ratio} at {dim}");
        assert!(ratio > last, "ratio {ratio} at {dim} after {last}");
        last = ratio;
        assert!(cosine.abs() < 0.1, "cosine {cosine} at {dim}");
    }
}
