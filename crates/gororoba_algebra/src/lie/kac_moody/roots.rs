//! Kac-Moody root systems and individual roots.
//!
//! - [`KacMoodyRootSystem`] -- a generic finite-or-infinite root system built
//!   from a [`super::GeneralizedCartanMatrix`]. Stores simple roots, coroots,
//!   and an optional null direction `delta` (used by affine algebras).
//! - [`KacMoodyRoot`] / [`RootType`] -- a single root in `R^rank x Z^null`,
//!   classified as Real, ImaginaryNull, or ImaginaryNonNull. Real roots
//!   correspond to root vectors of finite or affine type; imaginary roots
//!   appear at and beyond the affine boundary.
//!
//! Specialized E-series root systems live in [`super::e_series`] and reuse
//! these types.

use super::GeneralizedCartanMatrix;

/// Simple roots and coroots of a generalized Cartan matrix, in integer coordinates.
///
/// Weights are written in the basis of the simple roots, so `simple_roots` is the
/// identity and row `i` of `simple_coroots` holds the values
/// `<alpha_j, alpha_i^v> = a_ij`. The simple roots stay independent when the
/// Cartan matrix is singular, as at `E_9`.
#[derive(Debug, Clone)]
pub struct KacMoodyRootSystem {
    /// Simple roots (alpha_1, ..., alpha_n) as coordinate vectors
    pub simple_roots: Vec<Vec<i32>>,
    /// Simple coroots (alpha_1^v, ..., alpha_n^v) as linear forms on the coordinates
    pub simple_coroots: Vec<Vec<i32>>,
    /// The GCM
    pub cartan_matrix: GeneralizedCartanMatrix,
}

impl KacMoodyRootSystem {
    /// Create a root system from a GCM in the basis of its simple roots.
    pub fn from_gcm(gcm: GeneralizedCartanMatrix) -> Self {
        let n = gcm.rank();
        Self {
            simple_roots: (0..n)
                .map(|i| (0..n).map(|j| i32::from(i == j)).collect())
                .collect(),
            simple_coroots: (0..n)
                .map(|i| (0..n).map(|j| gcm.get(i, j)).collect())
                .collect(),
            cartan_matrix: gcm,
        }
    }

    /// Apply the simple reflection s_i(lambda) = lambda - <lambda, alpha_i^v> alpha_i.
    pub fn simple_reflection(&self, weight: &[i32], i: usize) -> Vec<i32> {
        let pairing: i32 = weight
            .iter()
            .zip(&self.simple_coroots[i])
            .map(|(w, c)| w * c)
            .sum();
        weight
            .iter()
            .zip(&self.simple_roots[i])
            .map(|(w, r)| w - pairing * r)
            .collect()
    }
}

// === Extended E-series Root Systems ===

/// Root type for affine and indefinite Kac-Moody algebras.
///
/// Coordinates are stored doubled: every E-series root coordinate is an integer
/// or a half-integer, so twice the coordinate is an exact integer.
#[derive(Debug, Clone, PartialEq)]
pub struct KacMoodyRoot {
    /// Twice the finite part in R^n (embedding of simple roots)
    pub finite_doubled: Vec<i32>,
    /// Affine/imaginary level (coefficient of delta)
    pub level: i32,
    /// For E10+: twice the additional Lorentzian coordinates
    pub lorentz_doubled: Vec<i32>,
    /// Real/imaginary classification
    pub root_type: RootType,
}

/// Classification of roots in Kac-Moody algebras.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RootType {
    /// Real roots: have squared length > 0
    Real,
    /// Imaginary roots: have squared length <= 0
    Imaginary,
    /// Null roots (affine algebras): squared length = 0
    Null,
}

impl KacMoodyRoot {
    /// Create a real root from doubled finite coordinates.
    pub fn real(finite_doubled: Vec<i32>) -> Self {
        Self {
            finite_doubled,
            level: 0,
            lorentz_doubled: vec![],
            root_type: RootType::Real,
        }
    }

    /// Create an affine root at a given level from doubled finite coordinates.
    pub fn affine(finite_doubled: Vec<i32>, level: i32) -> Self {
        Self {
            finite_doubled,
            level,
            lorentz_doubled: vec![],
            root_type: if level == 0 {
                RootType::Real
            } else {
                RootType::Imaginary
            },
        }
    }

    /// Create a root with Lorentzian extension (for E10+) from doubled coordinates.
    pub fn lorentzian(finite_doubled: Vec<i32>, level: i32, lorentz_doubled: Vec<i32>) -> Self {
        Self {
            finite_doubled,
            level,
            lorentz_doubled,
            root_type: RootType::Real, // Will be determined by norm
        }
    }

    /// The finite part as floating-point coordinates.
    pub fn finite_coords(&self) -> Vec<f64> {
        self.finite_doubled
            .iter()
            .map(|&x| f64::from(x) * 0.5)
            .collect()
    }

    /// The Lorentzian coordinates as floating-point values.
    pub fn lorentz_coords(&self) -> Vec<f64> {
        self.lorentz_doubled
            .iter()
            .map(|&x| f64::from(x) * 0.5)
            .collect()
    }

    /// Compute the squared norm using the appropriate inner product.
    pub fn norm_squared(&self, signature: &[i32]) -> f64 {
        // Finite part: positive definite
        let finite: i64 = self
            .finite_doubled
            .iter()
            .map(|&x| i64::from(x) * i64::from(x))
            .sum();

        // Lorentzian part: use signature
        let lorentz: i64 = self
            .lorentz_doubled
            .iter()
            .zip(signature)
            .map(|(&x, &sign)| i64::from(sign) * i64::from(x) * i64::from(x))
            .sum();

        (finite + lorentz) as f64 * 0.25
    }

    /// Add two roots.
    pub fn add(&self, other: &Self) -> Self {
        let sum = |a: &[i32], b: &[i32]| -> Vec<i32> {
            let mut out = vec![0; a.len().max(b.len())];
            for (o, &x) in out.iter_mut().zip(a) {
                *o += x;
            }
            for (o, &x) in out.iter_mut().zip(b) {
                *o += x;
            }
            out
        };

        Self {
            finite_doubled: sum(&self.finite_doubled, &other.finite_doubled),
            level: self.level + other.level,
            lorentz_doubled: sum(&self.lorentz_doubled, &other.lorentz_doubled),
            root_type: RootType::Real, // Will be recomputed
        }
    }
}
