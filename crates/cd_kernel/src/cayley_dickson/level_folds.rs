// SPDX-License-Identifier: GPL-2.0-or-later
//! Nullity of left multiplication through the zero-divisor criterion.
//!
//! Over an ordered field the levels up to 3 have no left zero divisors
//! (Lean `CayleyDickson.Tower.eq_zero_of_mul_eq_zero_of_le_three`), so a
//! nonzero operand of dimension 1 to 8 has nullity 0. A nonzero sedenion
//! `(a, b)` has nullity 4 exactly when both halves are pure, orthogonal and
//! of equal nonzero norm, and nullity 0 otherwise (Lean
//! `CayleyDickson.Tower.finrank_ker_mulLeft_mk_eq_four_iff` and
//! `finrank_ker_mulLeft_mk_eq_zero_or_four`, Biss-Dugger-Isaksen
//! Proposition 12.1). The test reads the 16 coordinates in place of a rank
//! of the 16 x 16 matrix `L_x`.
//!
//! The theorems assume that every square is nonnegative. Over the complex
//! numbers the composition algebras of dimension 2 to 8 split and carry zero
//! divisors; over a finite field of odd order those of dimension 4 and 8
//! always split, and the dimension-2 algebra splits when -1 is a square. The
//! integer and float functions answer only for real and integer operands.
//!
//! Over the prime field F_p, p odd, the levels 0 to 3 fold to three cases:
//! the zero operand has nullity equal to its dimension, a nonzero operand of
//! norm sum(x_i^2) = 0 has nullity half its dimension (Lean
//! `CayleyDickson.Tower.two_mul_finrank_ker_mulLeft_of_dot_self_eq_zero`,
//! gororoba-math `lean/GororobaMath/CayleyDickson/SplitNullCone.lean`), and
//! an operand of nonzero norm has nullity 0, since `normInv x * (x * y) = y`
//! (Lean `CayleyDickson.Tower.normInv_mul_mul_of_le_three`). The mod-p
//! functions read the norm in place of a rank of the matrix `L_x`.
//!
//! Kernel-checked in gororoba-math
//! `lean/GororobaMath/CayleyDickson/SedenionCriterion.lean`.

/// Dimensions the criterion covers: levels 0 to 4.
const FOLDED_DIMENSIONS: [usize; 5] = [1, 2, 4, 8, 16];

/// Dimensions of the mod-p fold: levels 0 to 3.
const SPLIT_DIMENSIONS: [usize; 4] = [1, 2, 4, 8];

fn mul_mod(a: u64, b: u64, p: u64) -> u64 {
    (u128::from(a) * u128::from(b) % u128::from(p)) as u64
}

fn add_mod(a: u64, b: u64, p: u64) -> u64 {
    ((u128::from(a) + u128::from(b)) % u128::from(p)) as u64
}

fn pow_mod(mut base: u64, mut exp: u64, p: u64) -> u64 {
    let mut acc = 1 % p;
    base %= p;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = mul_mod(acc, base, p);
        }
        base = mul_mod(base, base, p);
        exp >>= 1;
    }
    acc
}

/// Deterministic Miller-Rabin: the twelve prime bases up to 37 decide every
/// `u64`, since the least strong pseudoprime to all of them exceeds 3.1e23
/// (Sorenson and Webster, Math. Comp. 86 (2017), doi 10.1090/mcom/3134).
fn is_odd_prime(p: u64) -> bool {
    const BASES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    if p < 3 || p.is_multiple_of(2) {
        return false;
    }
    for q in BASES {
        if p == q {
            return true;
        }
        if p.is_multiple_of(q) {
            return false;
        }
    }
    let s = (p - 1).trailing_zeros();
    let d = (p - 1) >> s;
    'witness: for a in BASES {
        let mut x = pow_mod(a, d, p);
        if x == 1 || x == p - 1 {
            continue;
        }
        for _ in 1..s {
            x = mul_mod(x, x, p);
            if x == p - 1 {
                continue 'witness;
            }
        }
        return false;
    }
    true
}

