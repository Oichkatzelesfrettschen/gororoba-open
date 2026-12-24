// SPDX-License-Identifier: GPL-2.0-or-later
//! 56-dimensional Freudenthal triple system `M(J_3(O))` over the real Albert algebra.
//!
//! Elements sit in the 56-dimensional real vector space
//! `M(J_3(O)) = R + R + J_3(O) + J_3(O)`, written `u = (alpha, beta, x, y)`,
//! equipped with:
//! - the Freudenthal adjoint `x^# = x . x - Tr(x) x + S_2(x) I` and symmetric cross
//!   product `x x y = (x + y)^# - x^# - y^#`,
//! - the cubic norm `N(x) = Tr(x . x^#) / 3` matching `AlbertElement::jordan_product`,
//! - the nondegenerate skew-symmetric bilinear form
//!   `{u, v} = alpha * delta - beta * gamma + Tr(x, w) - Tr(y, z)`,
//! - the quartic invariant
//!   `q(u) = 4 Tr(x^#, y^#) - 4 alpha N(x) - 4 beta N(y) - (alpha * beta - Tr(x, y))^2`,
//! - the symmetric trilinear product `T(u, v, w)` defined by total polarization of
//!   `{T(u, u, u), v} = (1 / 2) D_v q(u)` (Brown 1969, Krutelevich 2007).
//!
//! The automorphism Lie algebra `der(M)` preserving both `{., .}` and `T` has dimension
//! `133` (`e_7`), and the 5-graded Kantor-Koecher-Tits construction over `M(J_3(O))`
//! yields `1 + 56 + (133 + 1) + 56 + 1 = 248` (`e_8`).
//!
//! # References
//! - Brown (1969), "Groups of type E_7", J. Reine Angew. Math. 236, 79-102
//! - Freudenthal (1954), "Beziehungen der E_7 und E_8 zur Oktavenebene", Indag. Math. 16
//! - Krutelevich (2007), "Jordan algebras, exceptional groups, and Bhargava composition",
//!   J. Algebra 314, 924-977

use crate::construction::albert::AlbertElement;
use cd_kernel::cayley_dickson::cd_multiply;

/// Element `(alpha, beta, x, y)` of the 56-dimensional Freudenthal triple system `M(J_3(O))`.
#[derive(Clone, Debug)]
pub struct FreudenthalElement {
    pub alpha: f64,
    pub beta: f64,
    pub x: AlbertElement,
    pub y: AlbertElement,
}

/// Add two `AlbertElement` values coordinatewise.
pub fn albert_add(a: &AlbertElement, b: &AlbertElement) -> AlbertElement {
    let ca = a.coordinates();
    let cb = b.coordinates();
    AlbertElement::from_coordinates(std::array::from_fn(|i| ca[i] + cb[i]))
}

/// Subtract two `AlbertElement` values coordinatewise.
pub fn albert_sub(a: &AlbertElement, b: &AlbertElement) -> AlbertElement {
    let ca = a.coordinates();
    let cb = b.coordinates();
    AlbertElement::from_coordinates(std::array::from_fn(|i| ca[i] - cb[i]))
}

/// Scale an `AlbertElement` by a real scalar.
pub fn albert_scale(s: f64, a: &AlbertElement) -> AlbertElement {
    let ca = a.coordinates();
    AlbertElement::from_coordinates(std::array::from_fn(|i| s * ca[i]))
}

/// Freudenthal adjoint `x^# = x . x - Tr(x) x + S_2(x) I` in `J_3(O)`.
pub fn albert_adjoint(x: &AlbertElement) -> AlbertElement {
    let sq = x.jordan_product(x);
    let tr = x.trace();
    let s2 = x.s2();
    let id = AlbertElement::diagonal(s2, s2, s2);
    albert_add(&albert_sub(&sq, &albert_scale(tr, x)), &id)
}

/// Symmetric Freudenthal cross product `x x y = (x + y)^# - x^# - y^#` in `J_3(O)`.
pub fn albert_cross(x: &AlbertElement, y: &AlbertElement) -> AlbertElement {
    let sum_adj = albert_adjoint(&albert_add(x, y));
    let x_adj = albert_adjoint(x);
    let y_adj = albert_adjoint(y);
    albert_sub(&albert_sub(&sum_adj, &x_adj), &y_adj)
}

/// Cubic norm `N(x) = Tr(x . x^#) / 3` consistent with `AlbertElement::jordan_product`.
pub fn albert_cubic_norm(x: &AlbertElement) -> f64 {
    x.trace_inner_product(&albert_adjoint(x)) / 3.0
}

