// SPDX-License-Identifier: GPL-2.0-or-later
//! Twisted-dyadic multiplication schedules for Cayley-Dickson products.
//!
//! With `e_p e_q = s(p, q) e_(p^q)`, the product is
//! `(a b)_k = sum_p S[k][p] a_p b_(k^p)` with `S[k][p] = s(p, k^p)`. A sign twist
//! `T[k][p] = eps_k delta_p eta_(k^p)` turns the twisted part into a plain XOR
//! (dyadic) convolution of `delta * a` and `eta * b`, which three Walsh-Hadamard
//! transforms evaluate with `dim` general multiplications. Every entry where
//! `S` and `T` disagree is corrected by `-2 T[k][p] a_p b_(k^p)`, one general
//! multiplication each. The count is `dim + #{(k, p) : S[k][p] != T[k][p]}`;
//! multiplications by powers of two (the 1/dim scaling and the factor 2) are
//! excluded, as in Cariow's counts.
//!
//! Cariow's sedenion schedule (`cariow_factorization`) is the case of a row twist
//! alone; letting all three twists vary lowers the correction count. The stored
//! twists give 108 multiplications for 16D (Cariow 2013: 122) and 404 for 32D
//! (four 16D sub-products: 488; the published count of Cariow and Cariowa,
//! "An algorithm for multiplication of trigintaduonions", is 498, and no
//! schedule in cd_kernel reproduces it). The stored counts are the best that
//! `search_twist` found: upper bounds on the minimum, not proved minima. The schedule
//! uses only signs and powers of two, so it is exact over any ring that contains
//! 1/2. Real-coefficient decompositions certified by interval methods reach lower
//! ranks (sedenions at most 90, trigintaduonions at most 352; Vats, Zenodo
//! 10.5281/zenodo.24866755); those are not sign-and-dyadic schedules.

use std::sync::OnceLock;

use super::signs::cd_basis_mul_sign;

/// A sign twist and the correction list it leaves for one dimension.
#[derive(Clone, Debug)]
pub struct TwistedDyadicSchedule {
    dim: usize,
    eps: Vec<f64>,
    delta: Vec<f64>,
    eta: Vec<f64>,
    /// `(k, p, t)`: add `-2 t a_p b_(k^p)` to output `k`.
    corrections: Vec<(usize, usize, f64)>,
}

fn sign_of_bit(mask: u64, i: usize) -> f64 {
    if (mask >> i) & 1 == 1 { -1.0 } else { 1.0 }
}

/// In-place unnormalized Walsh-Hadamard transform; additions only.
// `fwht::wht_inplace` scales by 1/sqrt(dim), which is irrational for odd
// log2(dim); the unnormalized form keeps every intermediate a dyadic-exact sum.
fn fwht(values: &mut [f64]) {
    let n = values.len();
    let mut h = 1;
    while h < n {
        for block in (0..n).step_by(2 * h) {
            for i in block..block + h {
                let (x, y) = (values[i], values[i + h]);
                values[i] = x + y;
                values[i + h] = x - y;
            }
        }
        h *= 2;
    }
}

/// Number of entries where the product sign table differs from the twist.
pub fn twist_mismatch_count(dim: usize, eps_mask: u64, delta_mask: u64, eta_mask: u64) -> usize {
    assert!(
        dim.is_power_of_two() && (2..=64).contains(&dim),
        "dim must be a power of two in 2..=64"
    );
    let mut count = 0;
    for k in 0..dim {
        for p in 0..dim {
            let s = cd_basis_mul_sign(dim, p, k ^ p);
            let t = ((eps_mask >> k) ^ (delta_mask >> p) ^ (eta_mask >> (k ^ p))) & 1;
            if (s < 0) != (t == 1) {
                count += 1;
            }
        }
    }
    count
}

impl TwistedDyadicSchedule {
    /// Builds the schedule of a twist; bit `i` of a mask set means sign -1 at index `i`.
    // The loops read three sign vectors at k, p and k ^ p; an iterator form would
    // hide that XOR coupling.
    #[allow(clippy::needless_range_loop)]
    pub fn from_masks(dim: usize, eps_mask: u64, delta_mask: u64, eta_mask: u64) -> Self {
        assert!(
            dim.is_power_of_two() && (2..=64).contains(&dim),
            "dim must be a power of two in 2..=64"
        );
        let eps: Vec<f64> = (0..dim).map(|i| sign_of_bit(eps_mask, i)).collect();
        let delta: Vec<f64> = (0..dim).map(|i| sign_of_bit(delta_mask, i)).collect();
        let eta: Vec<f64> = (0..dim).map(|i| sign_of_bit(eta_mask, i)).collect();
        let mut corrections = Vec::new();
        for k in 0..dim {
            for p in 0..dim {
                let s = f64::from(cd_basis_mul_sign(dim, p, k ^ p));
                let t = eps[k] * delta[p] * eta[k ^ p];
                if s != t {
                    corrections.push((k, p, t));
                }
            }
        }
        Self {
            dim,
            eps,
            delta,
            eta,
            corrections,
        }
    }

