// SPDX-License-Identifier: MIT
//! Synthetic identifiability experiment compiler; not physical evidence.
//! The positron map below is synthetic: its forms are chosen for the test and fitted to no data.
//!
//! For a target signature `t` and a nuisance design matrix `N`, the residual
//! `r = (I - P_N) t` is the part of `t` no nuisance combination reproduces.
//! `P_N` is built from the SVD pseudo-inverse of `N`, with singular values
//! below `f64::EPSILON * max(rows, cols) * sigma_max` truncated, so
//! rank-deficient nuisance families give a well-defined projector. Unpivoted
//! QR returns a wrong projector on such matrices.
//!
//! Usage: `identifiability-compiler`

use nalgebra::{DMatrix, DVector};

/// Diagnostics of a target against a nuisance family.
#[derive(Debug, Clone, Copy)]
pub struct Diagnostics {
    pub identifiable_fraction: f64,
    pub principal_angle_deg: f64,
    pub efficient_fisher_info: f64,
}

/// Residual of `target` after least-squares projection onto the column span
/// of `nuisance`, computed through the truncated SVD pseudo-inverse.
pub fn orth_residual(target: &DVector<f64>, nuisance: &DMatrix<f64>) -> DVector<f64> {
    let machine = f64::EPSILON * nuisance.nrows().max(nuisance.ncols()) as f64;
    orth_residual_with_cutoff(target, nuisance, machine)
}

/// Residual after projection with singular values below
/// `relative_cutoff * sigma_max` truncated.
pub fn orth_residual_with_cutoff(
    target: &DVector<f64>,
    nuisance: &DMatrix<f64>,
    relative_cutoff: f64,
) -> DVector<f64> {
    let svd = nuisance.clone().svd(true, true);
    let cutoff = relative_cutoff * svd.singular_values.max();
    let coef = svd
        .solve(target, cutoff)
        .expect("SVD computed with both singular-vector factors");
    target - nuisance * coef
}

/// Relative residual `|r| / |t|` of `target` after projection onto the left
/// singular vectors of `nuisance` whose singular value exceeds
/// `relative_cutoff` times the largest, and the singular values relative to
/// the largest in descending order. Each nonzero column is first divided by
/// its Euclidean norm, so the rank decision does not depend on the unit of a
/// column. A second projection removes the component the first leaves
/// through round-off.
pub fn scaled_rank_residual(
    target: &DVector<f64>,
    nuisance: &DMatrix<f64>,
    relative_cutoff: f64,
) -> (f64, Vec<f64>) {
    let mut n = nuisance.clone();
    for mut col in n.column_iter_mut() {
        let norm = col.norm();
        if norm > 0.0 {
            col /= norm;
        }
    }
    let svd = n.svd(true, true);
    let u = svd
        .u
        .expect("SVD computed with both singular-vector factors");
    let sv = &svd.singular_values;
    let largest = sv.max();
    let keep: Vec<usize> = (0..sv.len())
        .filter(|&k| sv[k] > relative_cutoff * largest)
        .collect();
    let ur = u.select_columns(keep.iter());
    let mut r = target - &ur * ur.tr_mul(target);
    let again = ur.tr_mul(&r);
    r -= &ur * again;
    let mut relative: Vec<f64> = sv.iter().map(|s| s / largest).collect();
    relative.sort_by(|a, b| b.total_cmp(a));
    (r.norm() / target.norm(), relative)
}

/// Identifiable fraction `|r| / |t|` for a given relative singular-value cutoff.
pub fn fraction_with_cutoff(
    target: &DVector<f64>,
    nuisance: &DMatrix<f64>,
    relative_cutoff: f64,
) -> f64 {
    orth_residual_with_cutoff(target, nuisance, relative_cutoff).norm() / target.norm()
}

/// Identifiable fraction `|r| / |t|`, its principal angle, and the efficient
/// Fisher information `r.r / sigma^2`.
pub fn diagnostics(target: &DVector<f64>, nuisance: &DMatrix<f64>, sigma: f64) -> Diagnostics {
    let r = orth_residual(target, nuisance);
    let frac = r.norm() / target.norm();
    Diagnostics {
        identifiable_fraction: frac,
        principal_angle_deg: frac.clamp(0.0, 1.0).asin().to_degrees(),
        efficient_fisher_info: r.dot(&r) / (sigma * sigma),
    }
}

fn columns(cols: &[Vec<f64>]) -> DMatrix<f64> {
    DMatrix::from_fn(cols[0].len(), cols.len(), |i, j| cols[j][i])
}

/// Commutator design: target `q*a*b` against the declared nuisance family.
pub fn commutator_problem() -> (DVector<f64>, DMatrix<f64>) {
    let levels = [-1.0, -0.5, 0.5, 1.0];
    let (mut a, mut b, mut q, mut k) = (vec![], vec![], vec![], vec![]);
    for &ai in &levels {
        for &bi in &levels {
            for &qi in &[-1.0, 1.0] {
                for &ki in &[-1.0, 0.0, 1.0] {
                    a.push(ai);
                    b.push(bi);
                    q.push(qi);
                    k.push(ki);
                }
            }
        }
    }
    let f = |g: &dyn Fn(usize) -> f64| (0..a.len()).map(g).collect::<Vec<f64>>();
    let target = f(&|i| q[i] * a[i] * b[i]);
    let n = columns(&[
        f(&|_| 1.0),
        a.clone(),
        b.clone(),
        f(&|i| a[i] * b[i]),
        f(&|i| a[i] * a[i]),
        f(&|i| b[i] * b[i]),
        k.clone(),
        f(&|i| k[i] * k[i]),
        f(&|i| q[i] * a[i]),
        f(&|i| q[i] * b[i]),
        f(&|i| q[i] * (a[i] * a[i] - b[i] * b[i])),
        f(&|i| q[i] * k[i]),
        f(&|i| q[i] * a[i] * k[i]),
        f(&|i| q[i] * b[i] * k[i]),
    ]);
    (DVector::from_vec(target), n)
}

