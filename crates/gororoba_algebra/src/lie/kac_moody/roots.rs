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

/// Root system representation for Kac-Moody algebras.
#[derive(Debug, Clone)]
pub struct KacMoodyRootSystem {
    /// Simple roots (alpha_1, ..., alpha_n) as column vectors
    pub simple_roots: Vec<Vec<f64>>,
    /// Simple coroots (alpha_1^v, ..., alpha_n^v)
    pub simple_coroots: Vec<Vec<f64>>,
    /// The GCM
    pub cartan_matrix: GeneralizedCartanMatrix,
}

impl KacMoodyRootSystem {
    /// Create a root system from a GCM using the standard realization.
    pub fn from_gcm(gcm: GeneralizedCartanMatrix) -> Self {
        let n = gcm.rank();

        // Standard realization in R^n (for finite case)
        // Simple roots are rows of the identity matrix scaled by 2
        // Coroots are adjusted for non-simply-laced cases

        let simple_roots: Vec<Vec<f64>> = (0..n)
            .map(|i| {
                let mut root = vec![0.0; n];
                root[i] = 1.0;
                root
            })
            .collect();

        // For simply-laced, coroots = roots
        // For non-simply-laced, need to adjust by root lengths
        let simple_coroots = simple_roots.clone();

        Self {
            simple_roots,
            simple_coroots,
            cartan_matrix: gcm,
        }
    }

    /// Apply a simple reflection s_i to a weight vector.
    pub fn simple_reflection(&self, weight: &[f64], i: usize) -> Vec<f64> {
        let mut result = weight.to_vec();

        // s_i(lambda) = lambda - <lambda, alpha_i^v> * alpha_i
        let pairing: f64 = weight
            .iter()
            .zip(&self.simple_coroots[i])
            .map(|(w, c)| w * c)
            .sum();

        for (r_j, &s_ij) in result.iter_mut().zip(self.simple_roots[i].iter()) {
            *r_j -= pairing * s_ij;
        }

        result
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
