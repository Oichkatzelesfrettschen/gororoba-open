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
//! count bounds the general multiplications of applying `L_y`. Forming the top
//! correction as one commutative product lowers the count to `5m - 3`
//! (`shared_correction_products`).

/// Multiplications of the doubling step from dimension `m` to `2m`, beyond its
/// three half products.
pub const fn correction_products(half: usize) -> usize {
    6 * half - 4
}

/// Multiplications of the doubling step from dimension `m` to `2m`, beyond its
/// three half products, when the top correction `b_0 v + v_0 b~ - <b~, v~> e_0` is
/// formed as the commutative product of `(b_0, b~)` and `(v_0, v~)`.
///
/// That product has `b_0 v_0`, `b_i v_i` and `(b_0 + b_i)(v_0 + v_i)` as its
/// general products, `2m - 1` in all in place of `3m - 2`, because
/// `b_0 v_i + v_0 b_i = (b_0 + b_i)(v_0 + v_i) - b_0 v_0 - b_i v_i`. The bottom
/// correction keeps its `3m - 2`.
pub const fn shared_correction_products(half: usize) -> usize {
    5 * half - 3
}

fn count_with(dim: usize, base_dim: usize, base_count: usize, step: fn(usize) -> usize) -> usize {
    assert!(dim.is_power_of_two() && base_dim.is_power_of_two() && base_dim <= dim);
    let mut count = base_count;
    let mut m = base_dim;
    while m < dim {
        count = 3 * count + step(m);
        m *= 2;
    }
    count
}

/// Multiplications of `dim`-dimensional products when the doubling runs down to
/// `base_dim` and a base product costs `base_count`.
pub fn doubling_count(dim: usize, base_dim: usize, base_count: usize) -> usize {
    count_with(dim, base_dim, base_count, correction_products)
}

/// `doubling_count` with `shared_correction_products` at every step.
pub fn shared_doubling_count(dim: usize, base_dim: usize, base_count: usize) -> usize {
    count_with(dim, base_dim, base_count, shared_correction_products)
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

use super::twisted_dyadic::{TwistedDyadicSchedule, TwistedLeftOperator};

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

/// How a doubling step forms the top correction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CorrectionForm {
    /// `b_0 v`, `v_0 b~` and `<b~, v~>` as separate products, `3m - 2` for the top;
    /// with the bottom's `3m - 2` the step's corrections total `6m - 4`.
    Direct,
    /// The top correction as one commutative product, `2m - 1` for the top; with
    /// the bottom's `3m - 2` the step's corrections total `5m - 3`.
    Shared,
}

/// Left multiplication `x -> y x` by one fixed operand through the three-product
/// doubling over a twisted-dyadic base schedule.
///
/// `y = (a, b)` splits down to the base dimension. Each step holds the
/// operators of `a`, `b` and `a + b` and the coefficients of `b` and `a_0` that the
/// corrections multiply, so an applied vector costs the half-dimension applies and
/// the corrections of `correction_products` or `shared_correction_products`.
/// On operands whose intermediates are integers below 2^53 every output equals
/// `cd_multiply(y, x)` under f64 equality.
#[derive(Clone, Debug)]
pub struct GaussLeftOperator<'a> {
    dim: usize,
    kind: Kind<'a>,
}

