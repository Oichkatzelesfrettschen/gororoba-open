// SPDX-License-Identifier: GPL-2.0-or-later
//! Borcherds-Kac-Moody root lattice `II_{1,1}` of the Monster Lie algebra `m`.
//!
//! Borcherds (1992) constructs the Monster Lie algebra as a generalized Kac-Moody
//! (Borcherds-Kac-Moody) algebra graded by the even unimodular Lorentzian lattice
//! `II_{1,1} = Z^2` with symmetric bilinear form
//!
//! ```text
//! <(m_1, n_1), (m_2, n_2)> = -(m_1 * n_2 + m_2 * n_1),
//! <(m, n), (m, n)> = -2 * m * n.
//! ```
//!
//! The unique real simple root is `alpha_{-1} = (1, -1)` of squared norm `+2`,
//! whose Weyl reflection swaps `(m, n) -> (n, m)`. The imaginary simple roots are
//! `(1, n)` for `n >= 1`, each with multiplicity `c(n)` (the `q^n` coefficient of
//! `J(q) = j(q) - 744`), and the Weyl vector is `rho = (1, 0)`. Every nonzero
//! root `(m, n)` has multiplicity `c(m * n)` (for `m * n >= -1`), producing the
//! Weyl-Kac-Borcherds denominator identity
//!
//! ```text
//! p^-1 prod_{m > 0, n in Z} (1 - p^m q^n)^{c(m * n)} = J(p) - J(q).
//! ```
//!
//! # References
//! - Borcherds (1992), "Monstrous moonshine and monstrous Lie superalgebras",
//!   Invent. Math. 109, 405-444

/// A vector `(m, n)` in the even unimodular Lorentzian lattice `II_{1,1}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BorcherdsRoot {
    pub m: i64,
    pub n: i64,
}

impl BorcherdsRoot {
    /// Construct `(m, n)` in `II_{1,1}`.
    pub const fn new(m: i64, n: i64) -> Self {
        Self { m, n }
    }

    /// The unique real simple root `(1, -1)` of squared norm `+2`.
    pub const fn real_simple_root() -> Self {
        Self { m: 1, n: -1 }
    }

    /// The Weyl vector `rho = (1, 0)` satisfying `<rho, (1, -1)> = 1`.
    pub const fn weyl_vector() -> Self {
        Self { m: 1, n: 0 }
    }

    /// Lorentzian inner product `<(m_1, n_1), (m_2, n_2)> = -(m_1 * n_2 + m_2 * n_1)`,
    /// evaluated in `i128` with per-term negation so arbitrary `i64` pairs (including
    /// `(i64::MIN, i64::MIN)` whose inner product is `-2^127 == i128::MIN`) never overflow.
    pub const fn inner(self, other: Self) -> i128 {
        -((self.m as i128) * (other.n as i128)) - ((self.n as i128) * (other.m as i128))
    }

    /// Squared norm `<alpha, alpha> = -2 * m * n`, evaluated in `i128`.
    pub const fn norm_sq(self) -> i128 {
        -2 * (self.m as i128) * (self.n as i128)
    }

    /// Whether this vector is a real root (`norm_sq == 2`, i.e., `m * n == -1`).
    pub const fn is_real_root(self) -> bool {
        self.norm_sq() == 2
    }

    /// Whether this vector is a nonzero isotropic lattice vector (`norm_sq == 0`, `(m, n) != (0, 0)`).
    /// Isotropic vectors carry multiplicity `c(0) = 0` in the Monster Lie algebra.
    pub const fn is_isotropic(self) -> bool {
        (self.m != 0 || self.n != 0) && self.norm_sq() == 0
    }

    /// Whether this vector is a strictly timelike imaginary root (`norm_sq < 0`, i.e. `m * n > 0`),
    /// matching the nonzero-multiplicity imaginary roots (`c(m * n) > 0`) of the Monster Lie algebra.
    pub const fn is_imaginary(self) -> bool {
        self.norm_sq() < 0
    }

    /// Whether `(m, n)` is a positive root of the Monster Lie algebra (`m > 0`, or
    /// `m == 0` is excluded since `c(0) = 0`; positive roots satisfy `m > 0` with
    /// `n >= -1`, where `(1, -1)` is the sole positive real root and `(m, n)` with
    /// `m, n >= 1` are the positive imaginary roots).
    pub const fn is_positive_monster_root(self) -> bool {
        (self.m == 1 && self.n == -1) || (self.m >= 1 && self.n >= 1)
    }

    /// Weyl reflection across the real simple root `alpha = (1, -1)`:
    /// `s_alpha(m, n) = (m, n) - <(m, n), (1, -1)> (1, -1) = (n, m)` (overflow-free for all `i64`).
    pub const fn weyl_reflect(self) -> Self {
        Self {
            m: self.n,
            n: self.m,
        }
    }

    /// Coordinate sum `a + b` in `II_{1,1}`.
    pub const fn add(self, other: Self) -> Self {
        Self {
            m: self.m + other.m,
            n: self.n + other.n,
        }
    }

    /// Coordinate difference `a - b` in `II_{1,1}`.
    pub const fn sub(self, other: Self) -> Self {
        Self {
            m: self.m - other.m,
            n: self.n - other.n,
        }
    }
}

