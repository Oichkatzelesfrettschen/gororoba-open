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

/// `fwht` over rows of `lanes` values: row `i` holds coordinate `i` of every lane.
fn fwht_rows(values: &mut [f64], lanes: usize) {
    let n = values.len() / lanes;
    let mut h = 1;
    while h < n {
        for block in (0..n).step_by(2 * h) {
            for i in block..block + h {
                let (lo, hi) = values.split_at_mut((i + h) * lanes);
                let x = &mut lo[i * lanes..(i + 1) * lanes];
                for (p, q) in x.iter_mut().zip(&mut hi[..lanes]) {
                    let (a, b) = (*p, *q);
                    *p = a + b;
                    *q = a - b;
                }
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

    /// Precomputes left multiplication by `y` for repeated application.
    pub fn left_operator(&self, y: &[f64]) -> TwistedLeftOperator<'_> {
        let n = self.dim;
        assert_eq!(
            y.len(),
            n,
            "operand length must equal the schedule dimension"
        );
        // The 1/dim scale is applied after the second transform, as in `mul_into`:
        // scaling the cached transform first underflows a subnormal coefficient
        // that the product with x would bring back into the normal range.
        let mut transformed: Vec<f64> = (0..n).map(|p| self.delta[p] * y[p]).collect();
        fwht(&mut transformed);
        // A correction whose y_p is zero contributes nothing to any x, so a
        // sparse operand applies with fewer multiplications.
        let corrections = self
            .corrections
            .iter()
            .filter(|&&(_, p, _)| y[p] != 0.0)
            .map(|&(k, p, t)| (k, k ^ p, -2.0 * t * y[p]))
            .collect();
        TwistedLeftOperator {
            schedule: self,
            transformed,
            corrections,
        }
    }
}

/// Left multiplication `x -> y x` by one fixed operand through the twisted
/// convolution.
///
/// On finite operands whose intermediates stay dyadic-exact (integers below
/// 2^53 over dim) every output equals `cd_multiply(y, x)` under f64 equality,
/// and on finite operands it equals `mul_into(y, x)` bit for bit except for the
/// sign of a zero. Non-finite operands fall outside this contract.
///
/// The transform of `delta * y` and the correction coefficients `-2 t y_p`
/// are computed once, so each applied vector costs two
/// Walsh-Hadamard transforms (additions only), `dim` general multiplications
/// and one per correction whose `y_p` is nonzero (at most the count
/// `multiplier_count` reports); the twists are sign flips. `apply_into` and
/// `apply_batch_into` allocate nothing.
#[derive(Clone, Debug)]
pub struct TwistedLeftOperator<'a> {
    schedule: &'a TwistedDyadicSchedule,
    transformed: Vec<f64>,
    /// `(k, q, c)`: add `c x_q` to output `k`, with `q = k ^ p` and `c = -2 t y_p`.
    corrections: Vec<(usize, usize, f64)>,
}

impl TwistedLeftOperator<'_> {
    pub fn dim(&self) -> usize {
        self.schedule.dim
    }

    /// Writes `y x` into `out`.
    pub fn apply_into(&self, x: &[f64], out: &mut [f64]) {
        let s = self.schedule;
        assert!(x.len() == s.dim && out.len() == s.dim);
        for ((o, e), v) in out.iter_mut().zip(&s.eta).zip(x) {
            *o = if *e < 0.0 { -*v } else { *v };
        }
        fwht(out);
        for (o, h) in out.iter_mut().zip(&self.transformed) {
            *o *= *h;
        }
        fwht(out);
        let scale = 1.0 / s.dim as f64;
        for (o, e) in out.iter_mut().zip(&s.eps) {
            *o = if *e < 0.0 { -*o } else { *o } * scale;
        }
        for &(k, q, c) in &self.corrections {
            out[k] += c * x[q];
        }
    }

    pub fn apply(&self, x: &[f64]) -> Vec<f64> {
        let mut out = vec![0.0; self.dim()];
        self.apply_into(x, &mut out);
        out
    }

    /// Applies the operator to `lanes` vectors stored by coordinate: `xs[q * lanes + j]`
    /// is coordinate `q` of vector `j`, and `out` takes the same layout.
    ///
    /// Each butterfly, diagonal product and correction is one pass over a contiguous
    /// row of `lanes` values, and every lane receives the operations of `apply_into` in
    /// the same order, so each lane's result equals `apply_into` bit for bit.
    pub fn apply_lanes_into(&self, xs: &[f64], lanes: usize, out: &mut [f64]) {
        let s = self.schedule;
        let n = s.dim;
        assert!(lanes > 0 && xs.len() == n * lanes && out.len() == xs.len());
        for ((orow, xrow), e) in out
            .chunks_exact_mut(lanes)
            .zip(xs.chunks_exact(lanes))
            .zip(&s.eta)
        {
            if *e < 0.0 {
                for (o, v) in orow.iter_mut().zip(xrow) {
                    *o = -*v;
                }
            } else {
                orow.copy_from_slice(xrow);
            }
        }
        fwht_rows(out, lanes);
        for (orow, h) in out.chunks_exact_mut(lanes).zip(&self.transformed) {
            for o in orow {
                *o *= *h;
            }
        }
        fwht_rows(out, lanes);
        let scale = 1.0 / n as f64;
        for (orow, e) in out.chunks_exact_mut(lanes).zip(&s.eps) {
            let signed = if *e < 0.0 { -scale } else { scale };
            for o in orow {
                *o *= signed;
            }
        }
        for &(k, q, c) in &self.corrections {
            let xrow = &xs[q * lanes..(q + 1) * lanes];
            for (o, v) in out[k * lanes..(k + 1) * lanes].iter_mut().zip(xrow) {
                *o += c * v;
            }
        }
    }

    /// The matrix of the operator, row-major in the layout of
    /// `left_mult_operator`: entry (i, j) is `(y e_j)_i`.
    pub fn matrix(&self) -> Vec<f64> {
        let n = self.dim();
        let mut m = vec![0.0; n * n];
        let mut basis = vec![0.0; n];
        let mut col = vec![0.0; n];
        for j in 0..n {
            basis.fill(0.0);
            basis[j] = 1.0;
            self.apply_into(&basis, &mut col);
            for (i, v) in col.iter().enumerate() {
                m[i * n + j] = *v;
            }
        }
        m
    }

    /// Applies the operator to each row of `xs`, a row-major batch of
    /// `dim`-vectors, writing the rows of `out`.
    pub fn apply_batch_into(&self, xs: &[f64], out: &mut [f64]) {
        let n = self.dim();
        assert!(xs.len().is_multiple_of(n) && out.len() == xs.len());
        for (x, o) in xs.chunks_exact(n).zip(out.chunks_exact_mut(n)) {
            self.apply_into(x, o);
        }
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
        let mut delta: Vec<i32> = (0..dim)
            .map(|_| if rng() & 1 == 1 { -1 } else { 1 })
            .collect();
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
            (0..dim)
                .map(|_| if next() & 1 == 1 { -1 } else { 1 })
                .collect()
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
    use crate::cayley_dickson::arith::{cd_multiply, left_mult_operator};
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
                let a: Vec<f64> = (0..n)
                    .map(|_| f64::from(rng.random_range(-8i32..=8)))
                    .collect();
                let b: Vec<f64> = (0..n)
                    .map(|_| f64::from(rng.random_range(-8i32..=8)))
                    .collect();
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

    fn matmul(a: &[f64], b: &[f64], n: usize) -> Vec<f64> {
        let mut c = vec![0.0; n * n];
        for i in 0..n {
            for k in 0..n {
                let aik = a[i * n + k];
                if aik != 0.0 {
                    for j in 0..n {
                        c[i * n + j] += aik * b[k * n + j];
                    }
                }
            }
        }
        c
    }

    fn transpose(a: &[f64], n: usize) -> Vec<f64> {
        let mut t = vec![0.0; n * n];
        for i in 0..n {
            for j in 0..n {
                t[j * n + i] = a[i * n + j];
            }
        }
        t
    }

    fn basis(n: usize, i: usize) -> Vec<f64> {
        let mut v = vec![0.0; n];
        v[i] = 1.0;
        v
    }

    /// The stored 16D and 32D schedules, and the untwisted 64D schedule (all signs
    /// +1, every negative entry of the sign table a correction): any twist gives
    /// the exact product, so the 64D check needs no searched twist.
    fn schedules_16_32_64() -> Vec<TwistedDyadicSchedule> {
        vec![
            sedenion_schedule().clone(),
            trigintaduonion_schedule().clone(),
            TwistedDyadicSchedule::from_masks(64, 0, 0, 0),
        ]
    }

    /// A subnormal coefficient of y survives: the scale follows the second
    /// transform, so the operator agrees with `mul_into` bit for bit where a
    /// cached scaled transform would underflow to zero.
    #[test]
    fn subnormal_operand_matches_mul_bit_for_bit() {
        let schedule = trigintaduonion_schedule();
        let n = schedule.dim();
        let mut y = vec![0.0; n];
        let mut x = vec![0.0; n];
        y[0] = f64::from_bits(1);
        x[0] = 1e300;
        let want = schedule.mul(&y, &x);
        assert!(want[0] > 0.0);
        let op = schedule.left_operator(&y);
        let got = op.apply(&x);
        let mut lanes = vec![0.0; n];
        op.apply_lanes_into(&x, 1, &mut lanes);
        assert_eq!(got[0].to_bits(), want[0].to_bits());
        // Bits agree except for the sign of a zero, which the skipped zero-y_p
        // corrections can leave different.
        for k in 0..n {
            for v in [got[k], lanes[k]] {
                assert!(
                    v.to_bits() == want[k].to_bits() || (v == 0.0 && want[k] == 0.0),
                    "row {k}"
                );
            }
        }
    }

    /// Lane-major application equals `apply_into` bit for bit on every lane, on
    /// random reals, and equals the product on integers.
    #[test]
    fn lane_major_apply_matches_vector_apply_bit_for_bit() {
        let mut rng = StdRng::seed_from_u64(0x1a4e);
        for schedule in schedules_16_32_64() {
            let n = schedule.dim();
            let lanes = 13;
            let y: Vec<f64> = (0..n).map(|_| rng.random_range(-1.0..1.0)).collect();
            let op = schedule.left_operator(&y);
            let vecs: Vec<Vec<f64>> = (0..lanes)
                .map(|_| (0..n).map(|_| rng.random_range(-1.0..1.0)).collect())
                .collect();
            let mut xs = vec![0.0; n * lanes];
            for (j, v) in vecs.iter().enumerate() {
                for (q, x) in v.iter().enumerate() {
                    xs[q * lanes + j] = *x;
                }
            }
            let mut out = vec![0.0; n * lanes];
            op.apply_lanes_into(&xs, lanes, &mut out);
            for (j, v) in vecs.iter().enumerate() {
                let want = op.apply(v);
                for (k, w) in want.iter().enumerate() {
                    assert_eq!(
                        out[k * lanes + j].to_bits(),
                        w.to_bits(),
                        "lane {j}, row {k}, {n}D"
                    );
                }
            }
            let yi: Vec<f64> = (0..n)
                .map(|_| f64::from(rng.random_range(-8i32..=8)))
                .collect();
            let xi: Vec<f64> = (0..n)
                .map(|_| f64::from(rng.random_range(-8i32..=8)))
                .collect();
            let mut out1 = vec![0.0; n];
            schedule
                .left_operator(&yi)
                .apply_lanes_into(&xi, 1, &mut out1);
            assert_eq!(out1, cd_multiply(&yi, &xi));
        }
    }

    /// L_y is linear in y and the map (y, x) -> y x is bilinear, so equality of
    /// the path matrix with the dense L_(e_i) for every basis operand fixes it.
    #[test]
    fn left_operator_equals_dense_left_multiplication_on_every_basis_operand() {
        for schedule in schedules_16_32_64() {
            let n = schedule.dim();
            for i in 0..n {
                let y = basis(n, i);
                let op = schedule.left_operator(&y);
                assert_eq!(op.matrix(), left_mult_operator(&y, n), "L_(e{i}) at {n}D");
            }
        }
    }

    /// Integer operands and a row-major batch: every row equals the product.
    #[test]
    fn left_operator_batch_exact_on_small_integers() {
        let mut rng = StdRng::seed_from_u64(0x5ee);
        for schedule in schedules_16_32_64() {
            let n = schedule.dim();
            for _ in 0..16 {
                let y: Vec<f64> = (0..n)
                    .map(|_| f64::from(rng.random_range(-8i32..=8)))
                    .collect();
                let rows = 8;
                let xs: Vec<f64> = (0..n * rows)
                    .map(|_| f64::from(rng.random_range(-8i32..=8)))
                    .collect();
                let op = schedule.left_operator(&y);
                let mut out = vec![0.0; n * rows];
                op.apply_batch_into(&xs, &mut out);
                for (x, o) in xs.chunks_exact(n).zip(out.chunks_exact(n)) {
                    assert_eq!(o, cd_multiply(&y, x).as_slice());
                }
            }
        }
    }

    /// A5-622 through the path: for imaginary y, L_y^T L_y x = N(y) x + [y, y, x]
    /// with [y, y, x] = (y y) x - y (y x), checked on every basis vector x at
    /// 16D, 32D and 64D for integer y.
    // Entries are compared by index across the Gram matrix and three vectors.
    #[allow(clippy::needless_range_loop)]
    #[test]
    fn gram_identity_of_a5_622_through_the_path() {
        let mut rng = StdRng::seed_from_u64(0x622);
        for schedule in schedules_16_32_64() {
            let n = schedule.dim();
            for _ in 0..3 {
                let mut y: Vec<f64> = (0..n)
                    .map(|_| f64::from(rng.random_range(-4i32..=4)))
                    .collect();
                y[0] = 0.0;
                let norm: f64 = y.iter().map(|v| v * v).sum();
                let l = schedule.left_operator(&y).matrix();
                let gram = matmul(&transpose(&l, n), &l, n);
                let yy = cd_multiply(&y, &y);
                for j in 0..n {
                    let x = basis(n, j);
                    let yyx = cd_multiply(&yy, &x);
                    let y_yx = cd_multiply(&y, &cd_multiply(&y, &x));
                    for i in 0..n {
                        let rhs = norm * x[i] + yyx[i] - y_yx[i];
                        assert_eq!(gram[i * n + j], rhs, "({i}, {j}) at {n}D");
                    }
                }
            }
        }
    }

    /// A5-612 through the path, on the real slice y = sum x_a e_a + t e_26 of the
    /// 32D algebra, a in {1, 3, 4, 5, 6, 7}: with A_a = L_(e_a), J = L_(e_26) and
    /// K_a = -(A_a J + J A_a)/2, L_y^T L_y = (r^2 + t^2) I + 2 t K(x),
    /// K(x)^3 = r^2 K(x) and trace(K_a K_b) = 8 delta_ab, where r^2 = sum x_a^2.
    #[test]
    fn null_slice_identities_of_a5_612_through_the_path() {
        let schedule = trigintaduonion_schedule();
        let n = 32;
        let slice = [1usize, 3, 4, 5, 6, 7];
        let j_mat = schedule.left_operator(&basis(n, 26)).matrix();
        let k_mats: Vec<Vec<f64>> = slice
            .iter()
            .map(|&a| {
                let a_mat = schedule.left_operator(&basis(n, a)).matrix();
                let aj = matmul(&a_mat, &j_mat, n);
                let ja = matmul(&j_mat, &a_mat, n);
                aj.iter().zip(&ja).map(|(u, v)| -(u + v) / 2.0).collect()
            })
            .collect();
        for (ia, ka) in k_mats.iter().enumerate() {
            for (ib, kb) in k_mats.iter().enumerate() {
                let prod = matmul(ka, kb, n);
                let trace: f64 = (0..n).map(|i| prod[i * n + i]).sum();
                assert_eq!(trace, if ia == ib { 8.0 } else { 0.0 }, "trace K_a K_b");
            }
        }
        let mut rng = StdRng::seed_from_u64(0x612);
        for _ in 0..4 {
            let xs: Vec<f64> = slice
                .iter()
                .map(|_| f64::from(rng.random_range(-3i32..=3)))
                .collect();
            let t = f64::from(rng.random_range(-3i32..=3));
            let r2: f64 = xs.iter().map(|v| v * v).sum();
            let mut y = vec![0.0; n];
            for (&a, &x) in slice.iter().zip(&xs) {
                y[a] = x;
            }
            y[26] = t;
            let mut k = vec![0.0; n * n];
            for (km, &x) in k_mats.iter().zip(&xs) {
                for (acc, v) in k.iter_mut().zip(km) {
                    *acc += x * v;
                }
            }
            let l = schedule.left_operator(&y).matrix();
            let gram = matmul(&transpose(&l, n), &l, n);
            for i in 0..n {
                for jj in 0..n {
                    let id = if i == jj { r2 + t * t } else { 0.0 };
                    assert_eq!(
                        gram[i * n + jj],
                        id + 2.0 * t * k[i * n + jj],
                        "Gram ({i}, {jj})"
                    );
                }
            }
            let k3 = matmul(&matmul(&k, &k, n), &k, n);
            for (lhs, kv) in k3.iter().zip(&k) {
                assert_eq!(*lhs, r2 * kv, "K^3 = r^2 K");
            }
        }
    }
}
