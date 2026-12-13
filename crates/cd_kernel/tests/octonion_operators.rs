// SPDX-License-Identifier: GPL-2.0-or-later
//! Separate the associator maps from the inner derivations in C-337.
//! Every term sends e_x to a multiple of e_(a xor b xor x).

use cd_kernel::cayley_dickson::cd_basis_mul_sign;
use num_rational::BigRational;
use num_traits::Zero;

const DIM: usize = 8;
type Column = [i64; DIM];

fn s(i: usize, j: usize) -> i64 {
    i64::from(cd_basis_mul_sign(DIM, i, j))
}

fn bracket(i: usize, j: usize) -> i64 {
    s(i, j) - s(j, i)
}

fn operators(a: usize, b: usize, x: usize) -> (i64, i64) {
    let ll = s(b, x) * s(a, b ^ x) - s(a, x) * s(b, a ^ x);
    let lr = s(x, b) * s(a, x ^ b) - s(a, x) * s(a ^ x, b);
    let rr = s(x, b) * s(x ^ b, a) - s(x, a) * s(x ^ a, b);
    let original = ll - bracket(a, b) * s(a ^ b, x);
    let inner = ll + lr + rr;
    let assoc = s(a, b) * s(a ^ b, x) - s(b, x) * s(a, b ^ x);
    assert_eq!(original, -2 * assoc);
    assert_eq!(inner, bracket(a, b) * bracket(a ^ b, x) - 3 * assoc);
    (original, inner)
}

fn leibniz(p: usize, d: &Column) -> bool {
    (0..DIM)
        .all(|i| (0..DIM).all(|j| s(i, j) * d[i ^ j] == d[i] * s(i ^ p, j) + d[j] * s(i, j ^ p)))
}

// Each equation contributes up to three coefficients, which can coincide.
fn constraint_rank(p: usize) -> usize {
    let mut rows = Vec::new();
    for i in 0..DIM {
        for j in 0..DIM {
            let mut row = [0; DIM];
            row[i ^ j] += s(i, j);
            row[i] -= s(i ^ p, j);
            row[j] -= s(i, j ^ p);
            rows.push(row);
        }
    }
    rank(&rows)
}

// Arbitrary precision avoids growth limits during exact elimination.
fn rank(columns: &[Column]) -> usize {
    let mut pivots: Vec<(usize, [BigRational; DIM])> = Vec::new();
    for column in columns {
        let mut row = column.map(|v| BigRational::from_integer(v.into()));
        for (k, pivot) in &pivots {
            let factor = &row[*k] / &pivot[*k];
            for (entry, value) in row.iter_mut().zip(pivot) {
                *entry -= &factor * value;
            }
        }
        if let Some(k) = row.iter().position(|entry| !entry.is_zero()) {
            pivots.push((k, row));
        }
    }
    pivots.len()
}

#[test]
fn octonion_associators_and_inner_derivations() {
    for a in 0..DIM {
        for b in 0..DIM {
            for x in 0..DIM {
                operators(a, b, x);
            }
        }
    }
    assert_eq!(constraint_rank(0), DIM);
    let mut ranks = (0, 0);
    for p in 1..DIM {
        let mut original = Vec::new();
        let mut inner = Vec::new();
        for a in 1..DIM {
            let b = a ^ p;
            if a >= b {
                continue;
            }
            let old = std::array::from_fn(|x| operators(a, b, x).0);
            let new = std::array::from_fn(|x| operators(a, b, x).1);
            assert!(!leibniz(p, &old), "old operator for {a}, {b}");
            assert!(leibniz(p, &new), "inner derivation for {a}, {b}");
            original.push(old);
            inner.push(new);
        }
        assert_eq!(original.len(), 3);
        let pair = (rank(&original), rank(&inner));
        assert_eq!(pair, (3, 2), "shift {p}");
        assert_eq!(pair.1 + constraint_rank(p), DIM, "shift {p}");
        original.extend(inner);
        assert_eq!(rank(&original), pair.0, "joint span for shift {p}");
        ranks.0 += pair.0;
        ranks.1 += pair.1;
    }
    // Distinct shifts have disjoint matrix supports.
    assert_eq!(ranks, (21, 14));
}
