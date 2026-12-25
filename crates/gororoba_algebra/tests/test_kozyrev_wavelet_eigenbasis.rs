// SPDX-License-Identifier: GPL-2.0-or-later
//! Kozyrev wavelets supported in `Z_p` under the Vladimirov operator of the ball `Z / p^N Z`.
//!
//! S. V. Kozyrev, "Wavelet analysis as a p-adic spectral analysis", arXiv:math-ph/0012019,
//! Theorem 2: `psi(x) = p^{-gamma/2} chi(p^{gamma-1} j x) Omega(|p^gamma x - n|_p)` with
//! `1 <= j < p` has eigenvalue `p^{alpha (1 - gamma)}`. At `gamma = 1 - level` the support is
//! a coset `a + p^{level-1} Z_p` and the character is `exp(2 pi i j x / p^level)`. The constant
//! `p^{-gamma/2}` is left out, so every value is a root of unity or zero and the arithmetic is
//! exact in `Z[zeta]`, `zeta = exp(2 pi i / p^N)`.

use gororoba_algebra::{Rational, VladimirovBall};

/// `(p, N, alpha)`.
const BALLS: [(usize, u32, u32); 7] = [
    (2, 4, 1),
    (2, 4, 2),
    (2, 3, 3),
    (3, 3, 1),
    (3, 2, 2),
    (5, 2, 1),
    (7, 1, 2),
];

/// Values on the residues `0..p^N`: `Some(e)` is `zeta^e`, `None` is zero.
type Phases = Vec<Option<usize>>;

/// Wavelets of one level, by coset `a < p^{level-1}` and frequency `1 <= j < p`.
fn wavelets(p: usize, depth: u32, level: u32) -> Vec<Phases> {
    let size = p.pow(depth);
    let coset = p.pow(level - 1);
    let period = coset * p;
    let mut functions = Vec::new();
    for a in 0..coset {
        for j in 1..p {
            functions.push(
                (0..size)
                    .map(|x| (x % coset == a).then(|| (j * x) % period * (size / period)))
                    .collect(),
            );
        }
    }
    functions
}

/// Whether `sum_e c[e] zeta^e = 0`. The minimal polynomial of `zeta` is
/// `sum_{s < p} X^{s p^{N-1}}`, so the sum vanishes exactly when `c` has period `p^{N-1}`.
fn vanishes(p: usize, c: &[i128]) -> bool {
    let stride = c.len() / p;
    (stride..c.len()).all(|e| c[e] == c[e - stride])
}

/// Whether `L f = lambda f`, with `L` applied to the integer coefficient of each power of
/// `zeta`.
fn has_eigenvalue(ball: &VladimirovBall, p: usize, f: &Phases, lambda: i128) -> bool {
    let parts: Vec<(Vec<i128>, Vec<i128>)> = (0..f.len())
        .map(|e| {
            let part: Vec<i128> = f.iter().map(|v| i128::from(*v == Some(e))).collect();
            let image = ball.apply(&part).unwrap();
            (part, image)
        })
        .collect();
    (0..f.len()).all(|x| {
        let residual: Vec<i128> = parts
            .iter()
            .map(|(part, image)| image[x] - lambda * part[x])
            .collect();
        vanishes(p, &residual)
    })
}

/// Coefficients of `sum_x f(x) conj(g(x))` in powers of `zeta`.
fn inner_product(f: &Phases, g: &Phases) -> Vec<i128> {
    let size = f.len();
    let mut c = vec![0i128; size];
    for (u, v) in f.iter().zip(g) {
        if let (Some(u), Some(v)) = (u, v) {
            c[(u + size - v) % size] += 1;
        }
    }
    c
}

