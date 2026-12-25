//! Topological-Algebraic Bridge Theory.
//!
//! Holds the normalized associator of three 16D (sedenions) elements, its sampled supremum on
//! the span of two, the strata that threshold it, and the test of p^3 = p under the algebra
//! product, which 0, 1 and -1 alone pass.
//!
//! Distilled from advanced theoretical frameworks regarding quantum foam and
//! exceptional symmetries.

use crate::{construction::cayley_dickson::cd_multiply, physics::sedenion_field::Sedenion};

/// Normalized measure of non-associativity: A(a,b,c) = ||(ab)c - a(bc)|| / (||a|| ||b|| ||c||).
///
/// A = 0 exactly when (ab)c = a(bc). The value can exceed 1: the basis triple (e_1, e_2, e_4)
/// gives 2, the largest value on the 8D (octonions) subalgebra, whose norm is multiplicative, and
/// a 16D triple can exceed 2. The flexible law (xy)x = x(yx) gives A(p, x, p) = 0 for every p
/// and x (`Tower.mul_mul_self_eq'` in the Lean module `FlexibleLaw` of gororoba-math).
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

/// Computes the stability transition function T(x, y).
///
/// T(x, y) = sup { A(a,b,c) | a,b,c in span{x,y} }.
/// This implementation approximates the supremum by random sampling
/// the 2D subspace spanned by x and y.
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

/// Checks if an element acts as a tripotent: p^3 = p.
///
/// Up to `tol` this accepts 0, 1 and -1 alone. The quadratic law x^2 = 2 Re(x) x - N(x) makes every other
/// solution satisfy N(x) = -1 with Re(x) = 0, or N(x) = 0 with Re(x) = 1/2 or -1/2, and N is a sum of
/// squares over the reals (`Tower.mul_mul_self_eq_self_iff` in the Lean module `PotentCounts` of
/// gororoba-math). Other tripotents need a coefficient field in which a sum of squares vanishes.
pub fn is_tripotent(p: &Sedenion, tol: f64) -> bool {
    let p2 = cd_multiply(p, p);
    let p3 = cd_multiply(&p2, p);

    for i in 0..16 {
        if (p3[i] - p[i]).abs() > tol {
            return false;
        }
    }
    true
}

/// Classifies an element into stability strata based on its local associativity domain.
///
/// S0 (Perfect): A = 0
/// S1 (Near): 0 < A <= eps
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
    fn real_sedenion_tripotents_are_scalars() {
        let scalar = |c: f64| {
            let mut x = [0.0; 16];
            x[0] = c;
            x
        };
        for c in [0.0, 1.0, -1.0] {
            assert!(is_tripotent(&scalar(c), 1e-12));
        }
        assert!(!is_tripotent(&scalar(0.5), 1e-12));
        // A unit has e^3 = -e, and (1 + e)/2 and the zero divisor e_1 + e_10 are no tripotents either.
        let mut unit = [0.0; 16];
        unit[1] = 1.0;
        assert!(!is_tripotent(&unit, 1e-12));
        let mut half = scalar(0.5);
        half[1] = 0.5;
        assert!(!is_tripotent(&half, 1e-12));
        let mut divisor = [0.0; 16];
        divisor[1] = 1.0;
        divisor[10] = 1.0;
        assert!(!is_tripotent(&divisor, 1e-12));
    }

    fn basis(i: usize) -> Sedenion {
        let mut x = [0.0; 16];
        x[i] = 1.0;
        x
    }

    #[test]
    fn associator_measure_of_a_basis_triple_is_two() {
        let a = fractional_associativity(&basis(1), &basis(2), &basis(4));
        assert!((a - 2.0).abs() < 1e-12);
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