/// Boundary-differential design grid and its base nuisance matrix.
pub struct BoundaryProblem {
    pub d: Vec<f64>,
    pub z: Vec<f64>,
    pub s: Vec<f64>,
    pub c: Vec<f64>,
    pub target: DVector<f64>,
    pub nuisance: DMatrix<f64>,
}

pub fn boundary_problem() -> BoundaryProblem {
    let (mut d, mut z, mut v, mut s, mut c) = (vec![], vec![], vec![], vec![], vec![]);
    for step in 0..13 {
        let di = 100.0 + 25.0 * step as f64;
        for &vi in &[-0.15, -0.075, 0.0, 0.075, 0.15] {
            for &si in &[-1.0, 1.0] {
                for &ci in &[-1.0, 1.0] {
                    d.push(di);
                    z.push(200.0 / di);
                    v.push(vi);
                    s.push(si);
                    c.push(ci);
                }
            }
        }
    }
    let f = |g: &dyn Fn(usize) -> f64| (0..d.len()).map(g).collect::<Vec<f64>>();
    let shape = |i: usize| {
        z[i].powi(4)
            * (1.0 + 0.55 * (-((d[i] - 220.0) / 42.0).powi(2)).exp()
                - 0.25 * (-((d[i] - 135.0) / 30.0).powi(2)).exp())
    };
    let target = f(&|i| s[i] * c[i] * shape(i));
    let n = columns(&[
        f(&|_| 1.0),
        z.clone(),
        f(&|i| z[i] * z[i]),
        f(&|i| z[i].powi(4)),
        v.clone(),
        f(&|i| v[i] * v[i] * z[i] * z[i]),
        s.clone(),
        f(&|i| s[i] * z[i] * z[i]),
        f(&|i| s[i] * v[i] * z[i] * z[i]),
        f(&|i| s[i] * v[i] * v[i] * z[i] * z[i]),
        f(&|i| s[i] * z[i].powi(5)),
        f(&|i| s[i] * z[i].powi(6)),
        c.clone(),
        f(&|i| c[i] * z[i] * z[i]),
        f(&|i| c[i] * v[i] * z[i] * z[i]),
        f(&|i| s[i] * c[i]),
        f(&|i| s[i] * c[i] * z[i] * z[i]),
        f(&|i| s[i] * c[i] * v[i] * z[i] * z[i]),
    ]);
    BoundaryProblem {
        d,
        z,
        s,
        c,
        target: DVector::from_vec(target),
        nuisance: n,
    }
}

/// Boundary nuisance matrix expanded by three target-adjacent columns.
pub fn boundary_expanded(p: &BoundaryProblem) -> DMatrix<f64> {
    let m = p.d.len();
    let extra = [
        (0..m)
            .map(|i| p.s[i] * p.c[i] * p.z[i].powi(3))
            .collect::<Vec<_>>(),
        (0..m)
            .map(|i| p.s[i] * p.c[i] * p.z[i].powi(5))
            .collect::<Vec<_>>(),
        (0..m)
            .map(|i| p.s[i] * p.c[i] * (-((p.d[i] - 220.0) / 60.0).powi(2)).exp())
            .collect::<Vec<_>>(),
    ];
    let base = &p.nuisance;
    DMatrix::from_fn(m, base.ncols() + 3, |i, j| {
        if j < base.ncols() {
            base[(i, j)]
        } else {
            extra[j - base.ncols()][i]
        }
    })
}

/// Laser energies of the positron map.
const POSITRON_LASER: [f64; 4] = [0.70, 0.85, 1.00, 1.15];

/// Parameters of the synthetic positron-count map. `lambda` couples the
/// converter thickness `d` to the energy at birth.
#[derive(Debug, Clone, Copy)]
pub struct PositronParams {
    pub u: f64,
    pub f: f64,
    pub d: f64,
    pub acc: f64,
    pub ec: f64,
    pub delta: f64,
    pub lambda: f64,
}

impl PositronParams {
    pub fn base(lambda: f64) -> Self {
        Self {
            u: 1.0,
            f: 1.0,
            d: 1.0,
            acc: 1.0,
            ec: 6.0,
            delta: 3.0,
            lambda,
        }
    }
}

fn positron_energy(j: usize) -> f64 {
    4.5 + 2.0 * j as f64
}

/// Temperature, energy at birth and counts of one (laser, positron) cell;
/// the counts vanish where the birth energy is not positive.
fn positron_cell(p: &PositronParams, laser: f64, e: f64) -> (f64, f64, f64) {
    let t = 6.0 * (p.u * laser).sqrt() / p.f;
    let amp = p.u * laser * p.d * (-p.d / 2.0).exp();
    let x = e - p.delta + p.lambda * (p.d - 1.0);
    let acceptance = 1.0 / (1.0 + (-(e - p.ec) / 1.5).exp());
    let spectrum = if x > 0.0 {
        x / (t * t) * (-x / t).exp()
    } else {
        0.0
    };
    (t, x, p.acc * acceptance * amp * spectrum)
}

/// Counts at four laser energies (outer) and ten positron energies (inner).
pub fn positron_counts(p: &PositronParams) -> DVector<f64> {
    positron_target(p, |_, _, y| y)
}

