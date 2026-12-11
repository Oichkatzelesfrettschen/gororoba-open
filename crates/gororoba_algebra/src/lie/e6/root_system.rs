//! `E_6` root system: 72 roots in 8D Euclidean space.
//!
//! Construction: the rank-6 sub-root-system of `E_8` orthogonal to the two
//! E8 simple roots `alpha_0 = e_0 - e_1` and `alpha_1 = e_1 - e_2`.
//! A coordinate permutation places the E8 subdiagram on nodes 2 through 7
//! in their orthogonal complement. The E6 branch has one-based label 3.
//!
//! Counts (filtered from the 240 E8 roots by the two orthogonality conditions):
//! - 40 roots of E8 type 1 with positions in `{3, 4, 5, 6, 7}` (untouched by
//!   the constraint, so all `(±e_i ± e_j, 0_3)` permutations are kept).
//! - 32 roots of E8 type 2 with `c_0 = c_1 = c_2` and adjusted parity.
//! - Total: 72.

use crate::lie::e8::root_system::{E8Root, generate_e8_roots};

/// Generate all 72 E6 roots as a filtered subset of the E8 roots.
///
/// An E8 root is in E6 iff its inner product with both
/// `alpha_0 = e_0 - e_1` and `alpha_1 = e_1 - e_2` vanishes, i.e.
/// `c_0 = c_1` and `c_1 = c_2`.
pub fn generate_e6_roots() -> Vec<E8Root> {
    let roots: Vec<E8Root> = generate_e8_roots()
        .into_iter()
        .filter(|r| {
            (r.coords[0] - r.coords[1]).abs() < 1e-12 && (r.coords[1] - r.coords[2]).abs() < 1e-12
        })
        .collect();
    assert_eq!(roots.len(), 72, "E6 must have exactly 72 roots");
    roots
}

/// Place the six-node E8 subdiagram in the subspace x0 = x1 = x2.
/// The coordinates are those of `crate::e8_basis`; a weight written in another
/// ambient frame pairs differently with these roots.
/// Cycling ambient axes 2 through 7 moves its five integer-root axes to 3 through 7.
pub fn e6_simple_roots() -> [E8Root; 6] {
    std::array::from_fn(|i| {
        let mut coords = crate::e8_basis::SIMPLE_ROOTS[i + 2];
        coords[2..].rotate_right(1);
        E8Root::new(coords)
    })
}

/// E6 Cartan matrix derived from the simple roots.
///
/// Branch at `beta_3` (degree 3, connects to `beta_2, beta_4, beta_5`).
/// Dynkin: `beta_1 - beta_2 - beta_3 - beta_4` with `beta_3 - beta_5 - beta_6`.
pub fn e6_cartan_matrix() -> [[i32; 6]; 6] {
    [
        [2, -1, 0, 0, 0, 0],
        [-1, 2, -1, 0, 0, 0],
        [0, -1, 2, -1, -1, 0], // branch (degree 3)
        [0, 0, -1, 2, 0, 0],
        [0, 0, -1, 0, 2, -1],
        [0, 0, 0, 0, -1, 2],
    ]
}

/// Order of the Weyl group `|W(E_6)| = 51840 = 2^7 * 3^4 * 5`.
pub fn e6_weyl_group_order() -> u64 {
    51_840
}

/// Number of positive roots: 36 (= 72 / 2).
pub fn e6_positive_root_count() -> usize {
    36
}

