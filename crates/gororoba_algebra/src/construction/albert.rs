//! Albert algebra J_3(O): exceptional Jordan algebra of 3x3 Hermitian
//! matrices over the octonions.
//!
//! Dimension: 27 = 3*1 (diagonal reals) + 3*8 (off-diagonal octonions)
//!
//! An element X in J_3(O) is:
//!   X = `[ xi_1    x_3     x_2  ]`
//!       `[ x_3*    xi_2    x_1  ]`
//!       `[ x_2*    x_1*    xi_3 ]`
//!
//! where xi_1, xi_2, xi_3 in R and x_1, x_2, x_3 in O (octonions).
//! The * denotes octonion conjugation.
//!
//! # Jordan product
//! X . Y = (XY + YX) / 2 (symmetric product of Hermitian matrices)
//!
//! # Characteristic equation (Freudenthal)
//! lambda^3 - Tr(X) lambda^2 + S_2(X) lambda - det(X) = 0
//!
//! where:
//! - Tr(X) = xi_1 + xi_2 + xi_3
//! - S_2(X) = xi_1*xi_2 + xi_2*xi_3 + xi_3*xi_1 - |x_1|^2 - |x_2|^2 - |x_3|^2
//! - det(X) = xi_1*xi_2*xi_3 + 2*Re((x_3*x_1)*conj(x_2))
//!   - xi_1*|x_1|^2 - xi_2*|x_2|^2 - xi_3*|x_3|^2
//!
//! The conjugate on x_2 belongs to this layout: the product x_3 x_1 fills the (1,3)
//! place that x_2 holds. The form 2*Re(x_1*x_2*x_3) belongs to the cyclic layout,
//! which holds x_2 at (3,1).
//!
//! # Eigenvalue spread
//! Let X_0 = X - Tr(X)/3, N = Tr(X_0^2)/2 and D = det(X_0). The eigenvalues of X_0 are the
//! roots of t^3 - N t - D = 0, all real, and half the distance delta between the largest and
//! the least satisfies
//!
//!   3N/4 <= delta^2 <= N,
//!
//! with delta^2 = N exactly when D = 0, where the spectrum is equally spaced, and
//! delta^2 = 3N/4 exactly when two eigenvalues meet. With a zero trace-free diagonal,
//! N = |x_1|^2 + |x_2|^2 + |x_3|^2.
//!
//! The value delta^2 = 3/8 of Singh (arXiv:2205.06614) is N of the three charged-fermion
//! matrices chosen there: equal diagonal entries, squared norms with sum 3/8 and a zero real
//! triple product. The neutrino matrix has N = 3/4. Scaling the off-diagonal entries by r
//! multiplies both by r^2. Singh (arXiv:2508.10131, "A real
//! Jordan spectrum and its unfixed spacing") states that the algebra leaves the spacing free.
//!
//! # Literature
//! - Singh (arXiv:2205.06614): Jordan matrices with squared norms 3/8 and 3/4
//! - Singh (arXiv:2508.10131): equally spaced spectrum in the real algebra
//! - Schafer (1966): Introduction to Non-Associative Algebras
//! - Baez (2001): The Octonions (math/0105155)

use crate::{
    construction::complex_octonion::ComplexOctonion,
    physics::octonion_field::{oct_conjugate, oct_multiply, oct_norm_sq},
};
use num_complex::Complex;

pub mod observable;
pub use observable::{AlbertLinearizedAssociator, AlbertObservableError};

/// An element of the complexified Albert algebra $J_3(\mathbb{O}_\mathbb{C})$.
///
/// Layout: 3 complex diagonal entries + 3 complex octonion off-diagonal entries.
///
/// The matrix is:
///   `[ d[0]`     o`[2]`    o`[1]`  ]
///   `[ o[2]`*    d`[1]`    o`[0]`  ]
///   `[ o[1]`*    o`[0]`*   d`[2]`  ]
///
/// where * denotes octonion conjugation, linear over the complex scalars. The trace,
/// S_2 and determinant are then complex polynomials in the 27 complex coordinates.
#[derive(Debug, Clone)]
pub struct ComplexAlbertElement {
    pub diag: [Complex<f64>; 3],
    pub off: [ComplexOctonion; 3],
}

