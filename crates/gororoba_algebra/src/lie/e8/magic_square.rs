//! Freudenthal-Tits magic square.
//!
//! A 4x4 matrix indexed by pairs of normed division algebras `(R, C, H, O)`
//! whose entries are semisimple Lie algebras:
//!
//! ```text
//!         R      C      H      O
//!    R    A1     A2     C3     F4
//!    C    A2   A2xA2    A5     E6
//!    H    C3     A5     D6     E7
//!    O    F4     E6     E7     E8
//! ```
//!
//! Tits uses derivations of A and the Hermitian Jordan algebra J3(B),
//! together with the tensor product of their traceless subspaces.
//!
//! - **Symmetric**: `L(A, B) = L(B, A)`.
//! - **Octonionic row** produces every exceptional Lie algebra except `G_2`.
//! - **Diagonal**: self-tensorings `R x R, C x C, H x H, O x O` give
//!   `A_1, A_2 x A_2, D_6, E_8`.
//!
//! # Literature
//! - Freudenthal (1964), *Lie groups in the foundations of geometry*.
//! - Tits (1966), *Algebres alternatives, algebres de Jordan et algebres de
//!   Lie exceptionnelles*.
//! - Barton & Sudbery (2003), *Magic squares and matrix models of Lie algebras*.

use std::collections::HashSet;

// ============================================================================
// Division algebras
// ============================================================================

/// The four normed division algebras over `R`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DivisionAlgebra {
    /// Real numbers, `dim = 1`.
    R,
    /// Complex numbers, `dim = 2`.
    C,
    /// Quaternions, `dim = 4`.
    H,
    /// Octonions, `dim = 8`.
    O,
}

impl DivisionAlgebra {
    /// Dimension of the division algebra.
    pub fn dim(&self) -> usize {
        match self {
            Self::R => 1,
            Self::C => 2,
            Self::H => 4,
            Self::O => 8,
        }
    }

    /// All four division algebras in canonical order.
    pub fn all() -> [Self; 4] {
        [Self::R, Self::C, Self::H, Self::O]
    }
}

// ============================================================================
// Magic square Lie algebras
// ============================================================================

/// Semisimple Lie algebras that appear in the Freudenthal-Tits magic square.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MagicSquareLieAlgebra {
    /// Type A1, with complex algebra sl(2,C) and compact form so(3).
    A1,
    /// `A_2 = sl(3)`, rank 2, dim 8.
    A2,
    /// `A_2 x A_2 = sl(3) x sl(3)`, rank 4, dim 16.
    A2xA2,
    /// `A_5 = sl(6)`, rank 5, dim 35.
    A5,
    /// `C_3 = sp(6)`, rank 3, dim 21.
    C3,
    /// `D_6 = so(12)`, rank 6, dim 66.
    D6,
    /// `F_4`, rank 4, dim 52.
    F4,
    /// `E_6`, rank 6, dim 78.
    E6,
    /// `E_7`, rank 7, dim 133.
    E7,
    /// `E_8`, rank 8, dim 248 (largest exceptional simple Lie algebra).
    E8,
}

impl MagicSquareLieAlgebra {
    /// Dimension of the Lie algebra.
    pub fn dim(&self) -> usize {
        match self {
            Self::A1 => 3,
            Self::A2 => 8,
            Self::A2xA2 => 16,
            Self::A5 => 35,
            Self::C3 => 21,
            Self::D6 => 66,
            Self::F4 => 52,
            Self::E6 => 78,
            Self::E7 => 133,
            Self::E8 => 248,
        }
    }

    /// Rank (dimension of a Cartan subalgebra).
    pub fn rank(&self) -> usize {
        match self {
            Self::A1 => 1,
            Self::A2 => 2,
            Self::A2xA2 => 4,
            Self::A5 => 5,
            Self::C3 => 3,
            Self::D6 => 6,
            Self::F4 => 4,
            Self::E6 => 6,
            Self::E7 => 7,
            Self::E8 => 8,
        }
    }

    /// Total root count (positive + negative).
    pub fn root_count(&self) -> usize {
        match self {
            Self::A1 => 2,
            Self::A2 => 6,
            Self::A2xA2 => 12,
            Self::A5 => 30,
            Self::C3 => 18,
            Self::D6 => 60,
            Self::F4 => 48,
            Self::E6 => 72,
            Self::E7 => 126,
            Self::E8 => 240,
        }
    }

