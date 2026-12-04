// SPDX-License-Identifier: GPL-2.0-or-later
//
//! Reproduction of the common A_5 / A_6 corpus with the crate's own Cayley-Dickson product.
//!
//! Record: `docs/evidence/a5-common-corpus/corpus.json` of gororoba-quantum, schema
//! `a5-common-corpus/1`, sha256 `818120f5ea6e416a23316038fca6d8567086ba60bac07fafde33414ff1915416`,
//! ledger row A5-747 of that repository, on its main branch at commit
//! `97d629edefec66f1e4c9219d000fc49ba019f562`,
//! vendored byte for byte as `tests/data/a5_common_corpus.json`. The coefficient field is Q; every
//! computation below is exact integer arithmetic (i128 elimination, i64 products), with no float.
//!
//! Reproduced from the record:
//! 1. the sign tables of A_5 and A_6 (`cd_basis_mul_sign` at dimensions 32 and 64);
//! 2. the eight signed products (`IntegralCdElement::mul_exact`);
//! 3. left and right nullities of the seven operands, the reduced kernel bases (zero product in A_5 and
//!    in the embedding in A_6, rank equal to the nullity);
//! 4. the twin control: kernel sameness and Gram traces Tr(L^T L) of every recorded scalar-mutation cell;
//! 5. the rejecting controls: the indefinite twist moves the kernel and keeps trace 64; the negated sign of
//!    e_1 e_10 gives left nullity 9; a record with one sign bit changed and a kernel vector with one
//!    coordinate changed are both detected;
//! 6. `cd_basis_mul_sign` equals the sign of the recursive `cd_multiply` on every pair of basis elements at
//!    dimensions 32 and 64; `tests/proof_extraction_fidelity.rs` compares `cd_multiply` with a transcription
//!    of the Rocq `cd_mul` recurrence.
//!
//! Not reproduced: the Python producer, its python-flint rank cross-check, the Lean statement
//! `mutMul_eq_zero_iff`, and any claim beyond these finite exact cases.

use cd_kernel::cayley_dickson::{IntegralCdElement, cd_basis_mul_sign};
use cd_kernel::cd_multiply;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const CORPUS: &str = include_str!("data/a5_common_corpus.json");
const CORPUS_SHA256: &str = "818120f5ea6e416a23316038fca6d8567086ba60bac07fafde33414ff1915416";
const A5: usize = 32;
const A6: usize = 64;

type Mat = Vec<Vec<i128>>;
type Terms = BTreeMap<usize, i128>;

fn record() -> Value {
    serde_json::from_str(CORPUS).expect("the vendored corpus parses as JSON")
}

fn plain(dim: usize, p: usize, q: usize) -> i32 {
    cd_basis_mul_sign(dim, p, q)
}