impl ComplexAlbertElement {
    pub fn zero() -> Self {
        Self {
            diag: [Complex::new(0.0, 0.0); 3],
            off: [ComplexOctonion::zero(); 3],
        }
    }

    pub fn trace(&self) -> Complex<f64> {
        self.diag[0] + self.diag[1] + self.diag[2]
    }

    /// Second symmetric function S_2(X).
    pub fn s2(&self) -> Complex<f64> {
        let d = &self.diag;
        let cross_diag = d[0] * d[1] + d[1] * d[2] + d[2] * d[0];
        let norm_sq_sum = self.off[0].norm_sq_complex()
            + self.off[1].norm_sq_complex()
            + self.off[2].norm_sq_complex();
        cross_diag - norm_sq_sum
    }

    /// Determinant: det(X) (Freudenthal formula).
    ///
    /// det(X) = d_1*d_2*d_3 + 2*Re((x_3 * x_1) * conj(x_2)) - sum d_i*|x_i|^2, where Re takes
    /// the e_0 coefficient and |x|^2 is the complex quadratic form.
    pub fn det(&self) -> Complex<f64> {
        let d = &self.diag;
        let triple_diag = d[0] * d[1] * d[2];

        let x3x1 = self.off[2].multiply(&self.off[0]);
        let triple = x3x1.multiply(&self.off[1].conjugate());

        // Re_O(q) = q[0], but it is still a complex number
        let re_triple = Complex::new(2.0 * triple.real[0], 2.0 * triple.imag[0]);

        let diag_norm_terms = d[0] * self.off[0].norm_sq_complex()
            + d[1] * self.off[1].norm_sq_complex()
            + d[2] * self.off[2].norm_sq_complex();

        triple_diag + re_triple - diag_norm_terms
    }

    /// Characteristic polynomial coefficients `[a, b, c]` where
    /// lambda^3 - a*lambda^2 + b*lambda - c = 0.
    pub fn characteristic_coefficients(&self) -> (Complex<f64>, Complex<f64>, Complex<f64>) {
        (self.trace(), self.s2(), self.det())
    }
}

///
/// Layout: 3 real diagonal entries + 3 octonion off-diagonal entries = 27D.
///
/// The matrix is:
///   `[ d[0]`     o`[2]`    o`[1]`  ]
///   `[ o[2]`*    d`[1]`    o`[0]`  ]
///   `[ o[1]`*    o`[0]`*   d`[2]`  ]
///
/// where * denotes octonion conjugation.
#[derive(Debug, Clone)]
pub struct AlbertElement {
    /// Diagonal entries: xi_1, xi_2, xi_3 (real)
    pub diag: [f64; 3],
    /// Off-diagonal octonion entries: x_1, x_2, x_3
    /// x_1 = (2,3) entry, x_2 = (1,3) entry, x_3 = (1,2) entry
    pub off: [[f64; 8]; 3],
}

impl AlbertElement {
    /// Create an element from diagonal entries only (off-diagonal zero).
    pub fn diagonal(d0: f64, d1: f64, d2: f64) -> Self {
        Self {
            diag: [d0, d1, d2],
            off: [[0.0; 8]; 3],
        }
    }

    /// Create the zero element.
    pub fn zero() -> Self {
        Self {
            diag: [0.0; 3],
            off: [[0.0; 8]; 3],
        }
    }

    /// Create an element with all entries specified.
    pub fn new(diag: [f64; 3], off: [[f64; 8]; 3]) -> Self {
        Self { diag, off }
    }

    /// Coordinates are the three diagonal entries followed by the eight
    /// components of `off[0]`, `off[1]`, and `off[2]`, in that order.
    pub fn coordinates(&self) -> [f64; 27] {
        std::array::from_fn(|index| {
            if index < 3 {
                self.diag[index]
            } else {
                self.off[(index - 3) / 8][(index - 3) % 8]
            }
        })
    }

