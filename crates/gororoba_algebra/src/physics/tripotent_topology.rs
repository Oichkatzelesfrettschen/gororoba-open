//! Associator measure and tripotent tests on the 16D (sedenions) algebra.
//!
//! Holds the normalized associator of three 16D (sedenions) elements, its sampled supremum on
//! the span of two, the strata that threshold it, and two tripotent tests.
//!
//! Under the algebra product, p^3 = p holds for 0, 1 and -1 alone. Under the triple product
//! {x, y, z} = ((x y*) z + (z y*) x) / 2, the cube is {p, p, p} = (p p*) p = N(p) p, so
//! {p, p, p} = p holds for 0 and the unit sphere N(p) = 1. A real scalar has p* = p, where the
//! two conditions coincide: the product tripotents are the triple tripotents that conjugation
//! fixes. The triple product satisfies the Jordan triple identity
//! {a, b, {x, y, z}} = {{a, b, x}, y, z} - {x, {b, a, y}, z} + {x, y, {a, b, z}} on the 8D
//! (octonions) subalgebra spanned by e_0, ..., e_7 and fails it on the 16D (sedenions) algebra.
//! Over the reals, a subalgebra of the Cayley-Dickson tower satisfies the identity exactly when
//! its product is alternative: theorem `Tower.jordanTripleOn_iff_isAlternative` in
//! gororoba-math, `lean/GororobaMath/CayleyDickson/JordanTripleIdentity.lean`, sha256
//! `05321902737a48ec34a6feae4bed7bb0a8c81f075562ba9912b4427a7bd61a1e` at commit
//! `950cb12f201d58f65dbf5e79e0e5544b19c0f627`. The other Lean modules cited in this file are read at
//! the same commit.

use crate::{construction::cayley_dickson::cd_multiply, physics::sedenion_field::Sedenion};

/// Normalized measure of non-associativity: A(a,b,c) = ||(ab)c - a(bc)|| / (||a|| ||b|| ||c||).
///
/// For arguments with ||a|| ||b|| ||c|| >= 1e-12, A = 0 exactly when (ab)c = a(bc). The function
/// returns 0 when ||a|| ||b|| ||c|| < 1e-12, whatever the associator.
/// The basis triple (e_1, e_2, e_4) gives 2, the largest value on the 8D (octonions) subalgebra,
/// whose norm is multiplicative. The supremum over 16D triples is 4: ||xy||^2 <= 2 ||x||^2 ||y||^2
/// (`Tower.dot_mul_self_le` in the Lean module `MulNormBound` of gororoba-math) bounds each of
/// (ab)c and a(bc) by 2 ||a|| ||b|| ||c||, and (e_1 + e_10, e_4 + e_15, e_2 - e_9) attains 4.
/// The flexible law (xy)x = x(yx) gives A(p, x, p) = 0 for every
/// nonzero p and x (`Tower.mul_mul_self_eq'` in the Lean module `FlexibleLaw` of gororoba-math).
pub fn fractional_associativity(a: &Sedenion, b: &Sedenion, c: &Sedenion) -> f64 {
    let ab = cd_multiply(a, b);
    let bc = cd_multiply(b, c);
    let ab_c = cd_multiply(&ab, c);
    let a_bc = cd_multiply(a, &bc);

    let mut diff = [0.0; 16];
    for i in 0..16 {
        diff[i] = ab_c[i] - a_bc[i];
    }
    let norm_diff = diff.iter().map(|&x| x * x).sum::<f64>().sqrt();

    let norm_a = a.iter().map(|&x| x * x).sum::<f64>().sqrt();
    let norm_b = b.iter().map(|&x| x * x).sum::<f64>().sqrt();
    let norm_c = c.iter().map(|&x| x * x).sum::<f64>().sqrt();

    let denom = norm_a * norm_b * norm_c;
    if denom < 1e-12 {
        0.0
    } else {
        norm_diff / denom
    }
}

/// Returns a sampled lower bound of T(x, y) = sup { A(a,b,c) | a,b,c in span{x,y} }.
///
/// It takes the largest A over `samples` triples drawn from the span with a fixed seed, and
/// returns 0 for `samples` = 0. A sampled triple below the 1e-12 cut of
/// [`fractional_associativity`] counts as 0, so the zero span x = y = 0 and vectors of norm 1e-5
/// or less return 0.
pub fn stability_transition(x: &Sedenion, y: &Sedenion, samples: usize) -> f64 {
    use rand::prelude::*;
    let mut rng = StdRng::seed_from_u64(42);
    let mut max_a = 0.0_f64;

    let sample_subspace = |rng: &mut StdRng| -> Sedenion {
        let alpha: f64 = rng.random_range(-1.0..1.0);
        let beta: f64 = rng.random_range(-1.0..1.0);
        let mut v = [0.0; 16];
        for i in 0..16 {
            v[i] = alpha * x[i] + beta * y[i];
        }
        v
    };

    for _ in 0..samples {
        let a = sample_subspace(&mut rng);
        let b = sample_subspace(&mut rng);
        let c = sample_subspace(&mut rng);

        let a_val = fractional_associativity(&a, &b, &c);
        if a_val > max_a {
            max_a = a_val;
        }
    }
    max_a
}