impl FreudenthalElement {
    /// Zero element of `M(J_3(O))`.
    pub fn zero() -> Self {
        Self {
            alpha: 0.0,
            beta: 0.0,
            x: AlbertElement::zero(),
            y: AlbertElement::zero(),
        }
    }

    /// Construct from explicit `(alpha, beta, x, y)`.
    pub fn new(alpha: f64, beta: f64, x: AlbertElement, y: AlbertElement) -> Self {
        Self { alpha, beta, x, y }
    }

    /// Flatten into 56 real coordinates: `[alpha, beta, x(0..27), y(0..27)]`.
    pub fn coordinates(&self) -> [f64; 56] {
        let cx = self.x.coordinates();
        let cy = self.y.coordinates();
        std::array::from_fn(|i| {
            if i == 0 {
                self.alpha
            } else if i == 1 {
                self.beta
            } else if i < 29 {
                cx[i - 2]
            } else {
                cy[i - 29]
            }
        })
    }

    /// Reconstruct from 56 real coordinates.
    pub fn from_coordinates(coords: [f64; 56]) -> Self {
        let cx: [f64; 27] = std::array::from_fn(|i| coords[2 + i]);
        let cy: [f64; 27] = std::array::from_fn(|i| coords[29 + i]);
        Self {
            alpha: coords[0],
            beta: coords[1],
            x: AlbertElement::from_coordinates(cx),
            y: AlbertElement::from_coordinates(cy),
        }
    }

    /// Basis vector `e_idx` (`0 <= idx < 56`).
    pub fn basis(idx: usize) -> Self {
        assert!(idx < 56, "Freudenthal basis index must be < 56");
        let mut c = [0.0; 56];
        c[idx] = 1.0;
        Self::from_coordinates(c)
    }

    /// Coordinatewise addition.
    pub fn add(&self, other: &Self) -> Self {
        Self {
            alpha: self.alpha + other.alpha,
            beta: self.beta + other.beta,
            x: albert_add(&self.x, &other.x),
            y: albert_add(&self.y, &other.y),
        }
    }

    /// Coordinatewise subtraction.
    pub fn sub(&self, other: &Self) -> Self {
        Self {
            alpha: self.alpha - other.alpha,
            beta: self.beta - other.beta,
            x: albert_sub(&self.x, &other.x),
            y: albert_sub(&self.y, &other.y),
        }
    }

    /// Real scalar multiplication.
    pub fn scale(&self, s: f64) -> Self {
        Self {
            alpha: s * self.alpha,
            beta: s * self.beta,
            x: albert_scale(s, &self.x),
            y: albert_scale(s, &self.y),
        }
    }

    /// Nondegenerate skew-symmetric bilinear form
    /// `{u, v} = alpha * delta - beta * gamma + Tr(x, w) - Tr(y, z)`.
    pub fn symplectic_form(&self, other: &Self) -> f64 {
        self.alpha * other.beta - self.beta * other.alpha + self.x.trace_inner_product(&other.y)
            - self.y.trace_inner_product(&other.x)
    }

    /// Quartic `E_7`-invariant
    /// `q(u) = 4 Tr(x^#, y^#) - 4 alpha N(x) - 4 beta N(y) - (alpha * beta - Tr(x, y))^2`.
    pub fn quartic_invariant(&self) -> f64 {
        let x_adj = albert_adjoint(&self.x);
        let y_adj = albert_adjoint(&self.y);
        let nx = albert_cubic_norm(&self.x);
        let ny = albert_cubic_norm(&self.y);
        let kappa = self.alpha * self.beta - self.x.trace_inner_product(&self.y);
        4.0 * x_adj.trace_inner_product(&y_adj)
            - 4.0 * self.alpha * nx
            - 4.0 * self.beta * ny
            - kappa * kappa
    }