/// Dimension of `E_6` as a Lie algebra: `rank + #roots = 6 + 72 = 78`.
pub fn e6_dim() -> usize {
    78
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e6_has_72_roots() {
        assert_eq!(generate_e6_roots().len(), 72);
    }

    #[test]
    fn every_e6_root_lives_in_e6_subspace() {
        for r in generate_e6_roots() {
            assert!((r.coords[0] - r.coords[1]).abs() < 1e-12);
            assert!((r.coords[1] - r.coords[2]).abs() < 1e-12);
        }
    }

    #[test]
    fn every_e6_root_has_norm_squared_two() {
        for r in generate_e6_roots() {
            assert!(r.is_valid_root());
        }
    }

    #[test]
    fn simple_reflections_generate_exactly_the_enumerated_subsystem() {
        use crate::lie::e8::root_system::weyl_reflect;

        let roots = generate_e6_roots();
        let simple = e6_simple_roots();
        let mut orbit = simple.to_vec();
        let mut index = 0;
        while index < orbit.len() {
            assert!(roots.contains(&orbit[index]));
            for alpha in &simple {
                let image = weyl_reflect(&orbit[index], alpha).expect("E6 roots belong to E8");
                if !orbit.contains(&image) {
                    orbit.push(image);
                }
            }
            index += 1;
        }
        assert_eq!(orbit.len(), roots.len());
    }

    /// Cartan matrix derives from the simple roots.
    #[test]
    fn cartan_matrix_derives_from_simple_roots() {
        let simple = e6_simple_roots();
        let cartan = e6_cartan_matrix();
        for (i, alpha_i) in simple.iter().enumerate() {
            let dot_ii = alpha_i.inner_product(alpha_i);
            for (j, alpha_j) in simple.iter().enumerate() {
                let dot_ij = alpha_i.inner_product(alpha_j);
                let derived = (2.0 * dot_ij / dot_ii).round() as i32;
                assert_eq!(derived, cartan[i][j], "E6 Cartan mismatch at ({i},{j})",);
            }
        }
    }

    /// The A2 Dynkin labels (x0 - x1, x1 - x2) split the 240 E8 roots into the 72 E6
    /// roots, the six A2 roots and six fibers of 27 over the weights of 3 and its dual.
    #[test]
    fn e8_roots_branch_over_e6_and_a2() {
        use std::collections::HashMap;

        use crate::lie::e8::root_system::generate_e8_roots;

        let mut fibers: HashMap<(i32, i32), usize> = HashMap::new();
        for r in generate_e8_roots() {
            let label = (
                (r.coords[0] - r.coords[1]).round() as i32,
                (r.coords[1] - r.coords[2]).round() as i32,
            );
            *fibers.entry(label).or_default() += 1;
        }
        assert_eq!(fibers.get(&(0, 0)), Some(&72));
        for root in [(2, -1), (-1, 2), (1, 1), (-2, 1), (1, -2), (-1, -1)] {
            assert_eq!(fibers.get(&root), Some(&1), "A2 root {root:?}");
        }
        for weight in [(1, 0), (-1, 1), (0, -1), (-1, 0), (1, -1), (0, 1)] {
            assert_eq!(fibers.get(&weight), Some(&27), "weight {weight:?}");
        }
        assert_eq!(fibers.len(), 13);
    }

    #[test]
    fn weyl_group_order_factorizes() {
        let n = e6_weyl_group_order();
        assert_eq!(n, 51_840);
        assert_eq!(n, 2u64.pow(7) * 3u64.pow(4) * 5);
    }

    #[test]
    fn algebra_dimension_is_78() {
        assert_eq!(e6_dim(), 78);
    }

    #[test]
    fn positive_root_count_is_half_of_total() {
        assert_eq!(e6_positive_root_count(), 36);
        assert_eq!(generate_e6_roots().len() / 2, e6_positive_root_count());
    }

    /// Every E6 root is also an E8 root (E6 is a sub-root-system).
    #[test]
    fn e6_is_subset_of_e8() {
        let e8 = generate_e8_roots();
        let e8_set: std::collections::HashSet<_> = e8
            .iter()
            .map(|r| {
                r.coords
                    .iter()
                    .map(|x| (x * 2.0).round() as i32)
                    .collect::<Vec<_>>()
            })
            .collect();
        for r in generate_e6_roots() {
            let key: Vec<i32> = r.coords.iter().map(|x| (x * 2.0).round() as i32).collect();
            assert!(
                e8_set.contains(&key),
                "E6 root {:?} not found in E8 root set",
                r.coords
            );
        }
    }
}