    pub fn from_coordinates(coordinates: [f64; 27]) -> Self {
        Self {
            diag: std::array::from_fn(|index| coordinates[index]),
            off: std::array::from_fn(|block| {
                std::array::from_fn(|component| coordinates[3 + 8 * block + component])
            }),
        }
    }

    /// The trace inner product is `Tr(X . Y)`. Each off-diagonal component
    /// appears twice in the Hermitian matrix, giving Gram weights 2.
    pub fn trace_inner_product(&self, other: &Self) -> f64 {
        self.diag
            .iter()
            .zip(other.diag)
            .map(|(left, right)| left * right)
            .sum::<f64>()
            + 2.0
                * self
                    .off
                    .iter()
                    .flatten()
                    .zip(other.off.iter().flatten())
                    .map(|(left, right)| left * right)
                    .sum::<f64>()
    }

    /// Gram matrix for `coordinates()`, in the trace inner product.
    pub fn coordinate_gram_matrix() -> [[f64; 27]; 27] {
        std::array::from_fn(|row| {
            std::array::from_fn(|column| {
                if row != column {
                    0.0
                } else if row < 3 {
                    1.0
                } else {
                    2.0
                }
            })
        })
    }

    /// Coordinates in the orthonormal basis obtained by dividing each
    /// off-diagonal coordinate basis element by `sqrt(2)`.
    pub fn orthonormal_coordinates(&self) -> [f64; 27] {
        let mut coordinates = self.coordinates();
        for coordinate in &mut coordinates[3..] {
            *coordinate *= std::f64::consts::SQRT_2;
        }
        coordinates
    }

    pub fn from_orthonormal_coordinates(mut coordinates: [f64; 27]) -> Self {
        for coordinate in &mut coordinates[3..] {
            *coordinate /= std::f64::consts::SQRT_2;
        }
        Self::from_coordinates(coordinates)
    }

    /// Trace: Tr(X) = xi_1 + xi_2 + xi_3.
    pub fn trace(&self) -> f64 {
        self.diag[0] + self.diag[1] + self.diag[2]
    }

    /// Second symmetric function S_2(X).
    ///
    /// S_2(X) = xi_1*xi_2 + xi_2*xi_3 + xi_3*xi_1
    ///          - |x_1|^2 - |x_2|^2 - |x_3|^2
    pub fn s2(&self) -> f64 {
        let d = &self.diag;
        let cross_diag = d[0] * d[1] + d[1] * d[2] + d[2] * d[0];
        let norm_sq_sum =
            oct_norm_sq(&self.off[0]) + oct_norm_sq(&self.off[1]) + oct_norm_sq(&self.off[2]);
        cross_diag - norm_sq_sum
    }

    /// Determinant: det(X) (Freudenthal formula).
    ///
    /// det(X) = xi_1*xi_2*xi_3 + 2*Re((x_3 * x_1) * conj(x_2))
    ///          - xi_1*|x_1|^2 - xi_2*|x_2|^2 - xi_3*|x_3|^2
    ///
    /// Re((a*b)*c) = Re(a*(b*c)) in the octonions, so the bracketing is free; the order
    /// of the factors and the conjugate are fixed by the matrix layout.
    pub fn det(&self) -> f64 {
        let d = &self.diag;
        let triple_diag = d[0] * d[1] * d[2];

        let x3x1 = oct_multiply(&self.off[2], &self.off[0]);
        let re_triple = 2.0 * oct_multiply(&x3x1, &oct_conjugate(&self.off[1]))[0];

        let diag_norm_terms = d[0] * oct_norm_sq(&self.off[0])
            + d[1] * oct_norm_sq(&self.off[1])
            + d[2] * oct_norm_sq(&self.off[2]);

        triple_diag + re_triple - diag_norm_terms
    }

    /// Characteristic polynomial coefficients `[a, b, c]` where
    /// lambda^3 - a*lambda^2 + b*lambda - c = 0.
    pub fn characteristic_coefficients(&self) -> (f64, f64, f64) {
        (self.trace(), self.s2(), self.det())
    }

