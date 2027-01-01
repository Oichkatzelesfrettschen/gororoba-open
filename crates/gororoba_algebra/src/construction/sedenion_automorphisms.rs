// SPDX-License-Identifier: GPL-2.0-or-later
//! Tests of the sedenion basis convention and of Brown's order-3 automorphism.
//!
//! The tower convention of gororoba-math (`lean/GororobaMath/CayleyDickson/Tower.lean`) doubles by
//! (a, b)(c, d) = (a c - d* b, d a + b c*), with the top bit of a basis index selecting the
//! second half. The basis map to `cd_multiply` is e_p -> e_p for every index p.

use crate::construction::cayley_dickson::{cd_multiply, gourlay_epsilon, gourlay_psi};

const DIM: usize = 16;

fn basis(p: usize) -> Vec<f64> {
    let mut x = vec![0.0; DIM];
    x[p] = 1.0;
    x
}

fn conjugate(x: &[f64]) -> Vec<f64> {
    if x.len() == 1 {
        return x.to_vec();
    }
    let (a, b) = x.split_at(x.len() / 2);
    let mut out = conjugate(a);
    out.extend(b.iter().map(|c| -c));
    out
}

/// The product of `Tower.mk_mul_mk`, written from the pair formula.
fn tower_mul(x: &[f64], y: &[f64]) -> Vec<f64> {
    if x.len() == 1 {
        return vec![x[0] * y[0]];
    }
    let half = x.len() / 2;
    let (a, b) = x.split_at(half);
    let (c, d) = y.split_at(half);
    let mut out: Vec<f64> = tower_mul(a, c)
        .iter()
        .zip(tower_mul(&conjugate(d), b))
        .map(|(l, r)| l - r)
        .collect();
    out.extend(
        tower_mul(d, a)
            .iter()
            .zip(tower_mul(b, &conjugate(c)))
            .map(|(l, r)| l + r),
    );
    out
}

#[test]
fn cd_multiply_agrees_with_the_tower_on_every_sedenion_basis_pair() {
    for p in 0..DIM {
        for q in 0..DIM {
            assert_eq!(
                cd_multiply(&basis(p), &basis(q)),
                tower_mul(&basis(p), &basis(q))
            );
        }
    }
}

/// An element r + sqrt(3) s with integer vectors r and s.
#[derive(Clone, PartialEq, Debug)]
struct Surd(Vec<f64>, Vec<f64>);

fn add(x: &[f64], y: &[f64], scale: f64) -> Vec<f64> {
    x.iter().zip(y).map(|(a, b)| a + scale * b).collect()
}

fn surd_mul(x: &Surd, y: &Surd) -> Surd {
    Surd(
        add(&cd_multiply(&x.0, &y.0), &cd_multiply(&x.1, &y.1), 3.0),
        add(&cd_multiply(&x.0, &y.1), &cd_multiply(&x.1, &y.0), 1.0),
    )
}

/// Twice the image of e_p under the order-3 map psi of Brown, "On generalized Cayley-Dickson
/// algebras", Pacific J. Math. 20 (1967), Section 2, at gamma = -1 and beta = sqrt(3); the proof of
/// `sedenion_automorphisms` in gororoba-math composes with the same rotation. psi fixes e_0 and e_8
/// and rotates each plane (e_i, e_{i+8}), 1 <= i <= 7, by 120 degrees.
fn twice_psi(p: usize) -> Surd {
    let mut r = vec![0.0; DIM];
    let mut s = vec![0.0; DIM];
    match p {
        0 | 8 => r[p] = 2.0,
        1..=7 => {
            r[p] = -1.0;
            s[p + 8] = -1.0;
        }
        _ => {
            r[p] = -1.0;
            s[p - 8] = 1.0;
        }
    }
    Surd(r, s)
}

/// Applies the linear map whose value on e_p is `column(p)`. With `column` twice psi, the result is
/// 2 psi(x).
fn apply(column: &dyn Fn(usize) -> Surd, x: &Surd) -> Surd {
    let mut out = Surd(vec![0.0; DIM], vec![0.0; DIM]);
    for p in 0..DIM {
        let Surd(r, s) = column(p);
        out.0 = add(&add(&out.0, &r, x.0[p]), &s, 3.0 * x.1[p]);
        out.1 = add(&add(&out.1, &s, x.0[p]), &r, x.1[p]);
    }
    out
}