/// Applies `g(T, x, y)` to each of the 40 cells; the zero-count cells give 0.
fn positron_target(p: &PositronParams, g: fn(f64, f64, f64) -> f64) -> DVector<f64> {
    let mut v = Vec::with_capacity(40);
    for &laser in &POSITRON_LASER {
        for j in 0..10 {
            let (t, x, y) = positron_cell(p, laser, positron_energy(j));
            v.push(if x > 0.0 { g(t, x, y) } else { 0.0 });
        }
    }
    DVector::from_vec(v)
}

/// Gain direction `y`.
pub fn positron_target_gain(p: &PositronParams) -> DVector<f64> {
    positron_target(p, |_, _, y| y)
}

/// Temperature direction `T dy/dT = y (x/T - 2)`.
pub fn positron_target_temperature(p: &PositronParams) -> DVector<f64> {
    positron_target(p, |t, x, y| y * (x / t - 2.0))
}

/// Shift direction `dy/dDelta = -y (1/x - 1/T)`.
pub fn positron_target_shift(p: &PositronParams) -> DVector<f64> {
    positron_target(p, |t, x, y| -y * (1.0 / x - 1.0 / t))
}

/// Nuisance columns: central differences of the counts in ln u, ln f, ln d,
/// ln acc (parameter times 1 +- h) and Ec (+- h MeV), each divided by 2h.
pub fn positron_nuisance(lambda: f64, h: f64) -> DMatrix<f64> {
    let base = PositronParams::base(lambda);
    // The fifth entry shifts Ec by the signed step in MeV; the others scale their parameter by 1 + step.
    let scaled: [fn(&mut PositronParams, f64); 5] = [
        |p, s| p.u *= 1.0 + s,
        |p, s| p.f *= 1.0 + s,
        |p, s| p.d *= 1.0 + s,
        |p, s| p.acc *= 1.0 + s,
        |p, s| p.ec += s,
    ];
    let cols: Vec<Vec<f64>> = scaled
        .iter()
        .map(|apply| {
            let (mut plus, mut minus) = (base, base);
            apply(&mut plus, h);
            apply(&mut minus, -h);
            let diff = (positron_counts(&plus) - positron_counts(&minus)) / (2.0 * h);
            diff.iter().copied().collect()
        })
        .collect();
    columns(&cols)
}

/// Analytic nuisance columns of family A (`lambda = 0`): `y`,
/// `T dy/dT = y (x/T - 2)` and `dy/dEc = -y (1 - a) / 1.5`, which span the
/// five finite-difference columns up to their truncation error.
pub fn positron_nuisance_analytic(lambda: f64) -> DMatrix<f64> {
    assert!(lambda == 0.0, "analytic columns are derived for lambda = 0");
    let p = PositronParams::base(lambda);
    let y = positron_counts(&p);
    let mut cols = vec![
        y.iter().copied().collect::<Vec<f64>>(),
        positron_target_temperature(&p).iter().copied().collect(),
    ];
    let mut ec = Vec::with_capacity(40);
    for _ in &POSITRON_LASER {
        for j in 0..10 {
            let a = 1.0 / (1.0 + (-(positron_energy(j) - p.ec) / 1.5).exp());
            ec.push(-(1.0 - a) / 1.5);
        }
    }
    cols.push(ec.iter().zip(y.iter()).map(|(g, y)| g * y).collect());
    columns(&cols)
}

/// Row weighting of a target and a nuisance matrix.
#[derive(Debug, Clone, Copy)]
pub enum Weighting {
    Identity,
    Poisson,
    Relative,
}

impl Weighting {
    fn name(self) -> &'static str {
        match self {
            Weighting::Identity => "identity",
            Weighting::Poisson => "poisson",
            Weighting::Relative => "relative",
        }
    }

    fn row_scale(self, y: f64) -> f64 {
        match self {
            Weighting::Identity => 1.0,
            Weighting::Poisson => 1.0 / y.sqrt(),
            Weighting::Relative => 1.0 / y,
        }
    }
}

/// Scales row `i` of the target and of the nuisance matrix by the weight of
/// `y[i]`. Every count must be positive and the row counts must agree.
pub fn weight_rows(
    w: Weighting,
    y: &DVector<f64>,
    target: &DVector<f64>,
    nuisance: &DMatrix<f64>,
) -> (DVector<f64>, DMatrix<f64>) {
    assert!(
        y.len() == target.len() && y.len() == nuisance.nrows(),
        "weight_rows: {} counts, {} target rows, {} nuisance rows",
        y.len(),
        target.len(),
        nuisance.nrows()
    );
    assert!(y.iter().all(|&c| c > 0.0), "weight_rows: nonpositive count");
    let s = |i: usize| w.row_scale(y[i]);
    (
        DVector::from_fn(target.len(), |i, _| target[i] * s(i)),
        DMatrix::from_fn(nuisance.nrows(), nuisance.ncols(), |i, j| {
            nuisance[(i, j)] * s(i)
        }),
    )
}

/// Steps of the scan.
pub const POSITRON_STEPS: [f64; 7] = [1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-8];

/// Target names in scan order.
pub const POSITRON_TARGETS: [&str; 3] = ["gain", "temperature", "shift"];

/// Identifiable fraction of one scan case, and the fraction after the
/// weighted target joins the nuisance columns.
pub fn positron_case(lambda: f64, target: &str, w: Weighting, h: f64) -> (f64, f64) {
    let p = PositronParams::base(lambda);
    let y = positron_counts(&p);
    let t = match target {
        "gain" => positron_target_gain(&p),
        "temperature" => positron_target_temperature(&p),
        "shift" => positron_target_shift(&p),
        other => panic!("unknown positron target {other}"),
    };
    let (tw, nw) = weight_rows(w, &y, &t, &positron_nuisance(lambda, h));
    let frac = diagnostics(&tw, &nw, 1.0).identifiable_fraction;
    let control = diagnostics(&tw, &append_column(&nw, &tw), 1.0).identifiable_fraction;
    (frac, control)
}