    /// T/3 and the trace-free part X - T/3.
    fn split_trace(&self) -> (f64, Self) {
        let mean = self.trace() / 3.0;
        let mut tracefree = self.clone();
        for entry in &mut tracefree.diag {
            *entry -= mean;
        }
        (mean, tracefree)
    }

    /// Eigenvalues from the trigonometric form of the cubic of the trace-free part.
    ///
    /// With X_0 = X - T/3, N = Tr(X_0^2)/2 and D = det(X_0), the eigenvalues are T/3 + t for
    /// the roots of
    ///   t^3 - N*t - D = 0.
    ///
    /// N and D come from the shifted diagonal, so a multiple of the identity loses no digits
    /// to the cancellation S - T^2/3. Hermitian elements have 27 D^2 <= 4 N^3, and the
    /// clamp removes the rounding excess at two equal eigenvalues.
    ///
    /// Returns three real eigenvalues (sorted ascending).
    pub fn eigenvalues(&self) -> [f64; 3] {
        let (mean, tracefree) = self.split_trace();
        let r = (tracefree.norm_sq() / 6.0).sqrt();
        let scale = 2.0 * r * r * r;
        if scale == 0.0 {
            return [mean; 3];
        }
        let theta = (tracefree.det() / scale).clamp(-1.0, 1.0).acos() / 3.0;
        let mut vals = [0.0, 2.0, 4.0]
            .map(|turn| mean + 2.0 * r * (theta + turn * std::f64::consts::FRAC_PI_3).cos());
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        vals
    }

    /// Eigenvalues via the x87 80-bit extended precision Cardano solver, applied to the
    /// trace-free part like `eigenvalues`.
    pub fn eigenvalues_x87(&self) -> [f64; 3] {
        let (mean, tracefree) = self.split_trace();
        let half_norm = tracefree.norm_sq() / 2.0;
        verified_core::x87_math::x87_cubic_roots(0.0, -half_norm, tracefree.det())
            .map(|root| mean + root)
    }

    /// Whether the element is a primitive idempotent (eigenvalues 0, 0, 1) within `tolerance`.
    ///
    /// Decided from T = 1, S = 0 and D = 0: a computed double eigenvalue carries an error near
    /// the square root of the rounding of D, so the eigenvalues decide it only to about 1e-8.
    pub fn is_primitive_idempotent(&self, tolerance: f64) -> bool {
        let (tr, s2, det) = self.characteristic_coefficients();
        (tr - 1.0).abs() <= tolerance && s2.abs() <= tolerance && det.abs() <= tolerance
    }

    /// Direct algebraic check for a primitive idempotent.
    ///
    /// This avoids depending on the eigenvalue solver when the geometry layer
    /// only needs the compact Albert -> OP^2 adapter contract.
    pub fn is_primitive_idempotent(&self, tol: f64) -> bool {
        if (self.trace() - 1.0).abs() > tol {
            return false;
        }

        let squared = self.jordan_product(self);
        let diag_residual: f64 = squared
            .diag
            .iter()
            .zip(self.diag.iter())
            .map(|(lhs, rhs)| (lhs - rhs).abs())
            .sum();
        let off_residual: f64 = squared
            .off
            .iter()
            .zip(self.off.iter())
            .map(|(lhs, rhs)| {
                lhs.iter()
                    .zip(rhs.iter())
                    .map(|(a, b)| (a - b).abs())
                    .sum::<f64>()
            })
            .sum();

        diag_residual + off_residual < tol
    }

    /// Compute delta^2 using x87 high precision.
    pub fn delta_squared_x87(&self) -> f64 {
        let eigs = self.eigenvalues_x87();
        let delta = (eigs[2] - eigs[0]) / 2.0;
        delta * delta
    }

