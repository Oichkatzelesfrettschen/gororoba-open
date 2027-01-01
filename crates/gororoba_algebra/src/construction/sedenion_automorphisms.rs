//! Tests of the sedenion basis convention and of Brown's order-3 automorphism.
//!
//! The tower convention of gororoba-math (`lean/GororobaMath/CayleyDickson/Tower.lean`) doubles by
//! (a, b)(c, d) = (a c - d* b, d a + b c*), with the top bit of a basis index selecting the
//! second half. The basis map to `cd_multiply` is e_p -> e_p for every index p.

use crate::construction::cayley_dickson::cd_multiply;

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

/// Four times psi(psi(psi(e_p))) is eight times e_p, applied one column at a time.
fn twice_psi_of(x: &Surd) -> Surd {
    let mut out = Surd(vec![0.0; DIM], vec![0.0; DIM]);
    for p in 0..DIM {
        let Surd(r, s) = twice_psi(p);
        out.0 = add(&add(&out.0, &r, x.0[p]), &s, 3.0 * x.1[p]);
        out.1 = add(&add(&out.1, &s, x.0[p]), &r, x.1[p]);
    }
    out
}

#[test]
fn brown_order_three_map_is_an_automorphism_of_order_three() {
    for p in 0..DIM {
        for q in 0..DIM {
            // e_p e_q = sign e_k, so 4 psi(e_p) psi(e_q) = 2 sign (2 psi(e_k)).
            let product = cd_multiply(&basis(p), &basis(q));
            let k = p ^ q;
            let scale = 2.0 * product[k];
            let Surd(r, s) = twice_psi(k);
            let expected = Surd(
                r.iter().map(|c| scale * c).collect(),
                s.iter().map(|c| scale * c).collect(),
            );
            assert_eq!(surd_mul(&twice_psi(p), &twice_psi(q)), expected);
        }
        let cube = twice_psi_of(&twice_psi_of(&twice_psi(p)));
        let eight = basis(p).iter().map(|c| 8.0 * c).collect();
        assert_eq!(cube, Surd(eight, vec![0.0; DIM]));
        let fixed = Surd(basis(p).iter().map(|c| 2.0 * c).collect(), vec![0.0; DIM]);
        assert_eq!(twice_psi(p) == fixed, p == 0 || p == 8);
    }
}

#[test]
fn the_doubling_reflection_swaps_the_two_rotated_octonion_copies() {
    // epsilon(a + b e_8) = a - b e_8 fixes the span O of e_0, ..., e_7. It sends psi(e_p) to
    // psi^2(e_p) for p < 8, so it swaps psi(O) and psi^2(O).
    let epsilon = |x: &[f64]| -> Vec<f64> {
        let mut out = x.to_vec();
        out[8..].iter_mut().for_each(|c| *c = -*c);
        out
    };
    for p in 0..8 {
        let Surd(r, s) = twice_psi(p);
        let reflected = Surd(
            epsilon(&r).iter().map(|c| 2.0 * c).collect(),
            epsilon(&s).iter().map(|c| 2.0 * c).collect(),
        );
        assert_eq!(twice_psi_of(&twice_psi(p)), reflected);
    }
}