/// Family A shift fractions under the analytic columns and under the
/// finite-difference columns with the relative cutoff `FOLLOWUP_CUTOFF`.
pub const FOLLOWUP_CUTOFF: f64 = 1e-5;
pub const FOLLOWUP_STEPS: [f64; 3] = [1e-3, 1e-4, 1e-5];

pub fn positron_shift_analytic(w: Weighting) -> f64 {
    let p = PositronParams::base(0.0);
    let y = positron_counts(&p);
    let (t, n) = weight_rows(
        w,
        &y,
        &positron_target_shift(&p),
        &positron_nuisance_analytic(0.0),
    );
    diagnostics(&t, &n, 1.0).identifiable_fraction
}

pub fn positron_shift_cutoff(w: Weighting, h: f64, relative_cutoff: f64) -> f64 {
    let p = PositronParams::base(0.0);
    let y = positron_counts(&p);
    let (t, n) = weight_rows(
        w,
        &y,
        &positron_target_shift(&p),
        &positron_nuisance(0.0, h),
    );
    fraction_with_cutoff(&t, &n, relative_cutoff)
}

/// Cutoff and steps of the column-scaling and rank scans.
pub const SCALING_CUTOFF: f64 = 1e-5;
pub const SCALING_STEPS: [f64; 5] = [1e-1, 1e-3, 1e-4, 1e-5, 1e-8];
pub const PROJECTOR_STEPS: [f64; 5] = [1e-8, 1e-6, 1e-5, 1e-4, 1e-3];
pub const SCALING_CUTOFFS: [f64; 5] = [1e-7, 1e-6, 1e-5, 1e-4, 1e-3];
const ALL_WEIGHTINGS: [Weighting; 3] =
    [Weighting::Identity, Weighting::Poisson, Weighting::Relative];

/// Weighted family A target and finite-difference nuisance columns.
fn positron_weighted_a(target: &str, w: Weighting, h: f64) -> (DVector<f64>, DMatrix<f64>) {
    let p = PositronParams::base(0.0);
    let y = positron_counts(&p);
    let t = match target {
        "gain" => positron_target_gain(&p),
        "shift" => positron_target_shift(&p),
        other => panic!("unknown positron target {other}"),
    };
    weight_rows(w, &y, &t, &positron_nuisance(0.0, h))
}

/// Family A shift fraction with the Ec column (the fifth) multiplied by
/// `ec_scale`, under the unnormalized rank rule (`normalized = false`) or the
/// scaled rank rule.
pub fn positron_shift_ec_scaled(w: Weighting, h: f64, ec_scale: f64, normalized: bool) -> f64 {
    let (t, mut n) = positron_weighted_a("shift", w, h);
    n.column_mut(4).scale_mut(ec_scale);
    if normalized {
        scaled_rank_residual(&t, &n, SCALING_CUTOFF).0
    } else {
        fraction_with_cutoff(&t, &n, SCALING_CUTOFF)
    }
}

/// Family A fraction of `target` under the scaled rank rule, with the relative
/// singular values of the normalized columns.
pub fn positron_scaled_fraction(
    target: &str,
    w: Weighting,
    h: f64,
    relative_cutoff: f64,
) -> (f64, Vec<f64>) {
    let (t, n) = positron_weighted_a(target, w, h);
    scaled_rank_residual(&t, &n, relative_cutoff)
}