fn integral(x: Vec<f64>) -> Surd {
    Surd(x, vec![0.0; DIM])
}

fn scaled(x: &[f64], scale: f64) -> Vec<f64> {
    x.iter().map(|c| scale * c).collect()
}

/// Whether f(e_p) f(e_q) = f(e_p e_q) on all 256 basis pairs, for the map f with 2 f(e_p) equal to
/// `column(p)`.
fn is_multiplicative(column: &dyn Fn(usize) -> Surd) -> bool {
    (0..DIM).all(|p| {
        (0..DIM).all(|q| {
            // 4 f(e_p) f(e_q) = 2 (2 f(e_p e_q)), read from the whole product.
            let product = cd_multiply(&basis(p), &basis(q));
            surd_mul(&column(p), &column(q)) == apply(column, &integral(scaled(&product, 2.0)))
        })
    })
}

/// epsilon(a + b e_8) = a - b e_8.
fn epsilon(x: &[f64]) -> Vec<f64> {
    let mut out = x.to_vec();
    out[8..].iter_mut().for_each(|c| *c = -*c);
    out
}

#[test]
fn brown_order_three_map_is_an_automorphism_of_order_three() {
    assert!(is_multiplicative(&twice_psi));
    for p in 0..DIM {
        let cube = apply(&twice_psi, &apply(&twice_psi, &twice_psi(p)));
        assert_eq!(cube, integral(scaled(&basis(p), 8.0)));
        let fixed = integral(scaled(&basis(p), 2.0));
        assert_eq!(twice_psi(p) == fixed, p == 0 || p == 8);
    }
}

#[test]
fn reversing_the_rotation_of_one_plane_breaks_multiplicativity() {
    // The plane (e_1, e_9) turns against the other six.
    let reversed = |p: usize| {
        let Surd(r, s) = twice_psi(p);
        let s = if p == 1 || p == 9 {
            scaled(&s, -1.0)
        } else {
            s
        };
        Surd(r, s)
    };
    assert!(!is_multiplicative(&reversed));
}

#[test]
fn the_doubling_reflection_swaps_the_two_rotated_octonion_copies() {
    for p in 0..DIM {
        for q in 0..DIM {
            assert_eq!(
                cd_multiply(&epsilon(&basis(p)), &epsilon(&basis(q))),
                epsilon(&cd_multiply(&basis(p), &basis(q)))
            );
        }
        // epsilon psi = psi^2 epsilon, both sides times four.
        let Surd(r, s) = twice_psi(p);
        let left = Surd(scaled(&epsilon(&r), 2.0), scaled(&epsilon(&s), 2.0));
        let reflected = integral(epsilon(&basis(p)));
        assert_eq!(apply(&twice_psi, &apply(&twice_psi, &reflected)), left);
    }
    // O is the span of e_0, ..., e_7, and epsilon fixes its basis.
    for p in 0..8 {
        assert_eq!(epsilon(&basis(p)), basis(p));
    }
    // psi(e_1) and psi^2(e_1) have a part outside O. With psi^3 = id, tested above, the images
    // of O under the three powers of psi are three distinct subspaces.
    let once = twice_psi(1);
    let twice = apply(&twice_psi, &once);
    for image in [once, twice] {
        assert!(image.0[8..].iter().chain(&image.1[8..]).any(|c| *c != 0.0));
    }
}

#[test]
fn twice_psi_and_epsilon_agree_with_the_gourlay_maps_of_cd_kernel() {
    for p in 0..DIM {
        let mut v = [0.0; DIM];
        v[p] = 1.0;
        let Surd(r, s) = twice_psi(p);
        let image = gourlay_psi(&v);
        for i in 0..DIM {
            assert!((image[i] - (r[i] + 3.0_f64.sqrt() * s[i]) / 2.0).abs() < 1e-12);
        }
        assert_eq!(gourlay_epsilon(&v).to_vec(), epsilon(&v));
    }
}