    pub fn dim(&self) -> usize {
        self.dim
    }

    /// General real multiplications per product: the Hadamard diagonal plus corrections.
    pub fn multiplier_count(&self) -> usize {
        self.dim + self.corrections.len()
    }

    /// Writes the Cayley-Dickson product `a b` into `out`.
    pub fn mul_into(&self, a: &[f64], b: &[f64], out: &mut [f64]) {
        let n = self.dim;
        assert!(a.len() == n && b.len() == n && out.len() == n);
        let mut ha: Vec<f64> = (0..n).map(|p| self.delta[p] * a[p]).collect();
        let mut hb: Vec<f64> = (0..n).map(|q| self.eta[q] * b[q]).collect();
        fwht(&mut ha);
        fwht(&mut hb);
        for (x, y) in ha.iter_mut().zip(&hb) {
            *x *= *y;
        }
        fwht(&mut ha);
        let scale = 1.0 / n as f64;
        for ((o, e), h) in out.iter_mut().zip(&self.eps).zip(&ha) {
            *o = e * h * scale;
        }
        for &(k, p, t) in &self.corrections {
            out[k] -= 2.0 * t * a[p] * b[k ^ p];
        }
    }

    pub fn mul(&self, a: &[f64], b: &[f64]) -> Vec<f64> {
        let mut out = vec![0.0; self.dim];
        self.mul_into(a, b, &mut out);
        out
    }
}

/// Stored 16D (sedenions) twist: 92 corrections, 108 multiplications.
pub const SEDENION_TWIST_MASKS: (u64, u64, u64) = (0xf297, 0x11c9, 0x55a1);
/// Stored 32D (trigintaduonions) twist: 372 corrections, 404 multiplications.
pub const TRIGINTADUONION_TWIST_MASKS: (u64, u64, u64) = (0x6529d764, 0xa2847ba3, 0x4b36c843);

/// The dim-16 schedule built from `SEDENION_TWIST_MASKS`.
pub fn sedenion_schedule() -> &'static TwistedDyadicSchedule {
    static S: OnceLock<TwistedDyadicSchedule> = OnceLock::new();
    S.get_or_init(|| {
        let (e, d, h) = SEDENION_TWIST_MASKS;
        TwistedDyadicSchedule::from_masks(16, e, d, h)
    })
}

/// The dim-32 schedule built from `TRIGINTADUONION_TWIST_MASKS`.
pub fn trigintaduonion_schedule() -> &'static TwistedDyadicSchedule {
    static S: OnceLock<TwistedDyadicSchedule> = OnceLock::new();
    S.get_or_init(|| {
        let (e, d, h) = TRIGINTADUONION_TWIST_MASKS;
        TwistedDyadicSchedule::from_masks(32, e, d, h)
    })
}