    /// True for `F_4, E_6, E_7, E_8` (the four exceptional algebras in the square).
    pub fn is_exceptional(&self) -> bool {
        matches!(self, Self::F4 | Self::E6 | Self::E7 | Self::E8)
    }
}

// ============================================================================
// The square itself
// ============================================================================

/// The Freudenthal-Tits magic square.
#[derive(Debug, Clone)]
pub struct FreudenthalTitsMagicSquare {
    square: [[MagicSquareLieAlgebra; 4]; 4],
}

impl FreudenthalTitsMagicSquare {
    /// Construct the square with all 16 entries populated.
    pub fn new() -> Self {
        use MagicSquareLieAlgebra::*;
        let square = [
            [A1, A2, C3, F4],
            [A2, A2xA2, A5, E6],
            [C3, A5, D6, E7],
            [F4, E6, E7, E8],
        ];
        Self { square }
    }

    /// Look up `L(a, b)`.
    pub fn get(&self, a: DivisionAlgebra, b: DivisionAlgebra) -> MagicSquareLieAlgebra {
        let i = Self::div_alg_index(a);
        let j = Self::div_alg_index(b);
        self.square[i][j]
    }

    fn div_alg_index(d: DivisionAlgebra) -> usize {
        match d {
            DivisionAlgebra::R => 0,
            DivisionAlgebra::C => 1,
            DivisionAlgebra::H => 2,
            DivisionAlgebra::O => 3,
        }
    }

    /// Verify symmetry: `L(a, b) = L(b, a)`.
    pub fn verify_symmetry(&self) -> bool {
        for i in 0..4 {
            for j in 0..4 {
                if self.square[i][j] != self.square[j][i] {
                    return false;
                }
            }
        }
        true
    }

    /// All distinct exceptional Lie algebras appearing in the square.
    pub fn exceptional_algebras(&self) -> Vec<MagicSquareLieAlgebra> {
        let mut result = Vec::new();
        for row in &self.square {
            for &alg in row {
                if alg.is_exceptional() && !result.contains(&alg) {
                    result.push(alg);
                }
            }
        }
        result
    }

    /// Diagonal entries `(R x R, C x C, H x H, O x O) = (A_1, A_2 x A_2, D_6, E_8)`.
    pub fn diagonal(&self) -> [MagicSquareLieAlgebra; 4] {
        [
            self.square[0][0],
            self.square[1][1],
            self.square[2][2],
            self.square[3][3],
        ]
    }

    /// Sum of dimensions of all *distinct* algebras in the square.
    pub fn total_dimension(&self) -> usize {
        let mut seen = HashSet::new();
        let mut total = 0;
        for row in &self.square {
            for &alg in row {
                if seen.insert(alg) {
                    total += alg.dim();
                }
            }
        }
        total
    }

    /// Dimension of the three summands in the Tits construction.
    pub fn dimension_formula(a: DivisionAlgebra, b: DivisionAlgebra) -> usize {
        tits_dimension(a, b)
    }
}

/// Dimension of the Hermitian Jordan algebra J3(A) for composition algebra A.
///
/// J3(A) = 3x3 Hermitian matrices over A.
/// dim = 3 (diagonal reals) + 3 * dim(A) (off-diagonal elements).
pub fn jordan_h3_dim(a: DivisionAlgebra) -> usize {
    3 + 3 * a.dim()
}

/// Dimension of Der(J3(B)), the derivation algebra of the Hermitian Jordan algebra.
///
/// The compact algebras so(3), su(3), sp(3), and f4 have dimensions 3, 8, 21, and 52.
pub fn jordan_h3_derivation_dim(b: DivisionAlgebra) -> usize {
    match b {
        DivisionAlgebra::R => 3,  // so(3) = A1
        DivisionAlgebra::C => 8,  // su(3) = A2
        DivisionAlgebra::H => 21, // sp(3) = C3
        DivisionAlgebra::O => 52, // F4
    }
}