/// The sign of e_1 e_10 negated, as in the record's mutant.
fn flipped(dim: usize, p: usize, q: usize) -> i32 {
    let sign = cd_basis_mul_sign(dim, p, q);
    if (p, q) == (1, 10) { -sign } else { sign }
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn as_i128(value: &Value) -> i128 {
    match value {
        Value::String(text) => text.parse().expect("integer string"),
        other => i128::from(other.as_i64().expect("integer")),
    }
}

fn terms_of(value: &Value) -> Terms {
    value
        .as_object()
        .expect("terms object")
        .iter()
        .map(|(key, coeff)| (key.parse().expect("index"), as_i128(coeff)))
        .collect()
}

fn vector(dim: usize, terms: &Terms) -> Vec<i128> {
    let mut out = vec![0; dim];
    for (&index, &coeff) in terms {
        out[index] = coeff;
    }
    out
}

/// Left multiplication matrix: column j is x e_j.
fn left(dim: usize, x: &[i128], sign: fn(usize, usize, usize) -> i32) -> Mat {
    let mut rows = vec![vec![0i128; dim]; dim];
    for (p, &a) in x.iter().enumerate().filter(|(_, a)| **a != 0) {
        for j in 0..dim {
            rows[p ^ j][j] += i128::from(sign(dim, p, j)) * a;
        }
    }
    rows
}

/// Right multiplication matrix: column j is e_j x.
fn right(dim: usize, x: &[i128], sign: fn(usize, usize, usize) -> i32) -> Mat {
    let mut rows = vec![vec![0i128; dim]; dim];
    for (p, &a) in x.iter().enumerate().filter(|(_, a)| **a != 0) {
        for j in 0..dim {
            rows[j ^ p][j] += i128::from(sign(dim, j, p)) * a;
        }
    }
    rows
}

/// Matrix of 2 den times the twisted product (xy + yx)/2 + Q((xy - yx)/2) with Q = diag(num / den):
/// entry (i, j) is den (L + R) + num_i (L - R).
fn twisted_scaled(x: &[i128], num: &[i128], den: i128) -> Mat {
    let (l, r) = (left(A5, x, plain), right(A5, x, plain));
    (0..A5)
        .map(|i| {
            (0..A5)
                .map(|j| den * (l[i][j] + r[i][j]) + num[i] * (l[i][j] - r[i][j]))
                .collect()
        })
        .collect()
}

/// Exact rank over Q by integer elimination; each row is divided by its content after every step and
/// every product is checked, so an overflow stops the test.
fn rank(rows: &[Vec<i128>]) -> usize {
    let mut work = rows.to_vec();
    let width = work.first().map_or(0, Vec::len);
    let mut done = 0;
    for col in 0..width {
        let Some(found) = (done..work.len()).find(|&i| work[i][col] != 0) else {
            continue;
        };
        work.swap(done, found);
        let pivot_row = work[done].clone();
        let pivot = pivot_row[col];
        for row in work.iter_mut().skip(done + 1) {
            let factor = row[col];
            if factor == 0 {
                continue;
            }
            let g = gcd(pivot, factor);
            let (a, b) = (pivot / g, factor / g);
            for (cell, &lead) in row.iter_mut().zip(&pivot_row) {
                *cell = a
                    .checked_mul(*cell)
                    .and_then(|u| b.checked_mul(lead).and_then(|v| u.checked_sub(v)))
                    .expect("i128 overflow in exact elimination");
            }
            let content = row.iter().fold(0, |acc, &v| gcd(acc, v));
            if content > 1 {
                row.iter_mut().for_each(|v| *v /= content);
            }
        }
        done += 1;
    }
    done
}

fn nullity(rows: &[Vec<i128>]) -> usize {
    rows.len() - rank(rows)
}

fn element<const D: usize>(v: &[i128]) -> IntegralCdElement<D> {
    let coords: Vec<i64> = v
        .iter()
        .map(|&c| i64::try_from(c).expect("coordinate fits i64"))
        .collect();
    IntegralCdElement::new(coords.try_into().expect("length equals D")).expect("valid dimension")
}

fn product(dim: usize, x: &[i128], y: &[i128]) -> Vec<i128> {
    let coords = match dim {
        A5 => element::<A5>(x)
            .mul_exact(&element::<A5>(y))
            .expect("no overflow")
            .coords()
            .to_vec(),
        A6 => element::<A6>(x)
            .mul_exact(&element::<A6>(y))
            .expect("no overflow")
            .coords()
            .to_vec(),
        other => panic!("dimension {other} is outside the corpus"),
    };
    coords.into_iter().map(i128::from).collect()
}

/// Parse "n" or "n/d" into (n, d) with d > 0.
fn fraction(text: &str) -> (i128, i128) {
    match text.split_once('/') {
        Some((n, d)) => (
            n.parse().expect("numerator"),
            d.parse().expect("denominator"),
        ),
        None => (text.parse().expect("integer"), 1),
    }
}

/// Observed (kernel equals that of the plain product, trace as numerator and denominator) of one twin cell.
fn twin_cell(operand: &Terms, label: &str) -> (bool, (i128, i128)) {
    let x = vector(A5, operand);
    let (num, den) = if label == "indefinite" {
        let mut num = vec![1i128; A5];
        num[10] = -1;
        (num, 1)
    } else {
        let (a, b) = fraction(label);
        (vec![a; A5], b)
    };
    let plain_left = left(A5, &x, plain);
    let mutated = twisted_scaled(&x, &num, den);
    let (r1, r2) = (rank(&plain_left), rank(&mutated));
    let stacked: Mat = plain_left.iter().chain(&mutated).cloned().collect();
    let same = r1 == r2 && r2 == rank(&stacked);
    let squares: i128 = mutated.iter().flatten().map(|v| v * v).sum();
    let denominator = 4 * den * den;
    let g = gcd(squares, denominator);
    (same, (squares / g, denominator / g))
}

fn first_sign_difference(dim: usize, rows: &Value) -> Option<(usize, usize)> {
    let rows = rows.as_array().expect("sign rows");
    assert_eq!(rows.len(), dim);
    for (p, row) in rows.iter().enumerate() {
        let bits = u128::from_str_radix(row.as_str().expect("hex row"), 16).expect("hex");
        for q in 0..dim {
            let recorded_negative = (bits >> q) & 1 == 1;
            if (plain(dim, p, q) == -1) != recorded_negative {
                return Some((p, q));
            }
        }
    }
    None
}

#[test]
fn corpus_bytes_match_pinned_digest() {
    let digest = Sha256::digest(CORPUS.as_bytes());
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, CORPUS_SHA256);
    assert_eq!(record()["schema"], "a5-common-corpus/1");
}