    /// Diagonal Freudenthal cubic map `t(u) = T(u, u, u)` satisfying
    /// `{t(u), v} = (1 / 2) D_v q(u)` for every `v = (gamma, delta, z, w)` in `M(J_3(O))`.
    ///
    /// Matching the symplectic pairing `{u, v} = alpha * delta - beta * gamma + Tr(x, w) - Tr(y, z)`
    /// against the directional derivative `(1 / 2) D_v q(u)` yields
    /// (`kappa = alpha * beta - Tr(x, y)`):
    /// - `alpha' = -2 N(y) - alpha * kappa`
    /// - `beta'  =  2 N(x) + beta * kappa`
    /// - `x'     =  2 (x^# x y) - 2 beta y^# + kappa * x`
    /// - `y'     =  2 alpha x^# - 2 (y^# x x) - kappa * y`
    ///
    /// Source: Brown (1969), Sec. 4.
    pub fn cubic_map(&self) -> Self {
        let x_adj = albert_adjoint(&self.x);
        let y_adj = albert_adjoint(&self.y);
        let nx = albert_cubic_norm(&self.x);
        let ny = albert_cubic_norm(&self.y);
        let kappa = self.alpha * self.beta - self.x.trace_inner_product(&self.y);

        let alpha_p = -2.0 * ny - self.alpha * kappa;
        let beta_p = 2.0 * nx + self.beta * kappa;
        let x_p = albert_add(
            &albert_sub(
                &albert_scale(2.0, &albert_cross(&x_adj, &self.y)),
                &albert_scale(2.0 * self.beta, &y_adj),
            ),
            &albert_scale(kappa, &self.x),
        );
        let y_p = albert_sub(
            &albert_sub(
                &albert_scale(2.0 * self.alpha, &x_adj),
                &albert_scale(2.0, &albert_cross(&y_adj, &self.x)),
            ),
            &albert_scale(kappa, &self.y),
        );
        Self {
            alpha: alpha_p,
            beta: beta_p,
            x: x_p,
            y: y_p,
        }
    }

    /// Totally symmetric trilinear product `T(u, v, w)` obtained by polarizing `t(u) = T(u, u, u)`:
    /// `6 T(u, v, w) = t(u+v+w) - t(u+v) - t(v+w) - t(w+u) + t(u) + t(v) + t(w)`.
    pub fn triple_product(u: &Self, v: &Self, w: &Self) -> Self {
        let uv = u.add(v);
        let vw = v.add(w);
        let wu = w.add(u);
        let uvw = uv.add(w);
        let sum = uvw
            .cubic_map()
            .sub(&uv.cubic_map())
            .sub(&vw.cubic_map())
            .sub(&wu.cubic_map())
            .add(&u.cubic_map())
            .add(&v.cubic_map())
            .add(&w.cubic_map());
        sum.scale(1.0 / 6.0)
    }

    /// Inner derivation `Phi_{u, v}(w) = T(u, v, w) + (1 / 6) ({u, w} v + {v, w} u)` of the
    /// Freudenthal triple system, generating the 133-dimensional Lie algebra `e_7`.
    ///
    /// With `{t(u), v} = (1 / 2) D_v q(u)` (one-sixth of Brown 1969's normalization), the
    /// `1 / 6` coefficient on the symplectic rank-2 term is the unique value for which
    /// `Phi_{u, v}` annihilates the quartic invariant `q` (`{t(w), Phi_{u, v}(w)} = 0`).
    pub fn inner_derivation(u: &Self, v: &Self, w: &Self) -> Self {
        let t = Self::triple_product(u, v, w);
        let s1 = u.symplectic_form(w) / 6.0;
        let s2 = v.symplectic_form(w) / 6.0;
        t.add(&v.scale(s1)).add(&u.scale(s2))
    }
}

/// Dimension summary for the 5-graded Kantor-Koecher-Tits construction of `e_8`
/// from `M(J_3(O))`: `g_{-2} (1) + g_{-1} (56) + g_0 (der(M) + R = 134) + g_{+1} (56) + g_{+2} (1)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FreudenthalGradingSummary {
    pub triple_space_dim: usize,
    pub inner_derivation_rank: usize,
    pub kkt_five_graded_dim: usize,
}