    /// Compute delta^2 for the eigenvalue spectrum.
    ///
    /// If eigenvalues are (q-delta, q, q+delta), then:
    ///   q = middle eigenvalue
    ///   delta = (lambda_3 - lambda_1) / 2
    ///   delta^2 = ((lambda_3 - lambda_1) / 2)^2
    ///
    /// For the real algebra 3N/4 <= delta^2 <= N with N = Tr(X_0^2)/2; see the module text.
    pub fn delta_squared(&self) -> f64 {
        let eigs = self.eigenvalues();
        let delta = (eigs[2] - eigs[0]) / 2.0;
        delta * delta
    }

    /// Check if eigenvalues form an arithmetic progression (q-d, q, q+d).
    ///
    /// Returns (is_arithmetic, q, delta, residual).
    pub fn eigenvalue_arithmetic_check(&self) -> (bool, f64, f64, f64) {
        let eigs = self.eigenvalues();
        let q = eigs[1];
        let delta = (eigs[2] - eigs[0]) / 2.0;

        // Check: middle eigenvalue should be average of outer two
        let expected_middle = (eigs[0] + eigs[2]) / 2.0;
        let residual = (q - expected_middle).abs();

        (residual < 1e-10, q, delta, residual)
    }

    /// Jordan product: X . Y = (XY + YX) / 2.
    ///
    /// For 3x3 Hermitian octonion matrices, this is the standard
    /// symmetrized matrix product.
    pub fn jordan_product(&self, other: &AlbertElement) -> AlbertElement {
        // Compute XY and YX as 3x3 octonion matrices, then average.
        // Since both X and Y are Hermitian, X.Y is also Hermitian.
        //
        // For the diagonal entries:
        // (XY)_{ii} = sum_j X_{ij} * Y_{ji} = sum_j X_{ij} * conj(Y_{ij})
        //           = xi_i * yi_i + sum_{j != i} X_{ij} * conj(Y_{ij})
        //
        // This is complex. For now, compute via explicit matrix multiply.
        //
        // The full 3x3 multiplication is 27 octonion products.
        // We only need the Hermitian part (diagonal + upper triangle).

        let x = self;
        let y = other;

        // Build the full 3x3 matrix entries for X
        // X[i][j] is an octonion
        // X[0][0] = xi_1 * e_0, X[1][1] = xi_2 * e_0, X[2][2] = xi_3 * e_0
        // X[1][2] = x_1, X[0][2] = x_2, X[0][1] = x_3
        // X[2][1] = x_1*, X[2][0] = x_2*, X[1][0] = x_3*

        let x_mat = build_matrix(x);
        let y_mat = build_matrix(y);

        // XY[i][j] = sum_k X[i][k] * Y[k][j]
        let xy = mat_mul(&x_mat, &y_mat);
        let yx = mat_mul(&y_mat, &x_mat);

        // Average: (XY + YX) / 2
        let mut result = AlbertElement::zero();

        // Diagonal: real parts of (XY + YX)[i][i] / 2
        for i in 0..3 {
            result.diag[i] = (xy[i][i][0] + yx[i][i][0]) / 2.0;
        }

        // Off-diagonal: (XY + YX)[i][j] / 2 for i < j
        // off[0] = (1,2) entry, off[1] = (0,2) entry, off[2] = (0,1) entry
        let pairs = [(0, 1, 2), (0, 2, 1), (1, 2, 0)];
        for &(i, j, off_idx) in &pairs {
            for k in 0..8 {
                result.off[off_idx][k] = (xy[i][j][k] + yx[i][j][k]) / 2.0;
            }
        }

        result
    }

    /// Squared trace norm: coordinate squares weighted by the coordinate Gram matrix.
    pub fn norm_sq(&self) -> f64 {
        let d_sq: f64 = self.diag.iter().map(|x| x * x).sum();
        let o_sq: f64 = self.off.iter().map(oct_norm_sq).sum();
        d_sq + 2.0 * o_sq // factor 2 because each off-diagonal appears twice (conjugated)
    }
}

