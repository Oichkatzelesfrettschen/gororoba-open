//! Clifford Algebra Cl(p,q) Construction.
//!
//! Implements Clifford algebras with signature (p,q), where p is the number of
//! basis vectors squaring to +1 and q is the number squaring to -1.
//!
//! Multiplication rule for basis vectors:
//! - e_i^2 = +1 for i in 1..p+1 (positive signature)
//! - e_j^2 = -1 for j in p+1..p+q+1 (negative signature)
//! - e_i * e_j = -e_j * e_i for i != j (antisymmetric)
//!
//! Unlike Cayley-Dickson construction, Clifford algebras provide geometric meaning
//! through their connection to quadratic forms and geometric algebra.

/// Clifford algebra signature Cl(p,q): p positive, q negative basis vectors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CliffordSignature {
    pub p: usize, // Number of e_i^2 = +1
    pub q: usize, // Number of e_j^2 = -1
}

impl CliffordSignature {
    /// Create a Clifford signature with p positive and q negative basis vectors.
    pub fn new(p: usize, q: usize) -> Self {
        CliffordSignature { p, q }
    }

    /// Total dimension of the algebra (2^(p+q)).
    pub fn dim(&self) -> usize {
        1 << (self.p + self.q)
    }

    /// Euclidean square of basis vector k in the geometric sense.
    /// Returns +1 if k is in positive part `[1..p+1]`, -1 if in negative part `[p+1..p+q+1]`.
    pub fn basis_square(&self, k: usize) -> i32 {
        if k <= self.p {
            1 // Positive signature basis
        } else if k <= self.p + self.q {
            -1 // Negative signature basis
        } else {
            panic!(
                "basis_square: k={} out of range for Cl({},{})",
                k, self.p, self.q
            )
        }
    }

    /// Cl(0,1) ≅ C (Complex numbers)
    pub fn complex() -> Self {
        Self::new(0, 1)
    }

    /// Cl(0,2) ≅ H (Quaternions)
    pub fn quaternions() -> Self {
        Self::new(0, 2)
    }

    /// Cl(3,0) ≅ H \oplus H (Pauli algebra structure related)
    pub fn split_biquaternions() -> Self {
        Self::new(3, 0)
    }

    /// Cl(1,3) ≅ Spacetime algebra (Minkowski signature)
    pub fn spacetime() -> Self {
        Self::new(1, 3)
    }

    /// Cl(3,1) ≅ Majorana / Dirac structure (alternate Minkowski signature)
    pub fn spacetime_alternate() -> Self {
        Self::new(3, 1)
    }
}

