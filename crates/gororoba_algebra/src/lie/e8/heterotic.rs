//! Heterotic-string facade for the two anomaly-free 10D gauge choices.
//!
//! The two rank-16 even unimodular gauge lattices give E8 x E8 and
//! Spin(32)/Z2. Each gauge algebra has dimension 496. Green-Schwarz
//! cancellation also uses trace identities in the anomaly polynomial.
//!
//! The standard embedding uses the SU(3) holonomy in one E8 factor.
//! Its centralizer has Lie algebra e6.
//!
//! # Reference
//! - Green, Schwarz, Witten, *Superstring Theory* vol. 2 (1987), Ch. 6.
//! - Polchinski, *String Theory* vol. 2 (1998), Ch. 11.

use super::magic_square::DivisionAlgebra;

// ============================================================================
// Types
// ============================================================================

/// One of the two anomaly-free heterotic gauge groups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeteroticGaugeGroup {
    /// `E_8 x E_8` (heterotic-E8 string).
    E8xE8,
    /// `Spin(32)/Z_2` (heterotic-O / `SO(32)` string).
    SO32,
}

impl HeteroticGaugeGroup {
    /// Group dimension (must be 496 for anomaly cancellation).
    pub fn dim(&self) -> usize {
        match self {
            Self::E8xE8 => 248 + 248,
            Self::SO32 => 32 * 31 / 2,
        }
    }
}

/// Canonical breaking pattern from `E_8` to standard-model precursors.
#[derive(Debug, Clone)]
pub struct E8SymmetryBreaking {
    /// Parent group label.
    pub parent_group: &'static str,
    /// Direct subgroups produced by the breaking.
    pub subgroups: Vec<&'static str>,
}

impl E8SymmetryBreaking {
    /// The subgroup chain `SU(3) x E_6` of `E_8` in the standard embedding: the `SU(3)`
    /// factor carries the holonomy embedding and `E_6` is its centralizer. The result
    /// holds labels only; the root-level split lives in `lie::e6::root_system`.
    pub fn standard_model_embedding() -> Self {
        Self {
            parent_group: "E8",
            subgroups: vec!["SU(3)", "E6"],
        }
    }

    /// Exceptional isometry group of the real projective plane over the given algebra.
    /// The octonionic plane is the compact symmetric space F4 / Spin(9).
    pub fn division_algebra_isometry(algebra: DivisionAlgebra) -> Option<&'static str> {
        match algebra {
            DivisionAlgebra::O => Some("F4"),
            _ => None,
        }
    }
}

// ============================================================================
// Operations
// ============================================================================

/// Check the dimension condition in the Green-Schwarz anomaly polynomial: `dim(G) == 496`.
pub fn verify_anomaly_cancellation(group: HeteroticGaugeGroup) -> bool {
    group.dim() == 496
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_gauge_groups_have_dim_496() {
        assert_eq!(HeteroticGaugeGroup::E8xE8.dim(), 496);
        assert_eq!(HeteroticGaugeGroup::SO32.dim(), 496);
    }

    #[test]
    fn anomaly_cancellation_holds_for_both_groups() {
        assert!(verify_anomaly_cancellation(HeteroticGaugeGroup::E8xE8));
        assert!(verify_anomaly_cancellation(HeteroticGaugeGroup::SO32));
    }

    #[test]
    fn standard_model_embedding_uses_su3_e6_chain() {
        let e = E8SymmetryBreaking::standard_model_embedding();
        assert_eq!(e.parent_group, "E8");
        assert!(e.subgroups.contains(&"SU(3)"));
        assert!(e.subgroups.contains(&"E6"));
    }

    #[test]
    fn only_octonions_yield_an_exceptional_isometry() {
        assert_eq!(
            E8SymmetryBreaking::division_algebra_isometry(DivisionAlgebra::O),
            Some("F4")
        );
        assert_eq!(
            E8SymmetryBreaking::division_algebra_isometry(DivisionAlgebra::H),
            None
        );
        assert_eq!(
            E8SymmetryBreaking::division_algebra_isometry(DivisionAlgebra::C),
            None
        );
        assert_eq!(
            E8SymmetryBreaking::division_algebra_isometry(DivisionAlgebra::R),
            None
        );
    }
}