/// Checks p^3 = p under the algebra product.
///
/// Up to `tol` this accepts 0, 1 and -1 alone. The quadratic law x^2 = 2 Re(x) x - N(x) makes every other
/// solution satisfy N(x) = -1 with Re(x) = 0, or N(x) = 0 with Re(x) = 1/2 or -1/2, and N is a sum of
/// squares over the reals (`Tower.mul_mul_self_eq_self_iff` in the Lean module `PotentCounts` of
/// gororoba-math). Other tripotents need a coefficient field in which a sum of squares vanishes.
pub fn is_product_tripotent(p: &Sedenion, tol: f64) -> bool {
    let p2 = cd_multiply(p, p);
    let p3 = cd_multiply(&p2, p);

    for i in 0..16 {
        if (p3[i] - p[i]).abs() > tol {
            return false;
        }
    }
    true
}

/// The triple product {x, y, z} = ((x y*) z + (z y*) x) / 2.
///
/// It satisfies the Jordan triple identity on the 8D (octonions) subalgebra and fails it on the
/// 16D (sedenions) algebra; {x, x, x} = N(x) x at both. The identity holds on a real subalgebra
/// exactly when its product is alternative.
pub fn triple_product(x: &Sedenion, y: &Sedenion, z: &Sedenion) -> Sedenion {
    let mut conj = *y;
    for c in conj.iter_mut().skip(1) {
        *c = -*c;
    }
    let left = cd_multiply(&cd_multiply(x, &conj), z);
    let right = cd_multiply(&cd_multiply(z, &conj), x);

    let mut out = [0.0; 16];
    for i in 0..16 {
        out[i] = (left[i] + right[i]) / 2.0;
    }
    out
}

/// Checks {p, p, p} = p for [`triple_product`].
///
/// {p, p, p} = (p p*) p = N(p) p, so up to `tol` this accepts 0 and the unit sphere N(p) = 1,
/// the zero divisors of unit norm included.
pub fn is_triple_tripotent(p: &Sedenion, tol: f64) -> bool {
    let cube = triple_product(p, p, p);

    for i in 0..16 {
        if (cube[i] - p[i]).abs() > tol {
            return false;
        }
    }
    true
}

/// Checks if an element is a tripotent in the triple sense; see [`is_triple_tripotent`] and,
/// for the algebra product, [`is_product_tripotent`].
pub fn is_tripotent(p: &Sedenion, tol: f64) -> bool {
    is_triple_tripotent(p, tol)
}

/// The strata that [`classify_stability`] assigns to a triple by its measure A.
///
/// S0 (Perfect): A <= 1e-12
/// S1 (Near): 1e-12 < A <= eps
/// S2 (Flux): eps < A <= delta
/// S3 (Chaos): A > delta
pub enum StabilityStratum {
    Perfect,
    Near,
    Flux,
    Chaos,
}