/// The product of two basis blades of Cl(p, q), each a bitmask of its generators: its sign and its blade.
///
/// Moving the generators of `b` past the higher ones of `a` gives one sign for each swap, and each shared generator
/// contributes its square, +1 below `p` and -1 from `p` on.
pub fn clifford_basis_product(p: usize, q: usize, a_mask: usize, b_mask: usize) -> (f64, usize) {
    let swaps: u32 = (0..p + q)
        .filter(|k| b_mask >> k & 1 == 1)
        .map(|k| (a_mask >> (k + 1)).count_ones())
        .sum();
    let negative_squares = ((a_mask & b_mask) >> p).count_ones();
    let sign = if (swaps + negative_squares).is_multiple_of(2) {
        1.0
    } else {
        -1.0
    };
    (sign, a_mask ^ b_mask)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clifford_signature_basic() {
        let cl_2_0 = CliffordSignature::new(2, 0); // Euclidean signature
        assert_eq!(cl_2_0.dim(), 4);
        assert_eq!(cl_2_0.basis_square(1), 1);
        assert_eq!(cl_2_0.basis_square(2), 1);

        let cl_1_1 = CliffordSignature::new(1, 1); // Spacetime signature
        assert_eq!(cl_1_1.dim(), 4);
        assert_eq!(cl_1_1.basis_square(1), 1);
        assert_eq!(cl_1_1.basis_square(2), -1);
    }

    /// Applies a blade to a basis state in the Jordan-Wigner representation: the new state and the power of i.
    ///
    /// Generator k is Z on every qubit below k and X on qubit k, times i when its square is -1.
    fn apply_blade(p: usize, n: usize, blade: usize, state: usize) -> (usize, u32) {
        (0..n)
            .rev()
            .filter(|k| blade >> k & 1 == 1)
            .fold((state, 0), |(state, power), k| {
                let minus = (state & ((1 << k) - 1)).count_ones();
                (
                    state ^ (1 << k),
                    (power + 2 * minus + u32::from(k >= p)) % 4,
                )
            })
    }

    #[test]
    fn test_basis_products_agree_with_a_matrix_representation() {
        for n in 1..=5 {
            for p in 0..=n {
                for a in 0..1 << n {
                    for b in 0..1 << n {
                        let (sign, blade) = clifford_basis_product(p, n - p, a, b);
                        assert!(sign.abs() == 1.0 && blade < 1 << n);
                        let sign_power = if sign < 0.0 { 2 } else { 0 };
                        for state in 0..1 << n {
                            let (middle, first) = apply_blade(p, n, b, state);
                            let (left, second) = apply_blade(p, n, a, middle);
                            let (right, power) = apply_blade(p, n, blade, state);
                            assert_eq!(
                                (left, (first + second) % 4),
                                (right, (power + sign_power) % 4),
                                "Cl({p},{}) {a:b} * {b:b}",
                                n - p
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_clifford_basis_anticommutation() {
        // e_1 * e_2 = -e_2 * e_1 in any Clifford algebra
        let (sign_12, mask_12) = clifford_basis_product(2, 0, 1, 2);
        let (sign_21, mask_21) = clifford_basis_product(2, 0, 2, 1);

        // Masks should be the same (e_1 e_2 and e_2 e_1 differ only in sign)
        assert_eq!(mask_12, mask_21);
        // Signs should be opposite
        assert_eq!(sign_12, -sign_21);
    }

    #[test]
    fn test_clifford_basis_square_euclidean() {
        // In Cl(2,0): e_1^2 = +1, e_2^2 = +1
        let (sign, mask) = clifford_basis_product(2, 0, 1, 1);
        assert_eq!(mask, 0); // Result is scalar
        assert_eq!(sign, 1.0); // e_1^2 = +1
    }

    #[test]
    fn test_clifford_basis_square_spacetime() {
        // In Cl(1,1): e_1^2 = +1, e_2^2 = -1
        let (sign1, mask1) = clifford_basis_product(1, 1, 1, 1);
        assert_eq!(mask1, 0);
        assert_eq!(sign1, 1.0); // e_1^2 = +1

        let (sign2, mask2) = clifford_basis_product(1, 1, 2, 2);
        assert_eq!(mask2, 0);
        assert_eq!(sign2, -1.0); // e_2^2 = -1
    }

    #[test]
    fn test_phase3a_clifford_vs_cd_comparison() {
        // Phase 3a: Compare Clifford algebras to Cayley-Dickson results from Phase 2.
        // Hypothesis: Both exhibit non-commutativity, but via different mechanisms.
        // - CD: Non-commutativity via conjugation asymmetry in doubling formula
        // - Clifford: Non-commutativity via antisymmetric basis multiplication (e_i e_j = -e_j e_i)

        // Test Cl(1,0) - simple 2D example (same as complex numbers in CD)
        let sig_euclidean_1 = CliffordSignature::new(1, 0);
        assert_eq!(sig_euclidean_1.dim(), 2);

        // e_0 = 1 (scalar)
        // e_1: e_1^2 = +1
        // Basis: {1, e_1}

        // Test commutativity of Cl(1,0)
        // For Cl(1,0): commutativity should hold (abelian group multiplication)
        let (s01, m01) = clifford_basis_product(1, 0, 0, 1); // 1 * e_1
        let (s10, m10) = clifford_basis_product(1, 0, 1, 0); // e_1 * 1
        assert_eq!(s01, s10);
        assert_eq!(m01, m10);
        eprintln!("  Cl(1,0): scalar and basis commute (expected for low dimension)");

        // Test Cl(2,0) - Euclidean 2D plane (4D algebra)
        let sig_euclidean_2 = CliffordSignature::new(2, 0);
        assert_eq!(sig_euclidean_2.dim(), 4);

        // e_1 * e_2 vs e_2 * e_1 should differ in sign
        let (sign_12, _mask_12) = clifford_basis_product(2, 0, 1, 2);
        let (sign_21, _mask_21) = clifford_basis_product(2, 0, 2, 1);
        assert_eq!(
            sign_12, -sign_21,
            "Clifford: anticommutation e_i e_j = -e_j e_i"
        );
        eprintln!(
            "  Cl(2,0): e_1 e_2 = {} * e_12, e_2 e_1 = {} * e_12 (anticommutative)",
            sign_12, sign_21
        );

        // Test Cl(1,1) - Spacetime signature (4D algebra)
        let sig_spacetime = CliffordSignature::new(1, 1);
        assert_eq!(sig_spacetime.dim(), 4);

        // In spacetime: e_1^2 = +1, e_2^2 = -1
        let (sq1, _) = clifford_basis_product(1, 1, 1, 1);
        let (sq2, _) = clifford_basis_product(1, 1, 2, 2);
        assert_eq!(sq1, 1.0);
        assert_eq!(sq2, -1.0);
        eprintln!(
            "  Cl(1,1): e_1^2 = {}, e_2^2 = {} (spacetime signature verified)",
            sq1, sq2
        );
    }

    #[test]
    fn test_phase3a_clifford_dimensional_progression() {
        // Phase 3a: Test Clifford algebras across dimensions 2,4,8 to see pattern.
        // Dims 2,4,8,16,... correspond to n=1,2,3,4,... basis vectors.

        let dimensions = vec![1, 2, 3, 4];
        eprintln!("\n  Phase 3a: Clifford algebra dimensional progression");

        for n in dimensions {
            // Create Cl(n,0) - all positive signature
            let sig = CliffordSignature::new(n, 0);
            let dim_algebra = sig.dim();
            eprintln!(
                "  Cl({},0): {} = 2^{} dimensional algebra",
                n, dim_algebra, n
            );

            // Create Cl(0,n) - all negative signature
            let sig_neg = CliffordSignature::new(0, n);
            assert_eq!(sig_neg.dim(), dim_algebra);
            eprintln!(
                "  Cl(0,{}): {} = 2^{} dimensional algebra",
                n, dim_algebra, n
            );
        }

        eprintln!(
            "  Observation: Dimension grows as 2^n, matching Cayley-Dickson tower (dims 1,2,4,8,16...)"
        );
    }

    // ========================================================================
    // PHASE 3a STEP 1: COMPREHENSIVE CLIFFORD DIM=4 SIGNATURE CENSUS
    // ========================================================================
    // Tests all Cl(p,q) signatures with p+q=2 (dim=4) for fundamental properties
    // to establish commutativity behavior and compare to Phase 2 CD results.
    // ========================================================================

    // ========================================================================
    // PHASE 3a STEP 2: CLIFFORD DIM=8 SIGNATURE CENSUS
    // ========================================================================
    // Tests representative Cl(p,q) signatures with p+q=3 (dim=8) to verify
    // whether the dim=4 commutativity pattern (selective vs universal) scales.
    // ========================================================================

    // ========================================================================
    // PHASE 3a STEP 3: CLIFFORD DIM=16 SIGNATURE CENSUS + COMPLETION
    // ========================================================================
    // Tests representative Cl(p,q) signatures with p+q=4 (dim=16) to complete
    // Phase 3a census and verify selective commutativity pattern at sedenion scale.
    // ========================================================================

    fn signatures(generators: usize) -> impl Iterator<Item = (usize, usize)> {
        (0..=generators).map(move |p| (p, generators - p))
    }

    #[test]
    fn test_basis_blades_associate_in_every_signature() {
        assert_eq!(clifford_basis_product(2, 0, 0b01, 0b11), (1.0, 0b10));
        assert_eq!(clifford_basis_product(2, 0, 0b11, 0b11), (-1.0, 0));
        for (p, q) in (1..=4).flat_map(signatures) {
            let product = |a, b| clifford_basis_product(p, q, a, b);
            let dim = 1 << (p + q);
            for (a, b, c) in (0..dim * dim * dim).map(|n| (n / dim / dim, n / dim % dim, n % dim)) {
                let (ab_sign, ab) = product(a, b);
                let (bc_sign, bc) = product(b, c);
                let (left_sign, left) = product(ab, c);
                let (right_sign, right) = product(a, bc);
                assert_eq!(left, right);
                assert_eq!(ab_sign * left_sign, bc_sign * right_sign, "Cl({p},{q})");
            }
        }
    }

    /// A blade outside the center commutes with half of all blades. The center is spanned by 1, and for an odd number
    /// of generators by the product of all of them too.
    #[test]
    fn test_commuting_blade_pairs_in_every_signature() {
        for (generators, commuting, pairs) in [(2, 3, 6), (3, 16, 28), (4, 60, 120)] {
            for (p, q) in signatures(generators) {
                let dim = 1 << generators;
                let count = (0..dim)
                    .flat_map(|a| (a + 1..dim).map(move |b| (a, b)))
                    .filter(|&(a, b)| {
                        clifford_basis_product(p, q, a, b) == clifford_basis_product(p, q, b, a)
                    })
                    .count();
                assert_eq!(
                    (count, dim * (dim - 1) / 2),
                    (commuting, pairs),
                    "Cl({p},{q})"
                );
                for a in 0..dim {
                    let commuting = (0..dim)
                        .filter(|&b| {
                            clifford_basis_product(p, q, a, b) == clifford_basis_product(p, q, b, a)
                        })
                        .count();
                    let central = a == 0 || (generators % 2 == 1 && a == dim - 1);
                    assert_eq!(commuting, if central { dim } else { dim / 2 });
                }
            }
        }
    }
}