#[derive(Clone, Debug)]
enum Kind<'a> {
    /// The base operator and its schedule's multiplication count.
    Leaf(TwistedLeftOperator<'a>, usize),
    Node(Box<Node<'a>>),
}

#[derive(Clone, Debug)]
struct Node<'a> {
    form: CorrectionForm,
    a0: f64,
    /// Coordinates of `b`.
    b: Vec<f64>,
    /// `b_0 + b_i` at `i >= 1`; entry 0 is unused.
    c: Vec<f64>,
    /// The operators of `a`, `b` and `a + b`.
    parts: [GaussLeftOperator<'a>; 3],
}

impl<'a> GaussLeftOperator<'a> {
    /// The operator of `y`, whose length is the dimension of `schedule` times a
    /// power of two.
    pub fn new(schedule: &'a TwistedDyadicSchedule, y: &[f64], form: CorrectionForm) -> Self {
        let n = y.len();
        let base = schedule.dim();
        assert!(
            n.is_power_of_two() && n >= base,
            "length must be the schedule dimension times a power of two"
        );
        if n == base {
            return Self {
                dim: n,
                kind: Kind::Leaf(schedule.left_operator(y), schedule.multiplier_count()),
            };
        }
        let m = n / 2;
        let (a, b) = y.split_at(m);
        let sum: Vec<f64> = a.iter().zip(b).map(|(p, q)| p + q).collect();
        let c = b.iter().map(|q| b[0] + q).collect();
        Self {
            dim: n,
            kind: Kind::Node(Box::new(Node {
                form,
                a0: a[0],
                b: b.to_vec(),
                c,
                parts: [
                    Self::new(schedule, a, form),
                    Self::new(schedule, b, form),
                    Self::new(schedule, &sum, form),
                ],
            })),
        }
    }

    pub fn dim(&self) -> usize {
        self.dim
    }

    /// General multiplications of one applied vector, counted as the schedules do:
    /// a zero coefficient of `y` skips nothing.
    pub fn multiplier_count(&self) -> usize {
        match &self.kind {
            Kind::Leaf(_, count) => *count,
            Kind::Node(node) => {
                let m = self.dim / 2;
                let step = match node.form {
                    CorrectionForm::Direct => correction_products(m),
                    CorrectionForm::Shared => shared_correction_products(m),
                };
                3 * node.parts[0].multiplier_count() + step
            }
        }
    }

    /// Length of the scratch slice `apply_lanes_into` needs for `lanes` vectors.
    pub fn scratch_len(&self, lanes: usize) -> usize {
        match &self.kind {
            Kind::Leaf(..) => 0,
            Kind::Node(node) => (5 * (self.dim / 2) + 1) * lanes + node.parts[0].scratch_len(lanes),
        }
    }

    /// Applies the operator to `lanes` vectors stored by coordinate: `xs[q * lanes + j]`
    /// is coordinate `q` of vector `j`, and `out` takes the same layout. `scratch` holds
    /// at least `scratch_len(lanes)` values and carries no state between calls.
    pub fn apply_lanes_into(&self, xs: &[f64], lanes: usize, out: &mut [f64], scratch: &mut [f64]) {
        assert!(lanes > 0 && xs.len() == self.dim * lanes && out.len() == xs.len());
        assert!(
            scratch.len() >= self.scratch_len(lanes),
            "scratch too short"
        );
        match &self.kind {
            Kind::Leaf(op, _) => op.apply_lanes_into(xs, lanes, out),
            Kind::Node(node) => node.apply(self.dim, xs, lanes, out, scratch),
        }
    }
}

impl Node<'_> {
    // Row i of each half vector is read at the same lane l; an iterator form would
    // hide that coupling and the imaginary-part mask at i = 0.
    #[allow(clippy::needless_range_loop)]
    fn apply(&self, dim: usize, xs: &[f64], lanes: usize, out: &mut [f64], scratch: &mut [f64]) {
        let m = dim / 2;
        let rows = m * lanes;
        let (x_u, x_d) = xs.split_at(rows);
        let (v, rest) = scratch.split_at_mut(rows);
        let (diff, rest) = rest.split_at_mut(rows);
        let (p1, rest) = rest.split_at_mut(rows);
        let (p2, rest) = rest.split_at_mut(rows);
        let (p3, rest) = rest.split_at_mut(rows);
        let (r0, rest) = rest.split_at_mut(lanes);
        // v = conj(d) and u - v, rowwise.
        for i in 0..m {
            let r = i * lanes..(i + 1) * lanes;
            for (o, d) in v[r.clone()].iter_mut().zip(&x_d[r]) {
                *o = if i == 0 { *d } else { -*d };
            }
        }
        for ((o, p), q) in diff.iter_mut().zip(x_u).zip(&*v) {
            *o = p - q;
        }
        self.parts[0].apply_lanes_into(x_u, lanes, p1, rest);
        self.parts[1].apply_lanes_into(v, lanes, p2, rest);
        self.parts[2].apply_lanes_into(diff, lanes, p3, rest);
        let (top, bottom) = out.split_at_mut(rows);
        let b0 = self.b[0];
        match self.form {
            CorrectionForm::Direct => {
                for i in 0..m {
                    let bi = if i == 0 { 0.0 } else { self.b[i] };
                    for l in 0..lanes {
                        let k = i * lanes + l;
                        top[k] = p1[k] + p2[k] - 2.0 * b0 * v[k] - 2.0 * v[l] * bi;
                    }
                }
                for i in 1..m {
                    let bi = self.b[i];
                    for l in 0..lanes {
                        top[l] += 2.0 * bi * v[i * lanes + l];
                    }
                }
            }
            CorrectionForm::Shared => {
                for l in 0..lanes {
                    r0[l] = b0 * v[l];
                    top[l] = p1[l] + p2[l] - 2.0 * r0[l];
                }
                for i in 1..m {
                    let (bi, ci) = (self.b[i], self.c[i]);
                    for l in 0..lanes {
                        let k = i * lanes + l;
                        let q = bi * v[k];
                        let s = ci * (v[l] + v[k]);
                        top[k] = p1[k] + p2[k] - 2.0 * (s - r0[l] - q);
                        top[l] += 2.0 * q;
                    }
                }
            }
        }
        for i in 0..m {
            let bi = if i == 0 { 0.0 } else { self.b[i] };
            for l in 0..lanes {
                let k = i * lanes + l;
                let w = p3[k] - p1[k] + p2[k];
                let (cw, cv) = if i == 0 { (w, v[k]) } else { (-w, -v[k]) };
                bottom[k] = cw + 2.0 * self.a0 * cv + 2.0 * x_u[l] * bi;
            }
        }
        for i in 1..m {
            let bi = self.b[i];
            for l in 0..lanes {
                bottom[l] += 2.0 * bi * x_u[i * lanes + l];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cayley_dickson::{
        arith::{cd_multiply, left_mult_operator},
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
                    let y: Vec<f64> = (0..n)
                        .map(|_| f64::from(rng.random_range(-6i32..=6)))
                        .collect();
                    let x: Vec<f64> = (0..n)
                        .map(|_| f64::from(rng.random_range(-6i32..=6)))
                        .collect();
                    assert_eq!(
                        gauss_multiply_with(&y, &x, base_dim, &schoolbook),
                        cd_multiply(&y, &x)
                    );
                }
            }
        }
    }

    /// The product is bilinear, so agreement on every basis pair fixes the map.
    #[test]
    fn doubling_over_the_twisted_schedules_matches_on_all_basis_pairs() {
        let s16 = |y: &[f64], x: &[f64]| sedenion_schedule().mul(y, x);
        let s32 = |y: &[f64], x: &[f64]| trigintaduonion_schedule().mul(y, x);
        for (n, base_dim, base) in [(32usize, 16usize, &s16 as BaseProduct<'_>), (64, 32, &s32)] {
            for i in 0..n {
                for j in 0..n {
                    let mut y = vec![0.0; n];
                    let mut x = vec![0.0; n];
                    y[i] = 1.0;
                    x[j] = 1.0;
                    assert_eq!(
                        gauss_multiply_with(&y, &x, base_dim, base),
                        cd_multiply(&y, &x),
                        "e{i} e{j} at {n}D"
                    );
                }
            }
        }
    }

    fn lane_operators<'a>(
        schedule: &'a TwistedDyadicSchedule,
        y: &[f64],
    ) -> [GaussLeftOperator<'a>; 2] {
        [
            GaussLeftOperator::new(schedule, y, CorrectionForm::Direct),
            GaussLeftOperator::new(schedule, y, CorrectionForm::Shared),
        ]
    }

    /// Lane-major doubling over the stored 16D and 32D schedules and the untwisted
    /// 64D one, at 32D, 64D and 128D: for every basis operand y, applying to the
    /// identity lanes gives the dense matrix of L_y, so equality fixes the product.
    #[test]
    fn lane_major_doubling_equals_cd_multiply_on_every_basis_operand() {
        let untwisted = TwistedDyadicSchedule::from_masks(64, 0, 0, 0);
        let cases: [(&TwistedDyadicSchedule, usize); 5] = [
            (sedenion_schedule(), 32),
            (trigintaduonion_schedule(), 64),
            (trigintaduonion_schedule(), 128),
            (&untwisted, 64),
            (&untwisted, 128),
        ];
        for (schedule, n) in cases {
            let mut identity = vec![0.0; n * n];
            for q in 0..n {
                identity[q * n + q] = 1.0;
            }
            for i in 0..n {
                let mut y = vec![0.0; n];
                y[i] = 1.0;
                for op in lane_operators(schedule, &y) {
                    let mut out = vec![0.0; n * n];
                    let mut scratch = vec![0.0; op.scratch_len(n)];
                    op.apply_lanes_into(&identity, n, &mut out, &mut scratch);
                    assert_eq!(out, left_mult_operator(&y, n), "L_(e{i}) at {n}D");
                }
            }
        }
    }

    /// Integer operands and several lanes at 64D and 128D: every lane equals the product.
    #[test]
    fn lane_major_doubling_exact_on_integer_lanes() {
        let mut rng = StdRng::seed_from_u64(0x1a4d);
        for n in [64usize, 128] {
            let lanes = 7;
            for _ in 0..8 {
                let y: Vec<f64> = (0..n)
                    .map(|_| f64::from(rng.random_range(-6i32..=6)))
                    .collect();
                let vecs: Vec<Vec<f64>> = (0..lanes)
                    .map(|_| {
                        (0..n)
                            .map(|_| f64::from(rng.random_range(-6i32..=6)))
                            .collect()
                    })
                    .collect();
                let mut xs = vec![0.0; n * lanes];
                for (j, v) in vecs.iter().enumerate() {
                    for (q, x) in v.iter().enumerate() {
                        xs[q * lanes + j] = *x;
                    }
                }
                for op in lane_operators(trigintaduonion_schedule(), &y) {
                    let mut out = vec![0.0; n * lanes];
                    let mut scratch = vec![0.0; op.scratch_len(lanes)];
                    op.apply_lanes_into(&xs, lanes, &mut out, &mut scratch);
                    for (j, v) in vecs.iter().enumerate() {
                        let want = cd_multiply(&y, v);
                        for (k, w) in want.iter().enumerate() {
                            assert_eq!(out[k * lanes + j], *w, "lane {j}, row {k}, {n}D");
                        }
                    }
                }
            }
        }
    }

    /// On real operands the lanes agree with the product to rounding.
    #[test]
    fn lane_major_doubling_close_on_random_reals() {
        let mut rng = StdRng::seed_from_u64(0x5ea1);
        let n = 128;
        let lanes = 3;
        let y: Vec<f64> = (0..n).map(|_| rng.random_range(-1.0..1.0)).collect();
        let x: Vec<f64> = (0..n * lanes)
            .map(|_| rng.random_range(-1.0..1.0))
            .collect();
        for op in lane_operators(trigintaduonion_schedule(), &y) {
            let mut out = vec![0.0; n * lanes];
            let mut scratch = vec![0.0; op.scratch_len(lanes)];
            op.apply_lanes_into(&x, lanes, &mut out, &mut scratch);
            for j in 0..lanes {
                let xv: Vec<f64> = (0..n).map(|q| x[q * lanes + j]).collect();
                for (k, w) in cd_multiply(&y, &xv).iter().enumerate() {
                    assert!((out[k * lanes + j] - w).abs() < 1e-12, "lane {j}, row {k}");
                }
            }
        }
    }

    /// The shared top correction takes 5m - 3 products a step: the 32D doubling of
    /// the stored 16D schedule costs 401 against the stored 404 and the direct 416.
    #[test]
    fn shared_correction_brings_the_32d_doubling_under_the_stored_count() {
        assert_eq!(shared_correction_products(16), 77);
        assert_eq!(shared_doubling_count(32, 16, 108), 401);
        assert_eq!(shared_doubling_count(64, 32, 404), 1369);
        let y = vec![1.0; 32];
        let [direct, shared] = lane_operators(sedenion_schedule(), &y);
        assert_eq!(direct.multiplier_count(), 416);
        assert_eq!(shared.multiplier_count(), 401);
        let y = vec![1.0; 128];
        let [direct, shared] = lane_operators(trigintaduonion_schedule(), &y);
        assert_eq!(direct.multiplier_count(), doubling_count(128, 32, 404));
        assert_eq!(
            shared.multiplier_count(),
            shared_doubling_count(128, 32, 404)
        );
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