/// Tits dimension formula for the Freudenthal-Tits magic square.
///
/// L(A,B) = Der(J3(B)) + Im(A) tensor J3(B)_0 + Der(A)
///
/// dim L(A,B) = dim Der(J3(B)) + (dim(A)-1)(dim(J3(B))-1) + dim Der(A)
pub fn tits_dimension(a: DivisionAlgebra, b: DivisionAlgebra) -> usize {
    let der_a = derivation_algebra_dim(a);
    let der_j3b = jordan_h3_derivation_dim(b);
    let traceless_a = a.dim() - 1; // Im(A)
    let traceless_j3b = jordan_h3_dim(b) - 1; // J3(B)_0

    der_j3b + traceless_a * traceless_j3b + der_a
}

/// Dimension of Der(A) for a composition algebra A.
///
/// - Der(R) = 0: a derivation kills 1, hence every real multiple of it.
/// - Der(C) = 0: differentiating i^2 = -1 gives 2i D(i) = 0, so D(i) = 0.
/// - Der(H) = so(3), dimension 3: the inner derivations of the quaternions.
/// - Der(O) = g2, dimension 14; `construction::exceptional_bridge` computes this basis.
pub fn derivation_algebra_dim(a: DivisionAlgebra) -> usize {
    match a {
        DivisionAlgebra::R => 0,
        DivisionAlgebra::C => 0,
        DivisionAlgebra::H => 3,
        DivisionAlgebra::O => 14,
    }
}

impl Default for FreudenthalTitsMagicSquare {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience: lookup a single entry without binding the square.
pub fn magic_square_entry(a: DivisionAlgebra, b: DivisionAlgebra) -> MagicSquareLieAlgebra {
    FreudenthalTitsMagicSquare::new().get(a, b)
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use DivisionAlgebra::*;
    use MagicSquareLieAlgebra::*;

    #[test]
    fn square_is_symmetric() {
        assert!(FreudenthalTitsMagicSquare::new().verify_symmetry());
    }

    #[test]
    fn corners_match_textbook() {
        let ms = FreudenthalTitsMagicSquare::new();
        assert_eq!(ms.get(R, R), A1);
        assert_eq!(ms.get(R, O), F4);
        assert_eq!(ms.get(O, R), F4);
        assert_eq!(ms.get(O, O), E8);
    }

    #[test]
    fn diagonal_is_self_tensoring_chain() {
        let diag = FreudenthalTitsMagicSquare::new().diagonal();
        assert_eq!(diag, [A1, A2xA2, D6, E8]);
    }

    #[test]
    fn exactly_four_exceptional_entries() {
        let exceptional = FreudenthalTitsMagicSquare::new().exceptional_algebras();
        assert_eq!(exceptional.len(), 4);
        assert!(exceptional.contains(&F4));
        assert!(exceptional.contains(&E6));
        assert!(exceptional.contains(&E7));
        assert!(exceptional.contains(&E8));
    }

    #[test]
    fn octonion_row_yields_f4_e6_e7_e8() {
        let ms = FreudenthalTitsMagicSquare::new();
        assert_eq!(ms.get(O, R), F4);
        assert_eq!(ms.get(O, C), E6);
        assert_eq!(ms.get(O, H), E7);
        assert_eq!(ms.get(O, O), E8);
    }

    #[test]
    fn key_dimensions_match_classical_values() {
        assert_eq!(A1.dim(), 3);
        assert_eq!(A2.dim(), 8);
        assert_eq!(F4.dim(), 52);
        assert_eq!(E6.dim(), 78);
        assert_eq!(E7.dim(), 133);
        assert_eq!(E8.dim(), 248);
    }

    #[test]
    fn root_counts_match_classical_values() {
        assert_eq!(F4.root_count(), 48);
        assert_eq!(E6.root_count(), 72);
        assert_eq!(E7.root_count(), 126);
        assert_eq!(E8.root_count(), 240);
    }

    #[test]
    fn dimension_formula_matches_every_classified_entry() {
        let square = FreudenthalTitsMagicSquare::new();
        for a in DivisionAlgebra::all() {
            for b in DivisionAlgebra::all() {
                assert_eq!(
                    FreudenthalTitsMagicSquare::dimension_formula(a, b),
                    square.get(a, b).dim(),
                    "{a:?} x {b:?}"
                );
            }
        }
    }

    #[test]
    fn division_algebra_dimension_product_is_sixty_four() {
        let product: usize = DivisionAlgebra::all().iter().map(|d| d.dim()).product();
        assert_eq!(product, 64);
    }
}