pub fn classify_stability(
    a: &Sedenion,
    b: &Sedenion,
    c: &Sedenion,
    eps: f64,
    delta: f64,
) -> StabilityStratum {
    let a_val = fractional_associativity(a, b, c);
    if a_val <= 1e-12 {
        StabilityStratum::Perfect
    } else if a_val <= eps {
        StabilityStratum::Near
    } else if a_val <= delta {
        StabilityStratum::Flux
    } else {
        StabilityStratum::Chaos
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_sedenion_product_tripotents_are_scalars() {
        let scalar = |c: f64| {
            let mut x = [0.0; 16];
            x[0] = c;
            x
        };
        for c in [0.0, 1.0, -1.0] {
            assert!(is_product_tripotent(&scalar(c), 1e-12));
        }
        assert!(!is_product_tripotent(&scalar(0.5), 1e-12));
        // An imaginary unit has e^3 = -e, and (1 + e)/2 and the zero divisor e_1 + e_10 are no
        // tripotents either.
        let mut unit = [0.0; 16];
        unit[1] = 1.0;
        assert!(!is_product_tripotent(&unit, 1e-12));
        let mut half = scalar(0.5);
        half[1] = 0.5;
        assert!(!is_product_tripotent(&half, 1e-12));
        let mut divisor = [0.0; 16];
        divisor[1] = 1.0;
        divisor[10] = 1.0;
        assert!(!is_product_tripotent(&divisor, 1e-12));
    }

    #[test]
    fn triple_tripotents_are_zero_and_the_unit_sphere() {
        assert!(is_triple_tripotent(&[0.0; 16], 1e-12));
        assert!(is_triple_tripotent(&basis(1), 1e-12));
        // (3 e_1 + 4 e_10) / 5 has unit norm and u^3 = -u.
        let mut u = [0.0; 16];
        u[1] = 0.6;
        u[10] = 0.8;
        assert!(is_triple_tripotent(&u, 1e-12));
        assert!(is_tripotent(&u, 1e-12));
        assert!(!is_product_tripotent(&u, 1e-12));
        let mut double = [0.0; 16];
        double[1] = 2.0;
        assert!(!is_triple_tripotent(&double, 1e-12));
    }

    #[test]
    fn a_unit_norm_zero_divisor_is_a_triple_tripotent() {
        // (e_1 + e_10)(e_4 - e_15) = 0 under the doubling formula of `cd_multiply`.
        let mut divisor = [0.0; 16];
        divisor[1] = 1.0;
        divisor[10] = 1.0;
        let mut partner = [0.0; 16];
        partner[4] = 1.0;
        partner[15] = -1.0;
        assert!(
            cd_multiply(&divisor, &partner)
                .iter()
                .all(|c| c.abs() < 1e-12)
        );
        let unit = divisor.map(|c| c * std::f64::consts::FRAC_1_SQRT_2);
        assert!(is_triple_tripotent(&unit, 1e-12));
        assert!(!is_product_tripotent(&unit, 1e-12));
    }

    /// The defect of the Jordan triple identity on (a, b, x, y, z).
    fn jordan_defect(args: [&Sedenion; 5]) -> Sedenion {
        let [a, b, x, y, z] = args;
        let lhs = triple_product(a, b, &triple_product(x, y, z));
        let first = triple_product(&triple_product(a, b, x), y, z);
        let second = triple_product(x, &triple_product(b, a, y), z);
        let third = triple_product(x, y, &triple_product(a, b, z));
        let mut out = [0.0; 16];
        for i in 0..16 {
            out[i] = lhs[i] - first[i] + second[i] - third[i];
        }
        out
    }

    fn assert_is(actual: &Sedenion, coefficient: f64, index: usize) {
        for (i, c) in actual.iter().enumerate() {
            let expected = if i == index { coefficient } else { 0.0 };
            assert!((c - expected).abs() < 1e-12);
        }
    }

    #[test]
    fn triple_product_conjugates_its_middle_argument() {
        // {e_1, e_k, e_1} = (e_1 e_k*) e_1 is e_1 at k = 1 and -e_k elsewhere, so each basis
        // element fixes the sign the conjugate gives its own component.
        for k in 0..16 {
            let coefficient = if k == 1 { 1.0 } else { -1.0 };
            assert_is(
                &triple_product(&basis(1), &basis(k), &basis(1)),
                coefficient,
                k,
            );
        }
    }

    type Term = Option<(usize, f64)>;

    /// The signed basis element a vector equals, or `None` for zero.
    fn signed_basis(v: &Sedenion) -> Term {
        let mut hit = None;
        for (i, c) in v.iter().enumerate() {
            if c.abs() > 1e-12 {
                assert!(hit.is_none() && (c.abs() - 1.0).abs() < 1e-12);
                hit = Some((i, *c));
            }
        }
        hit
    }

    fn nest(inner: Term, outer: impl Fn(usize) -> Term) -> Term {
        inner.and_then(|(k, s)| outer(k).map(|(o, t)| (o, s * t)))
    }

    #[test]
    fn jordan_triple_identity_holds_on_every_8d_basis_tuple() {
        // A triple product of basis elements is zero or a signed basis element, so the 512
        // products of the 8D basis give every nested product of the identity by linearity.
        let mut table = [[[None; 8]; 8]; 8];
        for (x, plane) in table.iter_mut().enumerate() {
            for (y, row) in plane.iter_mut().enumerate() {
                for (z, entry) in row.iter_mut().enumerate() {
                    *entry = signed_basis(&triple_product(&basis(x), &basis(y), &basis(z)));
                }
            }
        }
        let t = |x: usize, y: usize, z: usize| -> Term { table[x][y][z] };
        let index = |i: usize| (0..5).map(|k| (i >> (3 * k)) & 7).collect::<Vec<_>>();
        for i in 0..8usize.pow(5) {
            let [a, b, x, y, z] = index(i)[..] else {
                unreachable!()
            };
            let terms = [
                (nest(t(x, y, z), |k| t(a, b, k)), 1.0),
                (nest(t(a, b, x), |k| t(k, y, z)), -1.0),
                (nest(t(b, a, y), |k| t(x, k, z)), 1.0),
                (nest(t(a, b, z), |k| t(x, y, k)), -1.0),
            ];
            let mut defect = [0.0; 16];
            for (term, sign) in terms {
                if let Some((o, c)) = term {
                    defect[o] += sign * c;
                }
            }
            assert!(defect.iter().all(|c: &f64| c.abs() < 1e-12));
        }
    }

    #[test]
    fn jordan_triple_identity_holds_at_8d_and_fails_at_16d() {
        // Integer coordinates keep every product exact in f64.
        let octonion = |c: [f64; 8]| {
            let mut x = [0.0; 16];
            x[..8].copy_from_slice(&c);
            x
        };
        let a = octonion([1.0, 2.0, 0.0, -1.0, 3.0, 0.0, 1.0, -2.0]);
        let b = octonion([0.0, 1.0, -3.0, 2.0, 0.0, 1.0, -1.0, 1.0]);
        let x = octonion([2.0, 0.0, 1.0, 1.0, -2.0, 3.0, 0.0, 1.0]);
        let y = octonion([-1.0, 3.0, 2.0, 0.0, 1.0, -1.0, 2.0, 0.0]);
        let z = octonion([1.0, -1.0, 0.0, 2.0, 1.0, 0.0, -3.0, 2.0]);
        assert_is(&jordan_defect([&a, &b, &x, &y, &z]), 0.0, 0);
        let inside = [&basis(1), &basis(2), &basis(3), &basis(4), &basis(7)];
        assert_is(&jordan_defect(inside), 0.0, 0);
        // The defect on (e_1, e_2, e_3, e_4, e_9) is -e_13.
        let outside = [&basis(1), &basis(2), &basis(3), &basis(4), &basis(9)];
        assert_is(&jordan_defect(outside), -1.0, 13);
    }

    #[test]
    fn the_two_senses_agree_on_real_scalars() {
        for c in [0.0, 1.0, -1.0, 0.5, -2.0] {
            let mut x = [0.0; 16];
            x[0] = c;
            assert_eq!(
                is_product_tripotent(&x, 1e-12),
                is_triple_tripotent(&x, 1e-12)
            );
        }
    }

    fn basis(i: usize) -> Sedenion {
        let mut x = [0.0; 16];
        x[i] = 1.0;
        x
    }

    #[test]
    fn stability_transition_separates_a_quaternion_span_from_a_zero_divisor_span() {
        // e_1 and e_2 lie in an associative quaternion subalgebra.
        assert!(stability_transition(&basis(1), &basis(2), 64) < 1e-12);
        let mut divisor = basis(1);
        divisor[10] = 1.0;
        assert!(stability_transition(&divisor, &basis(4), 64) > 0.5);
        assert!(stability_transition(&[0.0; 16], &[0.0; 16], 64) <= 0.0);
    }

    #[test]
    fn classify_stability_places_the_borders_in_the_lower_stratum() {
        // The basis triple (e_1, e_2, e_4) has A = 2.
        let at = |eps, delta| classify_stability(&basis(1), &basis(2), &basis(4), eps, delta);
        assert!(matches!(at(2.0, 3.0), StabilityStratum::Near));
        assert!(matches!(at(1.0, 2.0), StabilityStratum::Flux));
        assert!(matches!(at(0.5, 1.5), StabilityStratum::Chaos));
        let associative = classify_stability(&basis(1), &basis(2), &basis(3), 1.0, 2.0);
        assert!(matches!(associative, StabilityStratum::Perfect));
    }

    #[test]
    fn associator_measure_of_a_basis_triple_is_two() {
        let a = fractional_associativity(&basis(1), &basis(2), &basis(4));
        assert!((a - 2.0).abs() < 1e-12);
    }

    #[test]
    fn a_zero_divisor_triple_attains_four() {
        let pair = |i: usize, j: usize, sign: f64| {
            let mut x = basis(i);
            x[j] = sign;
            x
        };
        let a = fractional_associativity(&pair(1, 10, 1.0), &pair(4, 15, 1.0), &pair(2, 9, -1.0));
        assert!((a - 4.0).abs() < 1e-12);
    }

    #[test]
    fn flexible_law_zeroes_the_measure() {
        // Dyadic coordinates keep every product exact in f64.
        let mut p = [0.0; 16];
        p[1] = 1.0;
        p[3] = -2.0;
        p[10] = 0.5;
        let mut x = [0.0; 16];
        x[4] = 1.0;
        x[7] = -1.0;
        x[15] = 0.25;
        assert!(fractional_associativity(&p, &x, &p) <= 1e-12);
        // With a different third argument the squared measure is 2900/693, above the 8D bound 4.
        let a = fractional_associativity(&p, &x, &basis(2));
        assert!((a * a - 2900.0 / 693.0).abs() < 1e-12);
    }
}