/// Deterministic local search for a low-mismatch twist.
///
/// Each restart draws `eta` (all ones on the first restart), alternates the
/// optimal `eps` for fixed `delta` and the optimal `delta` for fixed `eps`
/// (each a sign of a row or column sum), then flips single `eta` bits while
/// the mismatch count falls. Returns `(mismatches, eps_mask, delta_mask, eta_mask)`.
/// The result is an upper bound on the minimum, not a certified optimum.
/// Panics unless `restarts >= 1`.
// The loops read the sign table at (k, p) and the twist at k ^ p; an iterator
// form would hide that XOR coupling.
#[allow(clippy::needless_range_loop)]
pub fn search_twist(dim: usize, restarts: usize, seed: u64) -> (usize, u64, u64, u64) {
    assert!(dim.is_power_of_two() && (2..=64).contains(&dim));
    assert!(restarts >= 1, "search_twist needs at least one restart");
    let s: Vec<Vec<i32>> = (0..dim)
        .map(|k| (0..dim).map(|p| cd_basis_mul_sign(dim, p, k ^ p)).collect())
        .collect();
    let mut state = seed | 1;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let to_mask = |v: &[i32]| -> u64 {
        v.iter()
            .enumerate()
            .fold(0u64, |m, (i, &x)| if x < 0 { m | (1 << i) } else { m })
    };
    let mismatch = |eps: &[i32], delta: &[i32], eta: &[i32]| -> usize {
        let mut c = 0;
        for k in 0..dim {
            for p in 0..dim {
                if s[k][p] != eps[k] * delta[p] * eta[k ^ p] {
                    c += 1;
                }
            }
        }
        c
    };
    let alternate = |eta: &[i32], rng: &mut dyn FnMut() -> u64, iters: usize| {
        let mut delta: Vec<i32> = (0..dim).map(|_| if rng() & 1 == 1 { -1 } else { 1 }).collect();
        let mut best: Option<(usize, Vec<i32>, Vec<i32>)> = None;
        for _ in 0..iters {
            let eps: Vec<i32> = (0..dim)
                .map(|k| {
                    let r: i32 = (0..dim).map(|p| s[k][p] * delta[p] * eta[k ^ p]).sum();
                    if r >= 0 { 1 } else { -1 }
                })
                .collect();
            let delta2: Vec<i32> = (0..dim)
                .map(|p| {
                    let c: i32 = (0..dim).map(|k| s[k][p] * eps[k] * eta[k ^ p]).sum();
                    if c >= 0 { 1 } else { -1 }
                })
                .collect();
            let m = mismatch(&eps, &delta2, eta);
            let stalled = delta2 == delta;
            if best.as_ref().is_none_or(|b| m < b.0) {
                best = Some((m, eps, delta2.clone()));
            } else if stalled {
                break;
            }
            delta = delta2;
        }
        best.expect("at least one iteration")
    };
    let mut best = (usize::MAX, 0, 0, 0);
    for r in 0..restarts {
        let mut eta: Vec<i32> = if r == 0 {
            vec![1; dim]
        } else {
            (0..dim).map(|_| if next() & 1 == 1 { -1 } else { 1 }).collect()
        };
        let mut cur = alternate(&eta, &mut next, 60);
        let mut improved = true;
        while improved {
            improved = false;
            for j in 0..dim {
                eta[j] = -eta[j];
                let c = alternate(&eta, &mut next, 20);
                if c.0 < cur.0 {
                    cur = c;
                    improved = true;
                } else {
                    eta[j] = -eta[j];
                }
            }
        }
        if cur.0 < best.0 {
            best = (cur.0, to_mask(&cur.1), to_mask(&cur.2), to_mask(&eta));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cayley_dickson::arith::cd_multiply;
    use rand::{prelude::*, rngs::StdRng};

    // Basis vectors are built by index on purpose.
    #[allow(clippy::needless_range_loop)]
    fn check_basis_pairs(schedule: &TwistedDyadicSchedule) {
        let n = schedule.dim();
        for i in 0..n {
            for j in 0..n {
                let mut a = vec![0.0; n];
                let mut b = vec![0.0; n];
                a[i] = 1.0;
                b[j] = 1.0;
                assert_eq!(schedule.mul(&a, &b), cd_multiply(&a, &b), "e{i} * e{j}");
            }
        }
    }

    /// The product is bilinear, so agreement on every basis pair fixes the map.
    #[test]
    fn sedenion_schedule_matches_cd_product_on_all_basis_pairs() {
        check_basis_pairs(sedenion_schedule());
    }

    #[test]
    fn trigintaduonion_schedule_matches_cd_product_on_all_basis_pairs() {
        check_basis_pairs(trigintaduonion_schedule());
    }

    /// Integer inputs keep every intermediate a dyadic rational far below 2^53.
    #[test]
    fn schedules_exact_on_small_integers() {
        let mut rng = StdRng::seed_from_u64(0x7d);
        for schedule in [sedenion_schedule(), trigintaduonion_schedule()] {
            let n = schedule.dim();
            for _ in 0..128 {
                let a: Vec<f64> = (0..n).map(|_| f64::from(rng.random_range(-8i32..=8))).collect();
                let b: Vec<f64> = (0..n).map(|_| f64::from(rng.random_range(-8i32..=8))).collect();
                assert_eq!(schedule.mul(&a, &b), cd_multiply(&a, &b));
            }
        }
    }

    /// The counts come from the sign table, not from a stored constant.
    #[test]
    fn multiplier_counts_from_the_sign_table() {
        let (e, d, h) = SEDENION_TWIST_MASKS;
        assert_eq!(twist_mismatch_count(16, e, d, h), 92);
        assert_eq!(sedenion_schedule().multiplier_count(), 108);
        let (e, d, h) = TRIGINTADUONION_TWIST_MASKS;
        assert_eq!(twist_mismatch_count(32, e, d, h), 372);
        assert_eq!(trigintaduonion_schedule().multiplier_count(), 404);
    }

    /// Cariow's sedenion schedule is a row twist; under the same model it leaves
    /// 106 corrections (122 multiplications), so the full twist strictly improves it.
    #[test]
    fn row_twist_alone_reproduces_cariow_count() {
        assert_eq!(twist_mismatch_count(16, 0x1, 0, 0), 106);
    }

    /// The deterministic search reaches the stored dim-16 count or better.
    #[test]
    fn search_reaches_stored_sedenion_count() {
        let (m, e, d, h) = search_twist(16, 40, 12345);
        assert!(m <= 92, "search found {m}");
        assert_eq!(twist_mismatch_count(16, e, d, h), m);
    }
}