#[test]
fn sign_tables_match_record() {
    let rec = record();
    for (dim, key) in [(A5, "a5_sign_rows"), (A6, "a6_sign_rows")] {
        let first = first_sign_difference(dim, &rec[key]);
        assert_eq!(first, None, "first differing (p, q) of {key}");
    }
}

#[test]
fn signed_products_match_record() {
    let rec = record();
    let products = rec["products"].as_array().expect("products");
    assert_eq!(products.len(), 8);
    for entry in products {
        let dim = usize::try_from(entry["dim"].as_u64().expect("dim")).expect("dim fits");
        let x = vector(dim, &terms_of(&entry["x"]));
        let y = vector(dim, &terms_of(&entry["y"]));
        let observed: Terms = product(dim, &x, &y)
            .into_iter()
            .enumerate()
            .filter(|(_, c)| *c != 0)
            .collect();
        assert_eq!(
            observed,
            terms_of(&entry["product"]),
            "product in dimension {dim}"
        );
    }
}

#[test]
fn kernel_ranks_and_bases_match_record() {
    let rec = record();
    let operands = rec["operands"].as_object().expect("operands");
    assert_eq!(operands.len(), 7);
    for (name, row) in operands {
        let terms = terms_of(&row["terms"]);
        let x = vector(A5, &terms);
        let recorded_left = row["left_nullity"].as_u64().expect("left nullity") as usize;
        let recorded_right = row["right_nullity"].as_u64().expect("right nullity") as usize;
        assert_eq!(
            nullity(&left(A5, &x, plain)),
            recorded_left,
            "left nullity of {name}"
        );
        assert_eq!(
            nullity(&right(A5, &x, plain)),
            recorded_right,
            "right nullity of {name}"
        );
        let basis: Vec<Vec<i128>> = row["kernel_basis"]
            .as_array()
            .expect("basis")
            .iter()
            .map(|v| v.as_array().expect("vector").iter().map(as_i128).collect())
            .collect();
        assert_eq!(basis.len(), recorded_left, "basis size of {name}");
        assert_eq!(rank(&basis), recorded_left, "basis rank of {name}");
        let embedded = vector(A6, &terms);
        for y in &basis {
            assert!(
                product(A5, &x, y).iter().all(|c| *c == 0),
                "x y = 0 in A_5 at {name}"
            );
            let mut wide = y.clone();
            wide.resize(A6, 0);
            assert!(
                product(A6, &embedded, &wide).iter().all(|c| *c == 0),
                "x y = 0 in A_6 at {name}"
            );
        }
    }
}

