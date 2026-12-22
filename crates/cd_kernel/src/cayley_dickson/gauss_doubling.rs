// SPDX-License-Identifier: GPL-2.0-or-later
//! Three-product doubling of the Cayley-Dickson product.
//!
//! With the doubling `(a, b)(c, d) = (a c - conj(d) b, d a + b conj(c))` of
//! `arith::cd_multiply`, two identities hold at every level, because distinct
//! imaginary basis units anticommute and conjugation reverses products:
//!
//! - `w p = -p w + 2 p_0 w + 2 w_0 p~ - 2 <p~, w~> e_0`, where `~` takes the
//!   imaginary part and `<., .>` is the coordinate dot product;
//! - `p conj(w) = conj(p w) + 2 w_0 p~ + 2 <p~, w~> e_0`.
//!
//! Set `u = c` and `v = conj(d)`. The first identity turns `- v b` into
//! `b v` plus corrections, and the second turns `d a + b conj(c)` into
//! `conj(b u - a v)` plus corrections:
//!
//! - top `= a u + b v - 2 b_0 v - 2 v_0 b~ + 2 <b~, v~> e_0`;
//! - bottom `= conj(b u - a v) + 2 a_0 conj(v) + 2 u_0 b~ + 2 <b~, u~> e_0`.
//!
//! With `P1 = a u`, `P2 = b v` and `P3 = (a + b)(u - v)`, `b u - a v = P3 - P1 + P2`
//! (the Gauss step of complex multiplication), so a product of dimension `2m` takes
//! three products of dimension `m` and `6m - 4` correction products, each a
//! coordinate of `y` times a coordinate of `x`. The factors 2 are integers, so the
//! step is exact over any commutative coefficient ring. For a fixed `y` the same
//! count bounds the general multiplications of applying `L_y`.

/// Multiplications of the doubling step from dimension `m` to `2m`, beyond its
/// three half products.
pub const fn correction_products(half: usize) -> usize {
    6 * half - 4
}

/// Multiplications of `dim`-dimensional products when the doubling runs down to
/// `base_dim` and a base product costs `base_count`.
pub fn doubling_count(dim: usize, base_dim: usize, base_count: usize) -> usize {
    assert!(dim.is_power_of_two() && base_dim.is_power_of_two() && base_dim <= dim);
    let mut count = base_count;
    let mut m = base_dim;
    while m < dim {
        count = 3 * count + correction_products(m);
        m *= 2;
    }
    count
}

fn conj(x: &[f64]) -> Vec<f64> {
    let mut r = x.to_vec();
    for v in &mut r[1..] {
        *v = -*v;
    }
    r
}

fn dot_imag(x: &[f64], y: &[f64]) -> f64 {
    x[1..].iter().zip(&y[1..]).map(|(p, q)| p * q).sum()
}

/// A base product `(y, x) -> y x` of one dimension.
pub type BaseProduct<'a> = &'a dyn Fn(&[f64], &[f64]) -> Vec<f64>;

/// The product `y x` through the three-product doubling, calling `base` once the
/// dimension reaches `base_dim`.
pub fn gauss_multiply_with(
    y: &[f64],
    x: &[f64],
    base_dim: usize,
    base: BaseProduct<'_>,
) -> Vec<f64> {
    let n = y.len();
    assert!(n == x.len() && n.is_power_of_two() && base_dim >= 1);
    if n <= base_dim {
        return base(y, x);
    }
    let m = n / 2;
    let (a, b) = y.split_at(m);
    let u = &x[..m];
    let v = conj(&x[m..]);
    let sum: Vec<f64> = a.iter().zip(b).map(|(p, q)| p + q).collect();
    let diff: Vec<f64> = u.iter().zip(&v).map(|(p, q)| p - q).collect();
    let p1 = gauss_multiply_with(a, u, base_dim, base);
    let p2 = gauss_multiply_with(b, &v, base_dim, base);
    let p3 = gauss_multiply_with(&sum, &diff, base_dim, base);
    let mut out = vec![0.0; n];
    let (top, bottom) = out.split_at_mut(m);
    // Coordinate i reads seven half vectors and writes two; an iterator form would
    // hide which ones carry the imaginary-part mask at i = 0.
    #[allow(clippy::needless_range_loop)]
    for i in 0..m {
        let bi = if i == 0 { 0.0 } else { b[i] };
        top[i] = p1[i] + p2[i] - 2.0 * b[0] * v[i] - 2.0 * v[0] * bi;
        let w = p3[i] - p1[i] + p2[i];
        let cw = if i == 0 { w } else { -w };
        let cv = if i == 0 { v[i] } else { -v[i] };
        bottom[i] = cw + 2.0 * a[0] * cv + 2.0 * u[0] * bi;
    }
    top[0] += 2.0 * dot_imag(b, &v);
    bottom[0] += 2.0 * dot_imag(b, u);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cayley_dickson::{
        arith::cd_multiply,
        twisted_dyadic::{sedenion_schedule, trigintaduonion_schedule},
    };
    use rand::{prelude::*, rngs::StdRng};

    fn schoolbook(y: &[f64], x: &[f64]) -> Vec<f64> {
        cd_multiply(y, x)
    }

    /// Integer operands keep every intermediate exact, so equality is exact.
    #[test]
    fn doubling_equals_cd_multiply_on_integers_at_every_base() {
        let mut rng = StdRng::seed_from_u64(0x6a55);
        for n in [2usize, 4, 8, 16, 32, 64] {
            for base_dim in [1usize, 2, 4, 8] {
                if base_dim > n {
                    continue;
                }
                for _ in 0..8 {
                    let y: Vec<f64> = (0..n).map(|_| f64::from(rng.random_range(-6i32..=6))).collect();
                    let x: Vec<f64> = (0..n).map(|_| f64::from(rng.random_range(-6i32..=6))).collect();
                    assert_eq!(gauss_multiply_with(&y, &x, base_dim, &schoolbook), cd_multiply(&y, &x));
                }
            }
        }
    }

    /// The product is bilinear, so agreement on every basis pair fixes the map.
    #[test]
    fn doubling_over_the_twisted_schedules_matches_on_all_basis_pairs() {
        let s16 = |y: &[f64], x: &[f64]| sedenion_schedule().mul(y, x);
        let s32 = |y: &[f64], x: &[f64]| trigintaduonion_schedule().mul(y, x);
        for (n, base_dim, base) in [
            (32usize, 16usize, &s16 as BaseProduct<'_>),
            (64, 32, &s32),
        ] {
            for i in 0..n {
                for j in 0..n {
                    let mut y = vec![0.0; n];
                    let mut x = vec![0.0; n];
                    y[i] = 1.0;
                    x[j] = 1.0;
                    assert_eq!(gauss_multiply_with(&y, &x, base_dim, base), cd_multiply(&y, &x), "e{i} e{j} at {n}D");
                }
            }
        }
    }

    /// Counts from the recurrence: dense 8D base (64) gives 800 at 32D; the stored
    /// 32D schedule (404) gives 1400 at 64D, against 1616 for its four sub-products;
    /// at 32D the stored schedule (404) stays below the doubling of the 16D one (416).
    #[test]
    fn multiplication_counts_of_the_doubling() {
        assert_eq!(doubling_count(32, 8, 64), 800);
        assert_eq!(doubling_count(32, 16, 108), 416);
        assert_eq!(doubling_count(64, 32, 404), 1400);
        assert_eq!(doubling_count(2, 1, 1), 5);
    }
}