/// An odd prime below 2^64, tested once by [`OddPrime::new`]; the mod-p
/// functions that take it skip the primality test.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OddPrime(u64);

impl OddPrime {
    /// Returns `None` unless `p` is an odd prime.
    #[must_use]
    pub fn new(p: u64) -> Option<Self> {
        is_odd_prime(p).then_some(Self(p))
    }

    /// The prime.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Nullity of `L_x` over F_p for an operand of dimension 1, 2, 4 or 8, read
/// as residues: the dimension at 0, half of it on the null cone
/// sum(x_i^2) = 0, and 0 off it.
///
/// Returns `None` for any other dimension. The prime comes checked, so a
/// batch over one field runs the primality test once.
#[must_use]
pub fn left_nullity_folded_mod_prime(x: &[u64], p: OddPrime) -> Option<usize> {
    let dim = x.len();
    if !SPLIT_DIMENSIONS.contains(&dim) {
        return None;
    }
    let p = p.get();
    let mut zero = true;
    let mut norm = 0u64;
    for &v in x {
        let r = v % p;
        zero &= r == 0;
        norm = add_mod(norm, mul_mod(r, r, p), p);
    }
    Some(if zero {
        dim
    } else if norm == 0 {
        dim / 2
    } else {
        0
    })
}

/// Nullity of `L_x` over F_p by Gaussian elimination; the control of
/// [`left_nullity_folded_mod_prime`], with the same refusal.
///
/// Column `j` of `L_x` is `x * e_j`, whose entry in row `k ^ j` is
/// `x_k` times the sign of `e_k * e_j`, read from `cd_multiply` on unit
/// vectors, so the entries stay exact for every residue.
#[must_use]
pub fn left_nullity_generic_mod_prime(x: &[u64], p: OddPrime) -> Option<usize> {
    let dim = x.len();
    if !SPLIT_DIMENSIONS.contains(&dim) {
        return None;
    }
    let p = p.get();
    let unit = |k: usize| -> Vec<f64> {
        let mut e = vec![0.0; dim];
        e[k] = 1.0;
        e
    };
    let mut m = vec![vec![0u64; dim]; dim];
    for j in 0..dim {
        for (k, &v) in x.iter().enumerate() {
            let product = crate::cayley_dickson::cd_multiply(&unit(k), &unit(j));
            let r = v % p;
            m[k ^ j][j] = if product[k ^ j] > 0.0 || r == 0 {
                r
            } else {
                p - r
            };
        }
    }
    let mut rank = 0;
    for c in 0..dim {
        let Some(pivot) = (rank..dim).find(|&r| m[r][c] != 0) else {
            continue;
        };
        m.swap(rank, pivot);
        let lead = m[rank].clone();
        let inverse = pow_mod(lead[c], p - 2, p);
        for row in m.iter_mut().skip(rank + 1) {
            let factor = mul_mod(row[c], inverse, p);
            if factor != 0 {
                for (entry, &above) in row[c..].iter_mut().zip(&lead[c..]) {
                    *entry = add_mod(*entry, p - mul_mod(factor, above, p), p);
                }
            }
        }
        rank += 1;
    }
    Some(dim - rank)
}

/// Nullity of `L_x` over F_p for an operand of dimension 1, 2, 4 or 8, read
/// as residues: [`left_nullity_folded_mod_prime`] after the primality test.
///
/// Returns `None` for any other dimension and for a modulus that is not an
/// odd prime.
pub fn left_nullity_folded_mod_p(x: &[u64], p: u64) -> Option<usize> {
    left_nullity_folded_mod_prime(x, OddPrime::new(p)?)
}

/// Nullity of `L_x` over F_p by Gaussian elimination, with the refusals of
/// [`left_nullity_folded_mod_p`].
pub fn left_nullity_generic_mod_p(x: &[u64], p: u64) -> Option<usize> {
    left_nullity_generic_mod_prime(x, OddPrime::new(p)?)
}

/// Nullity of `L_x` for an integer operand of dimension 1, 2, 4, 8 or 16.
///
/// Returns `None` for any other dimension, and for a sedenion whose half
/// norms overflow `i128`; once they fit, the cross product fits by
/// Cauchy-Schwarz. The zero operand has nullity equal to its dimension.
pub fn left_nullity_folded_i64(x: &[i64]) -> Option<usize> {
    let dim = x.len();
    if !FOLDED_DIMENSIONS.contains(&dim) {
        return None;
    }
    if x.iter().all(|&v| v == 0) {
        return Some(dim);
    }
    if dim < 16 {
        return Some(0);
    }
    let (a, b) = x.split_at(8);
    let dot = |u: &[i64], v: &[i64]| -> Option<i128> {
        u.iter().zip(v).try_fold(0i128, |acc, (&p, &q)| {
            acc.checked_add(i128::from(p).checked_mul(i128::from(q))?)
        })
    };
    let norm_a = dot(a, a)?;
    let norm_b = dot(b, b)?;
    let cross = dot(a, b)?;
    let criterion = a[0] == 0 && b[0] == 0 && cross == 0 && norm_a == norm_b && norm_a != 0;
    Some(if criterion { 4 } else { 0 })
}

/// Nullity of `L_x` for a real sedenion, with the criterion's equalities
/// tested to `rel_tol` relative to the squared norm of `x`.
///
/// An operand within `rel_tol` of the zero-divisor set counts as a zero
/// divisor, so the answer can differ from the exact nullity of a nearby
/// operand that misses the criterion by less than the tolerance. An operand
/// whose squared norm leaves the normal range is first scaled to largest
/// coordinate 1. The zero operand has nullity 16, and an operand with a
/// non-finite coordinate gets 0.
pub fn sedenion_left_nullity_folded_f64(x: &[f64; 16], rel_tol: f64) -> usize {
    if let Some(nullity) = criterion_in_range(x, rel_tol) {
        return nullity;
    }
    if x.iter().any(|v| !v.is_finite()) {
        return 0;
    }
    let peak = x.iter().fold(0.0f64, |acc, v| acc.max(v.abs()));
    if peak == 0.0 {
        return 16;
    }
    criterion_in_range(&x.map(|v| v / peak), rel_tol).unwrap_or(0)
}

/// The float criterion, or `None` when the squared norm lies outside
/// [1e-280, 1e280] (zero, subnormal, overflowing or NaN), where the
/// tolerances lose their meaning.
fn criterion_in_range(x: &[f64; 16], rel_tol: f64) -> Option<usize> {
    let (a, b) = x.split_at(8);
    let dot = |u: &[f64], v: &[f64]| -> f64 { u.iter().zip(v).map(|(p, q)| p * q).sum() };
    let norm_a = dot(a, a);
    let norm_b = dot(b, b);
    let scale = norm_a + norm_b;
    if !(1e-280..=1e280).contains(&scale) {
        return None;
    }
    let tol = rel_tol * scale;
    let root_tol = rel_tol * scale.sqrt();
    let criterion = a[0].abs() <= root_tol
        && b[0].abs() <= root_tol
        && dot(a, b).abs() <= tol
        && (norm_a - norm_b).abs() <= tol
        && norm_a > tol;
    Some(if criterion { 4 } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cayley_dickson::cd_multiply;

    /// Exact rank of `L_x` by fraction-free elimination; the control. Each
    /// Bareiss step is checked, so an input whose minors overflow `i128`
    /// panics instead of ranking wrongly.
    fn generic_left_nullity(x: &[i64]) -> usize {
        let dim = x.len();
        assert!(x.iter().all(|v| v.unsigned_abs() <= 1 << 20));
        let xf: Vec<f64> = x.iter().map(|&v| v as f64).collect();
        let mut m = vec![vec![0i128; dim]; dim];
        for j in 0..dim {
            let mut e = vec![0.0; dim];
            e[j] = 1.0;
            for (row, v) in m.iter_mut().zip(cd_multiply(&xf, &e)) {
                assert_eq!(v.fract(), 0.0);
                row[j] = v as i128;
            }
        }
        let mut rank = 0;
        let mut prev = 1i128;
        for c in 0..dim {
            let Some(p) = (rank..dim).find(|&r| m[r][c] != 0) else {
                continue;
            };
            m.swap(rank, p);
            let pivot = m[rank].clone();
            for row in m.iter_mut().skip(rank + 1) {
                let factor = row[c];
                for (entry, &above) in row[c + 1..].iter_mut().zip(&pivot[c + 1..]) {
                    let num = pivot[c]
                        .checked_mul(*entry)
                        .and_then(|p| p.checked_sub(factor.checked_mul(above)?))
                        .expect("Bareiss step fits in i128");
                    *entry = num / prev;
                }
                row[c] = 0;
            }
            prev = pivot[c];
            rank += 1;
        }
        dim - rank
    }

    struct SplitMix(u64);

    impl SplitMix {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }
    }

    fn support_two_corpus() -> Vec<[i64; 16]> {
        let mut out = Vec::new();
        for i in 0..16 {
            for j in i + 1..16 {
                for sign in [1, -1] {
                    let mut x = [0i64; 16];
                    x[i] = 1;
                    x[j] = sign;
                    out.push(x);
                }
            }
        }
        out
    }

    fn random_corpus(seed: u64, count: usize) -> Vec<[i64; 16]> {
        let mut rng = SplitMix(seed);
        (0..count)
            .map(|_| {
                let mut x = [0i64; 16];
                let support = 1 + (rng.next() % 4) as usize;
                for _ in 0..support {
                    let index = (rng.next() % 16) as usize;
                    x[index] = (rng.next() % 5) as i64 - 2;
                }
                x
            })
            .collect()
    }

    /// Pure orthogonal halves of equal norm, so the criterion holds.
    fn constructed_corpus() -> Vec<[i64; 16]> {
        let mut out = Vec::new();
        let halves: [([i64; 8], [i64; 8]); 4] = [
            ([0, 1, 1, 0, 0, 0, 0, 0], [0, 0, 0, 1, 1, 0, 0, 0]),
            ([0, 1, -1, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 1, 1, 0]),
            ([0, 2, 0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0, 2]),
            ([0, 1, 2, 2, 0, 0, 0, 0], [0, 2, -1, 0, 2, 0, 0, 0]),
        ];
        for (a, b) in halves {
            let mut x = [0i64; 16];
            x[..8].copy_from_slice(&a);
            x[8..].copy_from_slice(&b);
            out.push(x);
        }
        out
    }

    #[test]
    fn folded_nullity_matches_exact_rank_at_sixteen() {
        let mut corpus = support_two_corpus();
        corpus.extend(random_corpus(16, 4000));
        corpus.extend(constructed_corpus());
        for x in &corpus {
            assert_eq!(
                left_nullity_folded_i64(x),
                Some(generic_left_nullity(x)),
                "{x:?}"
            );
        }
        let four = support_two_corpus()
            .iter()
            .filter(|x| left_nullity_folded_i64(&x[..]) == Some(4))
            .count();
        assert_eq!(four, 84);
        for x in constructed_corpus() {
            assert_eq!(left_nullity_folded_i64(&x), Some(4));
        }
    }

    #[test]
    fn folded_nullity_matches_exact_rank_below_sixteen() {
        for dim in [1usize, 2, 4, 8] {
            let mut rng = SplitMix(dim as u64);
            for _ in 0..500 {
                let x: Vec<i64> = (0..dim).map(|_| (rng.next() % 5) as i64 - 2).collect();
                assert_eq!(left_nullity_folded_i64(&x), Some(generic_left_nullity(&x)));
            }
        }
    }

    #[test]
    fn dropping_orthogonality_breaks_the_criterion() {
        let mutant = |x: &[i64; 16]| {
            let (a, b) = x.split_at(8);
            let norm = |u: &[i64]| u.iter().map(|v| v * v).sum::<i64>();
            if a[0] == 0 && b[0] == 0 && norm(a) == norm(b) && norm(a) != 0 {
                4
            } else {
                0
            }
        };
        let broken = support_two_corpus()
            .iter()
            .any(|x| mutant(x) != generic_left_nullity(x));
        assert!(broken);
    }

    #[test]
    fn other_dimensions_and_overflowing_norms_are_refused() {
        assert_eq!(left_nullity_folded_i64(&[0; 32]), None);
        assert_eq!(left_nullity_folded_i64(&[1; 3]), None);
        assert_eq!(left_nullity_folded_i64(&[i64::MIN; 16]), None);
        let mut x = [0i64; 16];
        x[1..4].fill(i64::MAX);
        assert_eq!(left_nullity_folded_i64(&x), None);
        let mut y = [0i64; 16];
        y[1] = i64::MAX;
        y[10] = i64::MAX;
        assert_eq!(left_nullity_folded_i64(&y), Some(4));
    }

    #[test]
    fn float_and_integer_paths_agree() {
        let mut corpus = support_two_corpus();
        corpus.extend(random_corpus(17, 2000));
        corpus.extend(constructed_corpus());
        for x in &corpus {
            let xf: [f64; 16] = core::array::from_fn(|i| x[i] as f64 * 0.5);
            assert_eq!(
                Some(sedenion_left_nullity_folded_f64(&xf, 1e-12)),
                left_nullity_folded_i64(x)
            );
        }
    }

    #[test]
    fn float_path_holds_at_extreme_scales() {
        let mut zd = [0.0f64; 16];
        zd[1] = 1.0;
        zd[10] = 1.0;
        let mut generic = zd;
        generic[0] = 1.0;
        for s in [1e-300, 1e-200, 1.0, 1e200, 1e300] {
            assert_eq!(
                sedenion_left_nullity_folded_f64(&zd.map(|v| v * s), 1e-12),
                4
            );
            assert_eq!(
                sedenion_left_nullity_folded_f64(&generic.map(|v| v * s), 1e-12),
                0
            );
        }
        let mut bad = zd;
        bad[3] = f64::NAN;
        assert_eq!(sedenion_left_nullity_folded_f64(&bad, 1e-12), 0);
        assert_eq!(sedenion_left_nullity_folded_f64(&[f64::NAN; 16], 1e-12), 0);
        let mut e9 = [0.0f64; 16];
        e9[9] = 1.0;
        assert_eq!(sedenion_left_nullity_folded_f64(&e9, 1.0), 0);
    }
    /// Every vector of F_p^dim, in lexicographic order from the zero vector.
    fn every_vector(p: u64, dim: usize) -> Vec<Vec<u64>> {
        let total = (0..dim).fold(1usize, |acc, _| acc * p as usize);
        (0..total)
            .map(|mut index| {
                (0..dim)
                    .map(|_| {
                        let digit = (index % p as usize) as u64;
                        index /= p as usize;
                        digit
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn mod_p_fold_matches_exact_rank_on_every_vector() {
        // (p, dim, null-cone size including zero): q^(2m-1) + q^m - q^(m-1)
        // for a split quadric of dimension 2m, 1 for an anisotropic one.
        let fields = [
            (3u64, 1usize, 1usize),
            (5, 1, 1),
            (3, 4, 33),
            (3, 8, 2241),
            (5, 2, 9),
            (5, 4, 145),
            (7, 2, 1),
        ];
        for (p, dim, null_count) in fields {
            let mut null = 0;
            for x in every_vector(p, dim) {
                let norm = x.iter().map(|v| v * v).sum::<u64>() % p;
                null += usize::from(norm == 0);
                let folded = left_nullity_folded_mod_p(&x, p);
                assert_eq!(folded, left_nullity_generic_mod_p(&x, p), "{p} {x:?}");
                let expected = if x.iter().all(|&v| v == 0) {
                    dim
                } else if norm == 0 {
                    dim / 2
                } else {
                    0
                };
                assert_eq!(folded, Some(expected), "{p} {x:?}");
            }
            assert_eq!(null, null_count, "{p} {dim}");
        }
    }

    #[test]
    fn mod_p_fold_matches_exact_rank_at_large_primes() {
        // 998244353 = 119 * 2^23 + 1 with primitive root 3, so 3^((p-1)/4) is
        // a square root of -1 and (y, i y) lies on the null cone.
        let p = 998_244_353u64;
        let i = pow_mod(3, (p - 1) / 4, p);
        assert_eq!(mul_mod(i, i, p), p - 1);
        let mut rng = SplitMix(0x5eed_f01d);
        for dim in [2usize, 4, 8] {
            for _ in 0..200 {
                let y: Vec<u64> = (0..dim / 2).map(|_| rng.next() % p).collect();
                let null: Vec<u64> = y
                    .iter()
                    .copied()
                    .chain(y.iter().map(|&v| mul_mod(i, v, p)))
                    .collect();
                let any: Vec<u64> = (0..dim).map(|_| rng.next()).collect();
                for x in [null, any] {
                    assert_eq!(
                        left_nullity_folded_mod_p(&x, p),
                        left_nullity_generic_mod_p(&x, p),
                        "{x:?}"
                    );
                }
            }
        }
        let big = u64::MAX - 58; // the largest prime below 2^64
        let x: Vec<u64> = (0..8).map(|_| rng.next()).collect();
        assert_eq!(
            left_nullity_folded_mod_p(&x, big),
            left_nullity_generic_mod_p(&x, big)
        );
    }

    #[test]
    fn mod_p_mutant_disagrees_with_the_rank() {
        let broken = every_vector(3, 4).iter().any(|x| {
            let mutant = if x.iter().all(|&v| v == 0) { 4 } else { 0 };
            Some(mutant) != left_nullity_generic_mod_p(x, 3)
        });
        assert!(broken);
    }

    #[test]
    fn mod_p_refuses_other_moduli_and_dimensions() {
        for p in [0u64, 1, 2, 9, 561, 3_215_031_751, (1 << 32) + 1, u64::MAX] {
            assert_eq!(left_nullity_folded_mod_p(&[1, 0], p), None, "{p}");
            assert_eq!(left_nullity_generic_mod_p(&[1, 0], p), None, "{p}");
        }
        for p in [3u64, 37, 41, 2_147_483_647, u64::MAX - 58] {
            assert!(left_nullity_folded_mod_p(&[1, 0], p).is_some(), "{p}");
        }
        assert_eq!(left_nullity_folded_mod_p(&[0; 16], 3), None);
        assert_eq!(left_nullity_folded_mod_p(&[0; 3], 3), None);
    }

    #[test]
    fn checked_prime_matches_the_three_cases_on_every_vector() {
        for (p, dim) in [(3u64, 1usize), (3, 4), (3, 8), (5, 2), (5, 4), (7, 2)] {
            let prime = OddPrime::new(p).expect("odd prime");
            assert_eq!(prime.get(), p);
            for x in every_vector(p, dim) {
                let norm = x.iter().map(|&v| v * v).sum::<u64>() % p;
                let expected = if x.iter().all(|&v| v == 0) {
                    dim
                } else if norm == 0 {
                    dim / 2
                } else {
                    0
                };
                assert_eq!(
                    left_nullity_folded_mod_prime(&x, prime),
                    Some(expected),
                    "{p} {x:?}"
                );
                assert_eq!(
                    left_nullity_generic_mod_prime(&x, prime),
                    Some(expected),
                    "{p} {x:?}"
                );
                assert_eq!(
                    left_nullity_folded_mod_p(&x, p),
                    Some(expected),
                    "{p} {x:?}"
                );
            }
        }
        let prime = OddPrime::new(3).expect("odd prime");
        assert_eq!(left_nullity_folded_mod_prime(&[0; 16], prime), None);
        assert_eq!(left_nullity_generic_mod_prime(&[0; 3], prime), None);
    }

    #[test]
    fn checked_prime_refuses_what_the_u64_modulus_refuses() {
        for p in [0u64, 1, 2, 9, 561, 3_215_031_751, (1 << 32) + 1, u64::MAX] {
            assert_eq!(OddPrime::new(p), None, "{p}");
        }
        for p in [3u64, 37, 41, 2_147_483_647, u64::MAX - 58] {
            assert_eq!(OddPrime::new(p).map(OddPrime::get), Some(p));
        }
    }
}