fn positron_scaling() {
    for w in ALL_WEIGHTINGS {
        let h = 1e-4;
        for (rule, normalized, scales) in [
            ("unnormalized", false, [1.0, 1e-6, 1e6]),
            ("normalized", true, [1.0, 1e-6, 1e6]),
        ] {
            for s in scales {
                println!(
                    "positron_scale family=A target=shift weighting={} h={h:e} rule={rule} ec_scale={s:e} cutoff={SCALING_CUTOFF:e} identifiable_fraction={:e}",
                    w.name(),
                    positron_shift_ec_scaled(w, h, s, normalized)
                );
            }
        }
        for h in SCALING_STEPS {
            println!(
                "positron_normalized family=A target=shift weighting={} h={h:e} cutoff={SCALING_CUTOFF:e} identifiable_fraction={:e}",
                w.name(),
                positron_scaled_fraction("shift", w, h, SCALING_CUTOFF).0
            );
        }
        let (_, sv) = positron_scaled_fraction("shift", w, 1e-4, SCALING_CUTOFF);
        println!(
            "positron_singular_values family=A weighting={} h=1e-4 relative={}",
            w.name(),
            sv.iter()
                .map(|s| format!("{s:e}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
        for c in SCALING_CUTOFFS {
            println!(
                "positron_normalized family=A target=shift weighting={} h=1e-4 cutoff={c:e} identifiable_fraction={:e}",
                w.name(),
                positron_scaled_fraction("shift", w, 1e-4, c).0
            );
        }
        for h in PROJECTOR_STEPS {
            let f = positron_scaled_fraction("gain", w, h, SCALING_CUTOFF).0;
            println!(
                "positron_projector family=A target=gain weighting={} h={h:e} cutoff={SCALING_CUTOFF:e} identifiable_fraction={f:e} fraction_times_h={:e}",
                w.name(),
                f * h
            );
        }
    }
}

fn positron_followup() {
    for w in [Weighting::Identity, Weighting::Poisson, Weighting::Relative] {
        println!(
            "positron_cutoff family=A_analytic target=shift weighting={} h=none cutoff=machine identifiable_fraction={:e}",
            w.name(),
            positron_shift_analytic(w)
        );
        for h in FOLLOWUP_STEPS {
            println!(
                "positron_cutoff family=A target=shift weighting={} h={h:e} cutoff={FOLLOWUP_CUTOFF:e} identifiable_fraction={:e}",
                w.name(),
                positron_shift_cutoff(w, h, FOLLOWUP_CUTOFF)
            );
        }
    }
}

fn positron_scan() {
    for (family, lambda) in [("A", 0.0), ("B", 1.5)] {
        for target in POSITRON_TARGETS {
            for w in [Weighting::Identity, Weighting::Poisson, Weighting::Relative] {
                for h in POSITRON_STEPS {
                    let (frac, control) = positron_case(lambda, target, w, h);
                    println!(
                        "positron family={family} target={target} weighting={} h={h:e} identifiable_fraction={frac:e} control={control:e}",
                        w.name()
                    );
                }
            }
        }
    }
}

/// Two distinct nonnegative inputs with equal readings under every row of `response`.
///
/// A null vector n of the response splits into its positive and negative parts,
/// n = n_plus - n_minus, both nonnegative with disjoint supports, so
/// `response * n_plus = response * n_minus`. The pair is scaled so that the larger
/// entry of n has magnitude 1.
///
/// The kernel is numerical: the SVD of the response, padded with zero rows when it has
/// fewer rows than columns so that `v_t` spans every input direction, is read with the
/// machine cutoff of `orth_residual`. A response whose smallest singular value falls
/// at or below the cutoff counts as rank-deficient. The pair is the unit null vector
/// divided by its largest entry, which is at least 1 / sqrt(cols), so its readings agree
/// to within sqrt(cols) times that singular value; an ill-conditioned full-rank response
/// can therefore return a pair. Returns `None` when every singular value exceeds the cutoff, where the
/// readings determine the input, and for a response with no columns.
pub fn ambiguity_pair(response: &DMatrix<f64>) -> Option<(DVector<f64>, DVector<f64>)> {
    let (rows, cols) = response.shape();
    if cols == 0 {
        return None;
    }
    let mut padded = DMatrix::zeros(rows.max(cols), cols);
    padded.rows_mut(0, rows).copy_from(response);
    let svd = padded.svd(false, true);
    let v_t = svd.v_t?;
    let sigma_max = svd.singular_values.max();
    let cutoff = f64::EPSILON * rows.max(cols) as f64 * sigma_max;
    let (k, smallest) = svd
        .singular_values
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1))?;
    if *smallest > cutoff {
        return None;
    }
    let null = v_t.row(k).transpose();
    let scale = null.amax();
    let plus = null.map(|x| x.max(0.0) / scale);
    let minus = null.map(|x| (-x).max(0.0) / scale);
    Some((plus, minus))
}

/// Outcome of the search for a channel that separates an ambiguity pair.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PairVerdict {
    /// Candidate row `channel` separates the pair by `significance` standard errors.
    Separated { channel: usize, significance: f64 },
    /// No candidate channel separates the pair: the inputs are not identifiable from
    /// the available data, which does not show that the difference between them is absent.
    NotIdentifiableFromAvailableData,
}

/// The first candidate channel (rows of `candidates`, ordered cheapest first) whose
/// reading difference |c . (x - y)| exceeds `threshold` standard errors `sigma[channel]`.
///
/// # Panics
///
/// Panics when `sigma` does not hold one finite positive error per candidate row, when
/// `threshold` is not finite and nonnegative, when the inputs or the candidate rows hold
/// a non-finite entry, or when the inputs and the candidate rows differ in length.
pub fn separating_channel(
    x: &DVector<f64>,
    y: &DVector<f64>,
    candidates: &DMatrix<f64>,
    sigma: &[f64],
    threshold: f64,
) -> PairVerdict {
    assert_eq!(
        sigma.len(),
        candidates.nrows(),
        "one standard error per candidate channel"
    );
    assert!(
        sigma.iter().all(|s| s.is_finite() && *s > 0.0),
        "standard errors must be finite and positive"
    );
    assert!(
        x.len() == candidates.ncols() && y.len() == candidates.ncols(),
        "input length"
    );
    assert!(
        threshold.is_finite() && threshold >= 0.0,
        "threshold must be finite and nonnegative"
    );
    assert!(
        x.iter()
            .chain(y.iter())
            .chain(candidates.iter())
            .all(|v| v.is_finite()),
        "inputs and candidate channels must be finite"
    );
    let difference = x - y;
    for (channel, s) in sigma.iter().enumerate() {
        let significance = candidates.row(channel).transpose().dot(&difference).abs() / s;
        if significance > threshold {
            return PairVerdict::Separated {
                channel,
                significance,
            };
        }
    }
    PairVerdict::NotIdentifiableFromAvailableData
}

/// The spectra (2, 0, 2) and (0, 4, 0) of the ambiguity control: four times the pair
/// that `ambiguity_pair` returns for `ambiguity_response`.
pub fn ambiguity_fixture() -> (DVector<f64>, DVector<f64>) {
    (
        DVector::from_vec(vec![2.0, 0.0, 2.0]),
        DVector::from_vec(vec![0.0, 4.0, 0.0]),
    )
}

/// The two-row response of the ambiguity control: rows (1, 1, 1) and (0, 1, 2).
pub fn ambiguity_response() -> DMatrix<f64> {
    DMatrix::from_row_slice(2, 3, &[1.0, 1.0, 1.0, 0.0, 1.0, 2.0])
}

fn ambiguity_report() {
    let response = ambiguity_response();
    let Some((plus, minus)) = ambiguity_pair(&response) else {
        println!("ambiguity_pair rows=2 pair=none");
        return;
    };
    let (u, v) = ambiguity_fixture();
    let held_out = DMatrix::from_row_slice(1, 3, &[1.0, 0.0, 1.0]);
    let verdict = separating_channel(&u, &v, &held_out, &[1.0], 2.0);
    println!(
        "ambiguity_pair rows=2 null_split=({:?}, {:?}) fixture=({:?}, {:?}) readings=({:?}, {:?}) held_out=(1,0,1) sigma=1 verdict={verdict:?}",
        plus.as_slice(),
        minus.as_slice(),
        u.as_slice(),
        v.as_slice(),
        (&response * &u).as_slice(),
        (&response * &v).as_slice()
    );
}