/// Root-system descriptor for Borcherds' Monster Lie algebra over `II_{1,1}`.
#[derive(Clone, Debug)]
pub struct BorcherdsMonsterRootSystem {
    /// Tabulated modular coefficients `c(0), c(1), ..., c(max_k)` of `J(q) = j(q) - 744`.
    j_coeffs: Vec<u128>,
}

impl BorcherdsMonsterRootSystem {
    /// Create from tabulated `J(q)` coefficients starting at `c(0) = 0`.
    ///
    /// # Panics
    /// Panics if `j_coeffs` is empty or `j_coeffs[0] != 0`.
    pub fn from_j_coefficients(j_coeffs: Vec<u128>) -> Self {
        assert!(
            !j_coeffs.is_empty() && j_coeffs[0] == 0,
            "J(q) = j(q) - 744 must satisfy c(0) = 0"
        );
        Self { j_coeffs }
    }

    /// Root multiplicity `mult(m, n) = c(m * n)` of a nonzero vector `(m, n)` in `II_{1,1}`,
    /// returning `Some(1)` for the real roots `(1, -1)` and `(-1, 1)`, `Some(0)` when `m * n == 0`
    /// or `m * n < -1`, and `None` when `m * n` exceeds the tabulated bound.
    pub fn root_multiplicity(&self, root: BorcherdsRoot) -> Option<u128> {
        if root.m == 0 && root.n == 0 {
            return Some(0);
        }
        let prod = root.m.checked_mul(root.n)?;
        if prod == -1 {
            Some(1)
        } else if prod < -1 || prod == 0 {
            Some(0)
        } else {
            let idx = usize::try_from(prod).ok()?;
            self.j_coeffs.get(idx).copied()
        }
    }

    /// Enumerate all positive Monster roots `(m, n)` with `1 <= m <= max_m` and `-1 <= n <= max_n`
    /// carrying nonzero multiplicity, paired with their multiplicities.
    pub fn positive_roots_up_to(&self, max_m: i64, max_n: i64) -> Vec<(BorcherdsRoot, u128)> {
        let mut out = Vec::new();
        for m in 1..=max_m {
            for n in -1..=max_n {
                let r = BorcherdsRoot::new(m, n);
                if let Some(mult) = self.root_multiplicity(r)
                    && mult > 0
                {
                    out.push((r, mult));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ii_1_1_real_simple_root_and_weyl_reflection() {
        let alpha = BorcherdsRoot::real_simple_root();
        let rho = BorcherdsRoot::weyl_vector();
        assert_eq!(alpha.norm_sq(), 2);
        assert!(alpha.is_real_root());
        assert!(!alpha.is_imaginary());
        assert_eq!(rho.inner(alpha), 1);

        // Weyl reflection sends (m, n) -> (n, m), is involutive, and preserves inner products.
        let v = BorcherdsRoot::new(3, 5);
        let w = BorcherdsRoot::new(2, -1);
        let sv = v.weyl_reflect();
        let sw = w.weyl_reflect();
        assert_eq!(sv, BorcherdsRoot::new(5, 3));
        assert_eq!(sv.weyl_reflect(), v);
        assert_eq!(sv.inner(sw), v.inner(w));
        assert_eq!(alpha.weyl_reflect(), BorcherdsRoot::new(-1, 1));
    }

    #[test]
    fn test_borcherds_monster_root_multiplicities() {
        let sys = BorcherdsMonsterRootSystem::from_j_coefficients(vec![
            0,
            196_884,
            21_493_760,
            864_299_970,
            20_245_856_256,
        ]);
        assert_eq!(sys.root_multiplicity(BorcherdsRoot::new(1, -1)), Some(1));
        assert!(BorcherdsRoot::new(1, 0).is_isotropic());
        assert!(!BorcherdsRoot::new(1, 0).is_imaginary());
        assert_eq!(sys.root_multiplicity(BorcherdsRoot::new(1, 0)), Some(0));
        assert!(BorcherdsRoot::new(1, 1).is_imaginary());
        assert_eq!(
            sys.root_multiplicity(BorcherdsRoot::new(1, 1)),
            Some(196_884)
        );
        // Large coordinates remain overflow-free across the entire i64 domain, including i64::MIN.
        let big = BorcherdsRoot::new(1i64 << 32, 1i64 << 32);
        assert_eq!(big.norm_sq(), -2i128 * (1i128 << 64));
        assert_eq!(big.weyl_reflect(), big);
        let ext = BorcherdsRoot::new(i64::MIN, i64::MIN);
        assert_eq!(ext.inner(ext), i128::MIN);
        assert_eq!(ext.norm_sq(), i128::MIN);
        assert_eq!(
            sys.root_multiplicity(BorcherdsRoot::new(2, 2)),
            Some(20_245_856_256)
        );
        assert_eq!(sys.root_multiplicity(BorcherdsRoot::new(2, -1)), Some(0));
        let pos = sys.positive_roots_up_to(2, 2);
        assert_eq!(pos.len(), 5); // (1,-1), (1,1), (1,2), (2,1), (2,2)
    }
}