#[test]
fn test_operator_matches_the_kernel_entry_by_entry() {
    for (p, depth, alpha) in BALLS {
        let ball = VladimirovBall::try_new(p as u64, depth, alpha).unwrap();
        let size = p.pow(depth);
        // |x - y|_p^{-(1 + alpha)}, from the largest power of p that divides x - y.
        let weight = |x: usize, y: usize| -> i128 {
            let k = (0..depth)
                .rev()
                .find(|&k| x.abs_diff(y).is_multiple_of(p.pow(k)))
                .unwrap();
            (p as i128).pow(k * (1 + alpha))
        };
        // Column y of the kernel matrix is the image of the point mass at y.
        let column = |y: usize| -> Vec<i128> {
            (0..size)
                .map(|x| {
                    if x == y {
                        (0..size).filter(|&z| z != x).map(|z| weight(x, z)).sum()
                    } else {
                        -weight(x, y)
                    }
                })
                .collect()
        };
        // Distinct values of both signs, so the image also tests linearity.
        let signed: Vec<i128> = (0..size).map(|x| 3 * x as i128 - size as i128).collect();
        let mut combination = vec![0i128; size];
        for (y, &value) in signed.iter().enumerate() {
            let expected = column(y);
            for (sum, entry) in combination.iter_mut().zip(&expected) {
                *sum += value * entry;
            }
            let point: Vec<i128> = (0..size).map(|x| i128::from(x == y)).collect();
            assert_eq!(
                ball.apply(&point).unwrap(),
                expected,
                "p={p} N={depth} y={y}"
            );
        }
        assert_eq!(ball.apply(&signed).unwrap(), combination, "p={p} N={depth}");
        assert_eq!(ball.apply(&vec![1; size]).unwrap(), vec![0; size]);
    }
}

#[test]
fn test_wavelets_are_eigenfunctions_with_the_published_eigenvalue() {
    for (p, depth, alpha) in BALLS {
        let ball = VladimirovBall::try_new(p as u64, depth, alpha).unwrap();
        for level in 1..=depth {
            let lambda = ball.eigenvalue(level).unwrap();
            for f in wavelets(p, depth, level) {
                assert!(
                    has_eigenvalue(&ball, p, &f, lambda),
                    "p={p} N={depth} alpha={alpha} level={level}"
                );
            }
            // p^{alpha (1 - gamma)} at gamma = 1 - level.
            let published = (p as i64).pow(alpha * level);
            assert_eq!(
                ball.continuum_eigenvalue(level).unwrap(),
                Rational::from_int(published)
            );
            // c (lambda / p^N + t) = published, with c = (q - 1) / (1 - 1 / (p q)),
            // t = (1 - 1 / p) / (q - 1) and q = p^alpha, cleared of denominators.
            let (p, q) = (p as i128, (p as i128).pow(alpha));
            let unit = p.pow(depth - 1);
            assert_eq!(lambda % unit, 0);
            assert_eq!(
                q * (lambda / unit * (q - 1) + p - 1),
                (p * q - 1) * i128::from(published)
            );
        }
    }
}

#[test]
fn test_wavelets_and_the_constant_are_an_orthogonal_basis() {
    for (p, depth, _) in BALLS {
        let size = p.pow(depth);
        let mut basis: Vec<(Phases, i128)> = vec![(vec![Some(0); size], size as i128)];
        for level in 1..=depth {
            let support = p.pow(depth - level + 1) as i128;
            basis.extend(wavelets(p, depth, level).into_iter().map(|f| (f, support)));
        }
        // Orthogonal nonzero functions are independent, so p^N of them span the ball.
        assert_eq!(basis.len(), size);
        for (i, (f, norm)) in basis.iter().enumerate() {
            for (k, (g, _)) in basis.iter().enumerate() {
                let mut c = inner_product(f, g);
                if i == k {
                    c[0] -= norm;
                }
                assert!(vanishes(p, &c), "p={p} N={depth} pair=({i}, {k})");
            }
        }
    }
}

#[test]
fn test_wrong_support_and_wrong_level_are_rejected() {
    for (p, depth, alpha) in BALLS {
        let ball = VladimirovBall::try_new(p as u64, depth, alpha).unwrap();
        let spectrum: Vec<i128> = std::iter::once(0)
            .chain((1..=depth).map(|level| ball.eigenvalue(level).unwrap()))
            .collect();
        for level in 1..=depth {
            let period = p.pow(level);
            for f in wavelets(p, depth, level) {
                for (other, &lambda) in spectrum.iter().enumerate() {
                    assert_eq!(
                        has_eigenvalue(&ball, p, &f, lambda),
                        other == level as usize
                    );
                }
                // The same character on a coset of p^level, one digit finer than Theorem 2.
                let first = f.iter().position(Option::is_some).unwrap();
                let cut: Phases = f
                    .iter()
                    .enumerate()
                    .map(|(x, v)| v.filter(|_| x % period == first % period))
                    .collect();
                assert!(spectrum.iter().all(|&l| !has_eigenvalue(&ball, p, &cut, l)));
            }
        }
    }
}