#[test]
fn twin_cells_match_record() {
    let rec = record();
    let twin = rec["twin"].as_object().expect("twin");
    assert_eq!(twin.len(), 15);
    for (key, cell) in twin {
        let (name, label) = key.rsplit_once(" t=").expect("cell key");
        let operand = terms_of(&rec["operands"][name]["terms"]);
        let (same, (n, d)) = twin_cell(&operand, label);
        let recorded = fraction(cell["gram_trace"].as_str().expect("trace"));
        assert_eq!(
            same,
            cell["same_left_kernel"].as_bool().expect("flag"),
            "kernel at {key}"
        );
        assert_eq!((n, d), recorded, "Gram trace at {key}");
    }
    let e1_e10 = terms_of(&rec["operands"]["e1+e10"]["terms"]);
    assert_eq!(twin_cell(&e1_e10, "1/2").1, (19, 1));
    assert_eq!(twin_cell(&e1_e10, "2").1, (244, 1));
    assert_eq!(twin_cell(&e1_e10, "1").1, (64, 1));
}

#[test]
fn rejecting_controls_reject() {
    let rec = record();
    let e1_e10 = terms_of(&rec["operands"]["e1+e10"]["terms"]);
    let (same, trace) = twin_cell(&e1_e10, "indefinite");
    assert!(
        !same,
        "the indefinite twist moves the left kernel of e_1 + e_10"
    );
    assert_eq!(trace, (64, 1));
    let x = vector(A5, &e1_e10);
    let mutant = nullity(&left(A5, &x, flipped));
    assert_eq!(mutant, 9);
    assert_eq!(
        mutant,
        rec["mutant_e1e10_sign_left_nullity"]
            .as_u64()
            .expect("nullity") as usize
    );
}

#[test]
fn tampered_records_are_detected() {
    let mut rec = record();
    let row = rec["a5_sign_rows"][1]
        .as_str()
        .expect("hex row")
        .to_owned();
    let (head, tail) = row.split_at(row.len() - 1);
    let flipped_digit = u8::from_str_radix(tail, 16).expect("hex digit") ^ 1;
    rec["a5_sign_rows"][1] = Value::String(format!("{head}{flipped_digit:x}"));
    assert_eq!(
        first_sign_difference(A5, &rec["a5_sign_rows"]),
        Some((1, 0))
    );

    let rec = record();
    let operand = &rec["operands"]["e1+e10"];
    let x = vector(A5, &terms_of(&operand["terms"]));
    let mut y: Vec<i128> = operand["kernel_basis"][0]
        .as_array()
        .expect("vector")
        .iter()
        .map(as_i128)
        .collect();
    assert!(product(A5, &x, &y).iter().all(|c| *c == 0));
    y[0] += 1;
    assert!(product(A5, &x, &y).iter().any(|c| *c != 0));
}

#[test]
fn sign_function_matches_recursive_product_on_basis_pairs() {
    for dim in [A5, A6] {
        for p in 0..dim {
            for q in 0..dim {
                let mut a = vec![0.0f64; dim];
                let mut b = vec![0.0f64; dim];
                a[p] = 1.0;
                b[q] = 1.0;
                let c = cd_multiply(&a, &b);
                for (i, value) in c.iter().enumerate() {
                    let want = if i == p ^ q {
                        f64::from(plain(dim, p, q))
                    } else {
                        0.0
                    };
                    assert!(
                        (value - want).abs() < 0.5,
                        "e_{p} e_{q} at coordinate {i} in dimension {dim}"
                    );
                }
            }
        }
    }
}