fn append_column(n: &DMatrix<f64>, col: &DVector<f64>) -> DMatrix<f64> {
    let mut out = n.clone().insert_column(n.ncols(), 0.0);
    out.column_mut(n.ncols()).copy_from(col);
    out
}

fn report(label: &str, d: &Diagnostics) {
    println!(
        "{label} {{'identifiable_fraction': {:?}, 'principal_angle_deg': {:?}, 'efficient_fisher_info': {:?}}}",
        d.identifiable_fraction, d.principal_angle_deg, d.efficient_fisher_info
    );
}

fn main() {
    let (t, n) = commutator_problem();
    report("commutator", &diagnostics(&t, &n, 0.08));
    report(
        "commutator_adversarial",
        &diagnostics(&t, &append_column(&n, &t), 0.08),
    );
    let p = boundary_problem();
    report("boundary", &diagnostics(&p.target, &p.nuisance, 0.12));
    report(
        "boundary_expanded",
        &diagnostics(&p.target, &boundary_expanded(&p), 0.12),
    );
    positron_scan();
    positron_followup();
    positron_scaling();
    ambiguity_report();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ambiguity_fixture_has_equal_readings_and_a_held_out_separation() {
        let (u, v) = ambiguity_fixture();
        let response = ambiguity_response();
        assert_eq!((&response * &u).as_slice(), &[4.0, 4.0]);
        assert_eq!((&response * &v).as_slice(), &[4.0, 4.0]);
        let candidates = DMatrix::from_row_slice(2, 3, &[1.0, 1.0, 1.0, 1.0, 0.0, 1.0]);
        assert_eq!(
            separating_channel(&u, &v, &candidates, &[1.0, 1.0], 2.0),
            PairVerdict::Separated {
                channel: 1,
                significance: 4.0
            }
        );
    }

    #[test]
    fn null_vector_split_reproduces_the_fixture_pair() {
        let (u, v) = ambiguity_fixture();
        let response = ambiguity_response();
        let (plus, minus) = ambiguity_pair(&response).expect("a 2 x 3 response has a kernel");
        assert!(plus.iter().chain(minus.iter()).all(|x| *x >= 0.0));
        assert!((&response * (&plus - &minus)).amax() < 1e-12);
        let (scaled_plus, scaled_minus) = (&plus * 4.0, &minus * 4.0);
        let matches = |a: &DVector<f64>, b: &DVector<f64>| (a - b).amax() < 1e-12;
        assert!(
            (matches(&scaled_plus, &u) && matches(&scaled_minus, &v))
                || (matches(&scaled_plus, &v) && matches(&scaled_minus, &u)),
            "{plus:?} {minus:?}"
        );
    }

    #[test]
    fn tall_rank_deficient_and_zero_responses_give_equal_reading_pairs() {
        // Rows (1, 1, 1), (0, 1, 2) and their sum (1, 2, 3) and difference (1, 0, -1): rank 2.
        let tall = DMatrix::from_row_slice(
            4,
            3,
            &[1.0, 1.0, 1.0, 0.0, 1.0, 2.0, 1.0, 2.0, 3.0, 1.0, 0.0, -1.0],
        );
        for response in [tall, DMatrix::zeros(2, 3)] {
            let (plus, minus) = ambiguity_pair(&response).expect("rank-deficient response");
            assert!(plus.iter().chain(minus.iter()).all(|x| *x >= 0.0));
            assert!((&plus - &minus).amax() > 0.5, "{plus:?} {minus:?}");
            assert!((&response * (&plus - &minus)).amax() < 1e-12);
        }
        assert!(ambiguity_pair(&DMatrix::zeros(2, 0)).is_none());
    }

    #[test]
    #[should_panic(expected = "threshold must be finite and nonnegative")]
    fn a_negative_threshold_is_rejected() {
        let (u, _) = ambiguity_fixture();
        let _ = separating_channel(
            &u,
            &u,
            &DMatrix::from_row_slice(1, 3, &[1.0, 0.0, 1.0]),
            &[1.0],
            -1.0,
        );
    }

    #[test]
    #[should_panic(expected = "inputs and candidate channels must be finite")]
    fn a_non_finite_channel_is_rejected() {
        let (u, v) = ambiguity_fixture();
        let _ = separating_channel(
            &u,
            &v,
            &DMatrix::from_row_slice(1, 3, &[f64::NAN, 0.0, 1.0]),
            &[1.0],
            2.0,
        );
    }

    #[test]
    fn full_column_rank_response_has_no_ambiguity_pair() {
        assert!(ambiguity_pair(&DMatrix::identity(3, 3)).is_none());
        let tall = DMatrix::from_row_slice(
            4,
            3,
            &[1.0, 1.0, 1.0, 0.0, 1.0, 2.0, 1.0, 0.0, 1.0, 2.0, 0.0, 0.0],
        );
        assert!(ambiguity_pair(&tall).is_none());
    }

    #[test]
    fn channels_in_the_measured_row_space_cannot_separate_the_pair() {
        // (1, 2, 3) is the sum of the two measured rows, so it repeats their readings.
        let (u, v) = ambiguity_fixture();
        let candidates = DMatrix::from_row_slice(2, 3, &[1.0, 1.0, 1.0, 1.0, 2.0, 3.0]);
        assert_eq!(
            separating_channel(&u, &v, &candidates, &[0.1, 0.1], 2.0),
            PairVerdict::NotIdentifiableFromAvailableData
        );
    }

    #[test]
    fn a_noisy_held_out_channel_does_not_separate_the_pair() {
        let (u, v) = ambiguity_fixture();
        let held_out = DMatrix::from_row_slice(1, 3, &[1.0, 0.0, 1.0]);
        assert_eq!(
            separating_channel(&u, &v, &held_out, &[3.0], 2.0),
            PairVerdict::NotIdentifiableFromAvailableData
        );
    }

    #[test]
    fn exact_target_nuisance_collapses_identifiability() {
        let (t, n) = commutator_problem();
        let d = diagnostics(&t, &append_column(&n, &t), 0.08);
        assert!(d.identifiable_fraction < 1e-10, "{d:?}");
    }

    #[test]
    fn commutator_target_is_distinct_from_declared_nuisances() {
        let (t, n) = commutator_problem();
        let d = diagnostics(&t, &n, 0.08);
        assert!(d.identifiable_fraction > 0.9, "{d:?}");
        assert!(d.principal_angle_deg > 60.0, "{d:?}");
    }

    /// The grid draws no random numbers, so base and expanded fractions are
    /// fixed at 0.264486 and 0.027178, a collapse of 9.73 times.
    #[test]
    fn boundary_full_grid_loses_most_information_under_adversarial_expansion() {
        let p = boundary_problem();
        let base = diagnostics(&p.target, &p.nuisance, 0.12).identifiable_fraction;
        let expanded = diagnostics(&p.target, &boundary_expanded(&p), 0.12).identifiable_fraction;
        assert!((base - 0.264486).abs() < 1e-6, "{base}");
        assert!((expanded - 0.027178).abs() < 1e-6, "{expanded}");
        assert!(expanded < 0.11 * base);
    }

    #[test]
    fn rank_deficient_nuisance_projects_onto_column_span() {
        let n = DMatrix::from_row_slice(4, 2, &[1.0, 2.0, 1.0, 2.0, 1.0, 2.0, 1.0, 2.0]);
        let t = DVector::from_vec(vec![1.0, 2.0, 3.0, 4.0]);
        let r = orth_residual(&t, &n);
        assert!((r.sum()).abs() < 1e-12);
        assert!((r.norm() - (5.0f64).sqrt()).abs() < 1e-12);
    }

    const ALL_W: [Weighting; 3] = [Weighting::Identity, Weighting::Poisson, Weighting::Relative];

    fn frac(lambda: f64, target: &str, w: Weighting, h: f64) -> f64 {
        positron_case(lambda, target, w, h).0
    }

    /// The gain direction lies in the span of the finite-difference columns,
    /// so its fraction is the round-off of a central difference, of order
    /// epsilon / h: the fraction times h stays between 2e-17 and 2e-16 for
    /// both families, all weightings and every step of the scan.
    #[test]
    fn positron_gain_in_span_prediction_failed() {
        for lambda in [0.0, 1.5] {
            for w in ALL_W {
                for h in POSITRON_STEPS {
                    let v = frac(lambda, "gain", w, h) * h;
                    assert!(
                        (2e-17..2e-16).contains(&v),
                        "S1 lambda={lambda} {w:?} h={h:e}: fraction times h {v:e}"
                    );
                }
            }
        }
    }

    #[test]
    fn positron_temperature_falls_as_h_squared() {
        for lambda in [0.0, 1.5] {
            for w in ALL_W {
                let v = |h: f64| frac(lambda, "temperature", w, h);
                for (hi, lo) in [(1e-1, 1e-2), (1e-2, 1e-3)] {
                    let ratio = v(hi) / v(lo);
                    assert!(
                        (30.0..=300.0).contains(&ratio),
                        "S2 lambda={lambda} {w:?} h={hi:e}->{lo:e}: ratio {ratio} ({:e}, {:e})",
                        v(hi),
                        v(lo)
                    );
                }
                assert!(
                    v(1e-4) < 1e-5,
                    "S2 lambda={lambda} {w:?} h=1e-4: {:e}",
                    v(1e-4)
                );
            }
        }
    }

    #[test]
    fn positron_shift_is_in_span_for_family_b() {
        for w in ALL_W {
            let v = |h: f64| frac(1.5, "shift", w, h);
            for (hi, lo) in [(1e-1, 1e-2), (1e-2, 1e-3)] {
                let ratio = v(hi) / v(lo);
                assert!(
                    (30.0..=300.0).contains(&ratio),
                    "S3 {w:?} h={hi:e}->{lo:e}: ratio {ratio} ({:e}, {:e})",
                    v(hi),
                    v(lo)
                );
            }
            assert!(v(1e-4) < 1e-5, "S3 {w:?} h=1e-4: {:e}", v(1e-4));
        }
    }

    /// Under the machine-epsilon cutoff the family A shift fraction lies inside
    /// its range and the weighting gap exceeds 0.01. Between consecutive steps
    /// from h = 1e-3 to h = 1e-8 the fraction differs by a nonzero relative
    /// amount below 5 percent (measured 0.26 to 2.78 percent).
    #[test]
    fn positron_shift_family_a_agreement_prediction_failed() {
        for w in ALL_W {
            let v = |h: f64| frac(0.0, "shift", w, h);
            assert!(
                (0.05..=0.95).contains(&v(1e-4)),
                "S4 {w:?} h=1e-4: {:e}",
                v(1e-4)
            );
            for pair in [1e-3, 1e-4, 1e-5, 1e-6, 1e-8].windows(2) {
                let rel = (v(pair[0]) - v(pair[1])).abs() / v(pair[1]);
                assert!(
                    rel > 0.0 && rel < 0.05,
                    "S4 {w:?} h={:e} vs {:e} relative difference {rel:e}",
                    pair[0],
                    pair[1]
                );
            }
        }
        let gap = (frac(0.0, "shift", Weighting::Identity, 1e-4)
            - frac(0.0, "shift", Weighting::Relative, 1e-4))
        .abs();
        assert!(gap > 0.01, "S4 identity vs relative at h=1e-4: {gap:e}");
    }

    #[test]
    fn positron_target_as_nuisance_collapses_identifiability() {
        for lambda in [0.0, 1.5] {
            for target in POSITRON_TARGETS {
                for w in ALL_W {
                    for h in POSITRON_STEPS {
                        let c = positron_case(lambda, target, w, h).1;
                        assert!(
                            c < 1e-10,
                            "S5 lambda={lambda} {target} {w:?} h={h:e}: {c:e}"
                        );
                    }
                }
            }
        }
    }

    /// Reference shift fractions of family A, from a Gram-Schmidt projection
    /// onto the analytic columns, per weighting.
    const SHIFT_REFERENCE: [(Weighting, f64); 3] = [
        (Weighting::Identity, 0.2452587),
        (Weighting::Poisson, 0.2789690),
        (Weighting::Relative, 0.2236210),
    ];

    #[test]
    fn positron_analytic_columns_match_reference() {
        for (w, r) in SHIFT_REFERENCE {
            let v = positron_shift_analytic(w);
            assert!(((v - r) / r).abs() < 1e-6, "S6 {w:?}: {v:e} vs {r}");
        }
    }

    #[test]
    fn positron_truncated_finite_difference_matches_reference() {
        for (w, r) in SHIFT_REFERENCE {
            for h in FOLLOWUP_STEPS {
                let v = positron_shift_cutoff(w, h, FOLLOWUP_CUTOFF);
                assert!(((v - r) / r).abs() < 1e-4, "S7 {w:?} h={h:e}: {v:e} vs {r}");
            }
        }
    }

    #[test]
    fn positron_machine_cutoff_below_reference_retrospective_check() {
        for (w, r) in SHIFT_REFERENCE {
            for h in [1e-3, 1e-4, 1e-5, 1e-6, 1e-8] {
                let v = frac(0.0, "shift", w, h);
                assert!(v < r, "S8 {w:?} h={h:e}: {v:e} vs {r}");
            }
        }
    }

    #[test]
    fn positron_unit_change_moves_unnormalized_rank_only() {
        let mut moved = 0.0f64;
        for w in ALL_W {
            let base = positron_shift_ec_scaled(w, 1e-4, 1.0, false);
            let small = positron_shift_ec_scaled(w, 1e-4, 1e-6, false);
            moved = moved.max(((small - base) / base).abs());
            let n_base = positron_shift_ec_scaled(w, 1e-4, 1.0, true);
            for s in [1e-6, 1e6] {
                let v = positron_shift_ec_scaled(w, 1e-4, s, true);
                assert!(
                    ((v - n_base) / n_base).abs() < 1e-9,
                    "S9 {w:?} scale={s:e}: {v:e} vs {n_base:e}"
                );
            }
        }
        assert!(moved > 1e-3, "S9 largest unnormalized change {moved:e}");
    }

    #[test]
    fn positron_normalized_plateau_and_truncation_edge() {
        for (w, r) in SHIFT_REFERENCE {
            for h in [1e-3, 1e-4, 1e-5, 1e-8] {
                let v = positron_scaled_fraction("shift", w, h, SCALING_CUTOFF).0;
                assert!(
                    ((v - r) / r).abs() < 1e-4,
                    "S10 {w:?} h={h:e}: {v:e} vs {r}"
                );
            }
            let v = positron_scaled_fraction("shift", w, 1e-1, SCALING_CUTOFF).0;
            assert!(v < r * (1.0 - 1e-3), "S10 {w:?} h=1e-1: {v:e} vs {r}");
        }
    }

    #[test]
    fn positron_singular_values_separate_signal_from_error() {
        for (w, r) in SHIFT_REFERENCE {
            let (_, sv) = positron_scaled_fraction("shift", w, 1e-4, SCALING_CUTOFF);
            assert!(sv[2] > 1e-3 && sv[3] < 1e-7, "S11 {w:?}: {sv:?}");
            for c in SCALING_CUTOFFS {
                let v = positron_scaled_fraction("shift", w, 1e-4, c).0;
                assert!(
                    ((v - r) / r).abs() < 1e-4,
                    "S11 {w:?} cutoff={c:e}: {v:e} vs {r}; {sv:?}"
                );
            }
        }
    }

    /// The bound holds for h <= 1e-5 (largest fraction times h 6.5e-17) and
    /// fails for h = 1e-4 and 1e-3: the fraction times h is 1.5e-14 to 2.1e-14
    /// and 1.5e-11 to 2.1e-11. There the fraction is 1.5e-2 to 2.1e-2 times h^2,
    /// the weight of the truncated fourth singular direction in the gain
    /// column, which the projector removes with the cutoff 1e-5.
    #[test]
    fn positron_projector_gain_floor_prediction_failed() {
        for w in ALL_W {
            for h in PROJECTOR_STEPS {
                let fraction = positron_scaled_fraction("gain", w, h, SCALING_CUTOFF).0;
                if h <= 1e-5 {
                    assert!(
                        fraction * h < 1e-15,
                        "S12 {w:?} h={h:e}: fraction times h {:e}",
                        fraction * h
                    );
                } else {
                    let c = fraction / (h * h);
                    assert!(
                        fraction * h > 1e-15 && (1e-2..3e-2).contains(&c),
                        "S12 {w:?} h={h:e}: fraction {fraction:e}, fraction / h^2 {c:e}"
                    );
                }
            }
        }
    }
}
