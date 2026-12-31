// SPDX-License-Identifier: GPL-2.0-or-later
//! Exact counts over the signatures of the Cayley-Dickson doubling, one sign of `CdSignature` for each level.

use super::*;

/// Every signature with the given number of doublings; bit `level` of the index is set where that sign is +1.
fn all_signatures(levels: usize) -> Vec<CdSignature> {
    (0..1_usize << levels)
        .map(|bits| {
            let gammas: Vec<i32> = (0..levels)
                .map(|level| if bits >> level & 1 == 1 { 1 } else { -1 })
                .collect();
            CdSignature::from_gammas(&gammas)
        })
        .collect()
}

fn sign(sig: &CdSignature, p: usize, q: usize) -> i32 {
    cd_basis_mul_sign_split(sig.dim(), p, q, sig)
}

fn basis_squares(sig: &CdSignature) -> Vec<i32> {
    (0..sig.dim()).map(|k| sign(sig, k, k)).collect()
}

/// Two different imaginary units anticommute, so no signature of dimension 4 or more commutes.
fn assert_imaginary_units_anticommute(sig: &CdSignature) {
    for p in 1..sig.dim() {
        for q in (p + 1)..sig.dim() {
            assert_eq!(sign(sig, p, q), -sign(sig, q, p), "{sig:?} e{p} e{q}");
        }
    }
}

/// Ordered pairs with (e_i + s e_j)(e_k + t e_l) = 0 for i < j, k < l and signs s, t.
///
/// The product has its terms on i^k, j^l, i^l and j^k; they cancel in pairs only where i^j = k^l.
fn two_blade_zero_products(sig: &CdSignature) -> usize {
    let dim = sig.dim();
    let mut count = 0;
    for key in 1..dim {
        let blades: Vec<(usize, usize)> = (0..dim)
            .map(|i| (i, i ^ key))
            .filter(|(i, j)| i < j)
            .collect();
        for &(i, j) in &blades {
            for &(k, l) in &blades {
                for s in [1, -1] {
                    for t in [1, -1] {
                        let first = sign(sig, i, k) + s * t * sign(sig, j, l);
                        let second = t * sign(sig, i, l) + s * sign(sig, j, k);
                        count += usize::from(first == 0 && second == 0);
                    }
                }
            }
        }
    }
    count
}

fn zero_products_by_signature(levels: usize) -> Vec<usize> {
    all_signatures(levels)
        .iter()
        .map(two_blade_zero_products)
        .collect()
}

#[test]
fn test_quaternion_family_commutativity_census() {
    all_signatures(2)
        .iter()
        .for_each(assert_imaginary_units_anticommute);
}

#[test]
fn test_all_signatures_dim8_commutativity() {
    all_signatures(3)
        .iter()
        .for_each(assert_imaginary_units_anticommute);
}

#[test]
fn test_all_signatures_dim16_commutativity() {
    all_signatures(4)
        .iter()
        .for_each(assert_imaginary_units_anticommute);
}

#[test]
fn test_all_signatures_dim32_commutativity() {
    all_signatures(5)
        .iter()
        .for_each(assert_imaginary_units_anticommute);
}

#[test]
fn test_split_quaternion_signature_and_products() {
    let split = CdSignature::split(4);
    assert_eq!(basis_squares(&split), [1, 1, 1, -1]);
    assert_eq!((sign(&split, 1, 2), sign(&split, 2, 1)), (1, -1));
    for (gammas, squares) in [
        ([-1, -1], [1, -1, -1, -1]),
        ([-1, 1], [1, -1, 1, 1]),
        ([1, -1], [1, 1, -1, 1]),
    ] {
        assert_eq!(basis_squares(&CdSignature::from_gammas(&gammas)), squares);
    }
}

#[test]
fn test_split_octonion_basis_squares_signature() {
    let squares = basis_squares(&CdSignature::split(8));
    assert_eq!(squares, [1, 1, 1, -1, 1, -1, -1, 1]);
}

#[test]
fn test_negative_sign_fraction_split_octonion_and_sedenion() {
    let negative = |sig: &CdSignature| {
        let dim = sig.dim();
        (0..dim * dim)
            .filter(|n| sign(sig, n / dim, n % dim) == -1)
            .count()
    };
    assert_eq!(negative(&CdSignature::split(8)), 24);
    assert_eq!(negative(&CdSignature::standard(16)), 120);
}