/// Build the full 3x3 octonion matrix from an AlbertElement.
fn build_matrix(x: &AlbertElement) -> [[[f64; 8]; 3]; 3] {
    let mut m = [[[0.0f64; 8]; 3]; 3];

    // Diagonal (real, stored as e_0 component)
    m[0][0][0] = x.diag[0];
    m[1][1][0] = x.diag[1];
    m[2][2][0] = x.diag[2];

    // Off-diagonal: off[0] = x_1 at (1,2), off[1] = x_2 at (0,2), off[2] = x_3 at (0,1)
    m[1][2] = x.off[0];
    m[0][2] = x.off[1];
    m[0][1] = x.off[2];

    // Conjugates for lower triangle
    m[2][1] = oct_conjugate(&x.off[0]);
    m[2][0] = oct_conjugate(&x.off[1]);
    m[1][0] = oct_conjugate(&x.off[2]);

    m
}

/// Multiply two 3x3 octonion matrices.
fn mat_mul(a: &[[[f64; 8]; 3]; 3], b: &[[[f64; 8]; 3]; 3]) -> [[[f64; 8]; 3]; 3] {
    let mut result = [[[0.0f64; 8]; 3]; 3];

    for i in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                let prod = oct_multiply(&a[i][k], &b[k][j]);
                for c in 0..8 {
                    result[i][j][c] += prod[c];
                }
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn albert_coordinate_gram_matches_jordan_trace_on_every_basis_pair() {
        let gram = AlbertElement::coordinate_gram_matrix();
        for (row, gram_row) in gram.iter().enumerate() {
            let mut left_coordinates = [0.0; 27];
            left_coordinates[row] = 1.0;
            let left = AlbertElement::from_coordinates(left_coordinates);
            assert_eq!(left.coordinates(), left_coordinates);
            for (column, expected) in gram_row.iter().enumerate() {
                let mut right_coordinates = [0.0; 27];
                right_coordinates[column] = 1.0;
                let right = AlbertElement::from_coordinates(right_coordinates);
                assert_eq!(left.jordan_product(&right).trace(), *expected);
                assert_eq!(left.trace_inner_product(&right), *expected);
            }
        }
    }

    #[test]
    fn albert_orthonormal_coordinates_preserve_trace_inner_product() {
        let coordinates = std::array::from_fn(|index| index as f64 / 7.0 - 2.0);
        let element = AlbertElement::from_coordinates(coordinates);
        let orthonormal = element.orthonormal_coordinates();
        let squared_norm: f64 = orthonormal.iter().map(|value| value * value).sum();
        assert!((squared_norm - element.norm_sq()).abs() < 1e-12);
        let reconstructed = AlbertElement::from_orthonormal_coordinates(orthonormal);
        for (actual, expected) in reconstructed.coordinates().iter().zip(coordinates) {
            assert!((actual - expected).abs() < 1e-12);
        }
    }

    #[test]
    fn test_albert_diagonal_trace() {
        let x = AlbertElement::diagonal(1.0, 2.0, 3.0);
        assert!((x.trace() - 6.0).abs() < 1e-12);
    }

    #[test]
    fn test_albert_diagonal_s2() {
        let x = AlbertElement::diagonal(1.0, 2.0, 3.0);
        // S_2 = 1*2 + 2*3 + 3*1 - 0 - 0 - 0 = 11
        assert!((x.s2() - 11.0).abs() < 1e-12);
    }

    #[test]
    fn test_albert_diagonal_det() {
        let x = AlbertElement::diagonal(1.0, 2.0, 3.0);
        // det = 1*2*3 + 0 - 0 = 6
        assert!((x.det() - 6.0).abs() < 1e-12);
    }

    #[test]
    fn test_albert_diagonal_eigenvalues() {
        let x = AlbertElement::diagonal(1.0, 2.0, 3.0);
        let eigs = x.eigenvalues();
        assert!((eigs[0] - 1.0).abs() < 1e-10);
        assert!((eigs[1] - 2.0).abs() < 1e-10);
        assert!((eigs[2] - 3.0).abs() < 1e-10);
    }

    #[test]
    fn test_albert_identity_eigenvalues() {
        let x = AlbertElement::diagonal(1.0, 1.0, 1.0);
        let eigs = x.eigenvalues();
        for &e in &eigs {
            assert!(
                (e - 1.0).abs() < 1e-10,
                "identity should have all eigenvalues = 1"
            );
        }
    }

    #[test]
    fn test_albert_jordan_product_diagonal() {
        // Jordan product of diagonal elements should give diagonal result
        let x = AlbertElement::diagonal(1.0, 2.0, 3.0);
        let y = AlbertElement::diagonal(4.0, 5.0, 6.0);

        let xy = x.jordan_product(&y);

        // For diagonal matrices: (XY + YX)/2 = XY (since they commute)
        // XY diagonal = (1*4, 2*5, 3*6) = (4, 10, 18)
        assert!((xy.diag[0] - 4.0).abs() < 1e-10);
        assert!((xy.diag[1] - 10.0).abs() < 1e-10);
        assert!((xy.diag[2] - 18.0).abs() < 1e-10);
    }

    #[test]
    fn test_albert_jordan_product_commutative() {
        // Jordan product must be commutative: X.Y = Y.X
        let mut x = AlbertElement::diagonal(1.0, 2.0, 3.0);
        x.off[0][0] = 0.5; // x_1 real part
        x.off[1][1] = 0.3; // x_2 e_1 component

        let mut y = AlbertElement::diagonal(4.0, 5.0, 6.0);
        y.off[2][2] = 0.7; // x_3 e_2 component

        let xy = x.jordan_product(&y);
        let yx = y.jordan_product(&x);

        // Check commutativity
        for i in 0..3 {
            assert!(
                (xy.diag[i] - yx.diag[i]).abs() < 1e-10,
                "Jordan product must be commutative: diag[{}] = {} vs {}",
                i,
                xy.diag[i],
                yx.diag[i]
            );
        }
        for i in 0..3 {
            for j in 0..8 {
                assert!(
                    (xy.off[i][j] - yx.off[i][j]).abs() < 1e-10,
                    "Jordan product must be commutative: off[{}][{}]",
                    i,
                    j
                );
            }
        }
    }

    #[test]
    fn test_singh_delta_squared_diagonal() {
        // For a diagonal element with arithmetic eigenvalues (1, 2, 3):
        // delta = 1, delta^2 = 1
        let x = AlbertElement::diagonal(1.0, 2.0, 3.0);
        let d2 = x.delta_squared();
        assert!(
            (d2 - 1.0).abs() < 1e-10,
            "diagonal (1,2,3): delta^2 should be 1, got {}",
            d2
        );
    }

    #[test]
    fn test_singh_delta_squared_tracefree() {
        // Unit entries and the diagonal (a, -a/2, -a/2) give N = 3 + 3a^2/4, so every
        // element of this survey has delta^2 >= 9/4, far above 3/8. The mean and the least
        // value depend on the determinant.
        let mut spreads = Vec::new();
        for a in [1.0, 0.5, 0.3] {
            let n = 3.0 + 0.75 * a * a;
            for oct_idx in 1..=7 {
                let mut z = AlbertElement::zero();
                z.diag = [a, -a / 2.0, -a / 2.0];
                z.off[0][oct_idx] = 1.0;
                z.off[1][(oct_idx + 1) % 7 + 1] = 1.0;
                z.off[2][(oct_idx + 2) % 7 + 1] = 1.0;
                let spread = z.delta_squared();
                assert!((spread - z.delta_squared_x87()).abs() < 1e-12);
                assert!(
                    spread >= 0.75 * n - 1e-12 && spread <= n + 1e-12,
                    "a = {a}, unit {oct_idx}: delta^2 = {spread} outside [{}, {n}]",
                    0.75 * n
                );
                spreads.push(spread);
            }
        }
        let mean = spreads.iter().sum::<f64>() / spreads.len() as f64;
        let min = spreads.iter().copied().fold(f64::INFINITY, f64::min);
        let max = spreads.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        for (value, expected) in [(mean, 3.2792), (min, 2.5256), (max, 3.7467)] {
            assert!(
                (value - expected).abs() < 5e-5,
                "{value} against {expected}"
            );
        }
    }

    #[test]
    fn primitive_idempotents_are_recognized() {
        // v v* for v = (c1, -c2 e_a, c3) of unit length; its entries lie in one complex line.
        for a in 1..=7 {
            for k in 1..=9 {
                let (t, u) = (0.17 * k as f64, 0.11 * (k + a) as f64);
                let (c1, c2, c3) = (t.cos(), t.sin() * u.cos(), t.sin() * u.sin());
                let mut x = AlbertElement::zero();
                x.diag = [c1 * c1, c2 * c2, c3 * c3];
                x.off[0][a] = -c2 * c3;
                x.off[1][0] = c1 * c3;
                x.off[2][a] = c1 * c2;
                let square = x.jordan_product(&x);
                for (left, right) in square.diag.iter().zip(&x.diag) {
                    assert!((left - right).abs() < 1e-15);
                }
                assert!(x.is_primitive_idempotent(1e-15));
                x.diag[0] += 1e-9;
                assert!(!x.is_primitive_idempotent(1e-15));
            }
        }
        assert!(!AlbertElement::identity().is_primitive_idempotent(1e-15));
        assert!(!AlbertElement::zero().is_primitive_idempotent(1e-15));
    }

    #[test]
    fn small_spread_survives_a_large_trace() {
        let x = AlbertElement::diagonal(1e8, 1e8 + 1.0, 1e8 - 1.0);
        for eigenvalues in [x.eigenvalues(), x.eigenvalues_x87()] {
            for (value, expected) in eigenvalues.into_iter().zip([1e8 - 1.0, 1e8, 1e8 + 1.0]) {
                assert!(
                    (value - expected).abs() < 1e-7,
                    "{value} against {expected}"
                );
            }
        }
    }

    #[test]
    fn eigenvalues_of_a_multiple_of_the_identity_are_equal() {
        for value in [0.0, 1.0, 2.2, 2.8, -1.0 / 3.0, 1e8] {
            let x = AlbertElement::diagonal(value, value, value);
            for eigenvalue in x.eigenvalues().into_iter().chain(x.eigenvalues_x87()) {
                assert!(
                    (eigenvalue - value).abs() <= 1e-15 * value.abs(),
                    "{eigenvalue} against {value}"
                );
            }
        }
    }

    #[test]
    fn test_albert_eigenvalue_arithmetic_progression() {
        // For any Hermitian matrix, eigenvalues should form arithmetic
        // progression for rank-1 projectors minus a scaled identity.
        let x = AlbertElement::diagonal(1.0, 2.0, 3.0);
        let (is_arith, q, delta, residual) = x.eigenvalue_arithmetic_check();
        assert!(
            is_arith,
            "diagonal (1,2,3) should be arithmetic: q={}, delta={}, residual={}",
            q, delta, residual
        );
        assert!((q - 2.0).abs() < 1e-10, "middle eigenvalue should be 2");
        assert!((delta - 1.0).abs() < 1e-10, "delta should be 1");
    }

    #[test]
    fn test_albert_characteristic_polynomial() {
        // Verify characteristic polynomial coefficients
        let x = AlbertElement::diagonal(1.0, 2.0, 3.0);
        let (tr, s2, det) = x.characteristic_coefficients();

        assert!((tr - 6.0).abs() < 1e-12, "Tr should be 6");
        assert!((s2 - 11.0).abs() < 1e-12, "S2 should be 11");
        assert!((det - 6.0).abs() < 1e-12, "det should be 6");

        // Verify eigenvalues satisfy the polynomial
        let eigs = x.eigenvalues();
        for &lambda in &eigs {
            let val = lambda * lambda * lambda - tr * lambda * lambda + s2 * lambda - det;
            assert!(
                val.abs() < 1e-8,
                "eigenvalue {} should satisfy characteristic eq, residual = {}",
                lambda,
                val
            );
        }
    }
}