/// Measure the numerical rank of the span of inner derivations `Phi_{u, v} in End(M(J_3(O)))`
/// by assembling `56 x 56` matrices for `Phi_{e_i, e_j}` over a spanning subset of basis pairs
/// and taking SVD rank (singular values > `tol`).
///
/// The full inner derivation algebra of `M(J_3(O))` is `e_7` (`rank == 133`), yielding the
/// 5-graded `e_8` total dimension `1 + 56 + (133 + 1) + 56 + 1 = 248`.
pub fn measure_freudenthal_inner_derivation_rank(tol: f64) -> FreudenthalGradingSummary {
    let basis: Vec<FreudenthalElement> = (0..56).map(FreudenthalElement::basis).collect();

    // Every diagonal Jordan pair (e_i, e_j) generates a 3136-dim column in End(R^56).
    // Sampling all pairs where i <= j and either i < 12 or j < 12 or (i, j) span the
    // octonion off-diagonal blocks already spans all 133 generators; to be exhaustive without
    // redundant work, accumulate an orthonormal basis via modified Gram-Schmidt over all
    // 56 * 57 / 2 = 1,596 unordered basis pairs.
    let mut ortho: Vec<Vec<f64>> = Vec::with_capacity(140);
    for i in 0..56 {
        for j in i..56 {
            let mut col = vec![0.0f64; 56 * 56];
            for k in 0..56 {
                let img = FreudenthalElement::inner_derivation(&basis[i], &basis[j], &basis[k])
                    .coordinates();
                col[k * 56..(k + 1) * 56].copy_from_slice(&img);
            }
            // Two-pass modified Gram-Schmidt for numerical stability.
            for _ in 0..2 {
                for q in &ortho {
                    let dot: f64 = col.iter().zip(q.iter()).map(|(a, b)| a * b).sum();
                    if dot.abs() > 0.0 {
                        for (c, &qi) in col.iter_mut().zip(q.iter()) {
                            *c -= dot * qi;
                        }
                    }
                }
            }
            let norm = col.iter().map(|x| x * x).sum::<f64>().sqrt();
            if norm > tol {
                for c in &mut col {
                    *c /= norm;
                }
                ortho.push(col);
            }
        }
    }

    let rank = ortho.len();
    FreudenthalGradingSummary {
        triple_space_dim: 56,
        inner_derivation_rank: rank,
        kkt_five_graded_dim: 1 + 56 + (rank + 1) + 56 + 1,
    }
}