#[test]
fn test_zero_divisor_count_by_signature_dim4_dim8() {
    assert_eq!(zero_products_by_signature(2), [0, 16, 16, 16]);
    let mut octonions = [128; 8];
    octonions[0] = 0;
    assert_eq!(zero_products_by_signature(3), octonions);
}

/// The last sign decides between 976 and 1072, and three +1 signs give fewer pairs than two: the count does not grow
/// with the number of +1 signs.
#[test]
fn test_zero_divisor_count_by_signature_dim16() {
    let mut expected = [976; 16];
    expected[8..].fill(1072);
    expected[0] = 336;
    expected[8] = 688;
    assert_eq!(zero_products_by_signature(4), expected);
}

/// N(x) = x conj(x) is the form with the signs of the doubling. Every octonion signature composes in it; in the
/// Euclidean norm the standard one alone does.
///
/// N(xy) - N(x) N(y) is a quadratic form in x and in y, and its values on e_i and e_i + e_j determine such a form.
#[test]
fn test_octonion_composition_law_across_signatures() {
    let vectors: Vec<[f64; 8]> = (0..8)
        .flat_map(|i| (i..8).map(move |j| (i, j)))
        .map(|(i, j)| std::array::from_fn(|k| f64::from(u8::from(k == i || k == j))))
        .collect();
    let euclidean = |x: &[f64]| x.iter().map(|v| v * v).sum::<f64>();
    for sig in all_signatures(3) {
        let squares = basis_squares(&sig);
        let form = |x: &[f64]| {
            let imaginary: f64 = (1..8).map(|k| f64::from(squares[k]) * x[k] * x[k]).sum();
            x[0] * x[0] - imaginary
        };
        let mut composes = true;
        for a in &vectors {
            for b in &vectors {
                let ab = cd_multiply_split(a, b, &sig);
                assert_eq!(form(&ab), form(a) * form(b), "{sig:?}");
                composes &= euclidean(&ab) == euclidean(a) * euclidean(b);
            }
        }
        assert_eq!(composes, sig.is_standard(), "{sig:?}");
    }
}

/// Dimension of the kernel of left multiplication by e_i + e_j; e_i - e_j has the same one, as both signs cancel.
///
/// The product couples x_k with x_{k^i^j} alone, and each coupled pair has a kernel of dimension 1 or 0.
fn diagonal_kernel_dimension(sig: &CdSignature, i: usize, j: usize) -> usize {
    (0..sig.dim())
        .map(|k| (k, k ^ i ^ j))
        .filter(|(k, l)| k < l)
        .filter(|&(k, l)| sign(sig, i, k) * sign(sig, j, l) == sign(sig, i, l) * sign(sig, j, k))
        .count()
}

/// The 42 planes of the sedenions whose diagonals divide zero have kernels of dimension 4, and each doubling doubles
/// it. At dimension 32 the upper half repeats them, and the planes across the halves have kernels of dimension 4 and 12.
#[test]
fn test_diagonal_zero_divisor_kernels() {
    for dim in [16, 32, 64, 128] {
        let sig = CdSignature::standard(dim);
        for i in 1..8 {
            for j in (9..16).filter(|j| j - i != 8) {
                assert_eq!(diagonal_kernel_dimension(&sig, i, j), dim / 4);
            }
        }
    }
    let sig = CdSignature::standard(32);
    let planes = |first: std::ops::Range<usize>, second: std::ops::Range<usize>| {
        let mut count = std::collections::BTreeMap::new();
        for i in first {
            for j in second.clone().filter(|j| i < *j) {
                *count
                    .entry(diagonal_kernel_dimension(&sig, i, j))
                    .or_insert(0) += 1;
            }
        }
        count.remove(&0);
        count
    };
    assert_eq!(planes(1..16, 1..16), [(8, 42)].into());
    assert_eq!(planes(16..32, 16..32), [(8, 42)].into());
    assert_eq!(planes(1..16, 16..32), [(4, 84), (12, 126)].into());
}