/// Measure the norm-multiplicativity defect `max | ||a x||^2 - ||a||^2 ||x||^2 |` on the
/// canonical `(n + 5)`-dimensional norm-multiplicative subspace of `A_n` (`n = 4` -> 9D in
/// sedenions `D = 16`, `n = 5` -> 10D in pathions `D = 32`), spanned by the octonion basis
/// `e_0..e_7` together with the adjoined units `e_8` (and `e_16` at `n = 5`), contrasted with
/// a generic element outside that subspace (`e_1 + e_10`) on the identical probe set of all
/// signed basis pairs `e_j +/- e_k` (`0 <= j < k < dim`) and a dense multi-coordinate vector.
pub fn check_norm_multiplicative_subspace_survival(level: usize) -> (f64, f64) {
    assert!(level == 4 || level == 5, "level must be 4 (A_4) or 5 (A_5)");
    let dim = 1usize << level;
    // Canonical (n + 5)-dimensional norm-multiplicative subspace basis indices:
    // {0, 1, 2, 3, 4, 5, 6, 7, 8} at n = 4 (dim 9) and +{16} at n = 5 (dim 10).
    let mut sub_indices: Vec<usize> = (0..8).collect();
    sub_indices.push(8);
    if level == 5 {
        sub_indices.push(16);
    }

    let mut a = vec![0.0f64; dim];
    for (slot, &idx) in sub_indices.iter().enumerate() {
        a[idx] = (slot as f64 + 1.0) * 0.25;
    }

    let mut a_bad = vec![0.0f64; dim];
    a_bad[1] = 1.0;
    a_bad[10] = 1.0;

    let max_defect = |lhs: &[f64]| -> f64 {
        let nlhs: f64 = lhs.iter().map(|v| v * v).sum();
        let mut worst = 0.0f64;
        for j in 0..dim {
            for k in (j + 1)..dim {
                for sign in [1.0f64, -1.0f64] {
                    let mut x = vec![0.0f64; dim];
                    x[j] = 1.0;
                    x[k] = sign;
                    let prod = cd_multiply(lhs, &x);
                    let nprod: f64 = prod.iter().map(|v| v * v).sum();
                    worst = worst.max((nprod - nlhs * 2.0).abs());
                }
            }
        }
        let x_dense: Vec<f64> = (0..dim)
            .map(|i| (i as f64 + 1.0) * 0.13 * if i % 2 == 0 { 1.0 } else { -1.0 })
            .collect();
        let nx_dense: f64 = x_dense.iter().map(|v| v * v).sum();
        let prod_dense = cd_multiply(lhs, &x_dense);
        let nprod_dense: f64 = prod_dense.iter().map(|v| v * v).sum();
        worst.max((nprod_dense - nlhs * nx_dense).abs())
    };

    (max_defect(&a), max_defect(&a_bad))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_albert(seed: f64) -> AlbertElement {
        let mut coords = [0.0f64; 27];
        for (i, c) in coords.iter_mut().enumerate() {
            *c = ((i as f64 + 1.0) * seed).sin();
        }
        AlbertElement::from_coordinates(coords)
    }

    fn sample_fts(seed: f64) -> FreudenthalElement {
        FreudenthalElement::new(
            (seed * 1.3).cos(),
            (seed * 2.1).sin(),
            sample_albert(seed * 0.7),
            sample_albert(seed * 1.9),
        )
    }

    #[test]
    fn test_albert_adjoint_and_cubic_norm_identity() {
        let x = sample_albert(0.618);
        let x_adj = albert_adjoint(&x);
        let x_adj_adj = albert_adjoint(&x_adj);
        let nx = albert_cubic_norm(&x);
        let rhs = albert_scale(nx, &x);
        for (a, b) in x_adj_adj.coordinates().iter().zip(rhs.coordinates().iter()) {
            assert!(
                (a - b).abs() < 1e-11,
                "(x^#)^# must equal N(x) x: {a} vs {b}"
            );
        }
    }

    #[test]
    fn test_symplectic_skew_symmetry_and_quartic_directional_derivative() {
        let u = sample_fts(0.41);
        let v = sample_fts(1.17);
        let w = sample_fts(2.03);

        // Skew-symmetry: {u, v} = -{v, u} and {u, u} = 0.
        assert!((u.symplectic_form(&v) + v.symplectic_form(&u)).abs() < 1e-12);
        assert!(u.symplectic_form(&u).abs() < 1e-12);

        // Verify {T(u, u, u), v} = (1 / 2) D_v q(u) by central finite difference.
        let eps = 1e-6;
        let dq = (u.add(&v.scale(eps)).quartic_invariant()
            - u.sub(&v.scale(eps)).quartic_invariant())
            / (2.0 * eps);
        let lhs = u.cubic_map().symplectic_form(&v);
        assert!(
            (lhs - 0.5 * dq).abs() < 1e-6,
            "{{t(u), v}} = {lhs}, (1/2) D_v q(u) = {}",
            0.5 * dq
        );

        // Verify total symmetry of {T(u, v, w), z} under swapping u and v.
        let z = sample_fts(3.29);
        let t1 = FreudenthalElement::triple_product(&u, &v, &w).symplectic_form(&z);
        let t2 = FreudenthalElement::triple_product(&v, &w, &u).symplectic_form(&z);
        let t3 = FreudenthalElement::triple_product(&u, &v, &z).symplectic_form(&w);
        assert!((t1 - t2).abs() < 1e-11);
        assert!((t1 - t3).abs() < 1e-11);
    }

    #[test]
    fn test_inner_derivation_preserves_symplectic_form_and_has_e7_rank_133() {
        let u = sample_fts(0.37);
        let v = sample_fts(1.42);
        let a = sample_fts(2.51);
        let b = sample_fts(3.11);
        let da = FreudenthalElement::inner_derivation(&u, &v, &a);
        let db = FreudenthalElement::inner_derivation(&u, &v, &b);
        let symp_deriv = da.symplectic_form(&b) + a.symplectic_form(&db);
        assert!(
            symp_deriv.abs() < 1e-10,
            "inner derivation must preserve symplectic form, got {symp_deriv}"
        );
        // Quartic E_7-invariance: D_{Phi_{u,v}(a)} q(a) = 2 {t(a), Phi_{u,v}(a)} = 0.
        let quartic_deriv = a.cubic_map().symplectic_form(&da);
        assert!(
            quartic_deriv.abs() < 1e-9,
            "inner derivation must preserve quartic invariant, got {quartic_deriv}"
        );

        let summary = measure_freudenthal_inner_derivation_rank(1e-7);
        assert_eq!(summary.triple_space_dim, 56);
        assert_eq!(summary.inner_derivation_rank, 133);
        assert_eq!(summary.kkt_five_graded_dim, 248);
    }

    #[test]
    fn test_norm_multiplicative_subspace_survival_at_a4_and_a5() {
        let (sub4, out4) = check_norm_multiplicative_subspace_survival(4);
        assert!(sub4 < 1e-12, "9D A_4 subspace defect {sub4}");
        assert!(
            out4 > 1.0,
            "outside A_4 subspace must break composition: {out4}"
        );

        let (sub5, out5) = check_norm_multiplicative_subspace_survival(5);
        assert!(sub5 < 1e-12, "10D A_5 subspace defect {sub5}");
        assert!(
            out5 > 1.0,
            "outside A_5 subspace must break composition: {out5}"
        );
    }
}
