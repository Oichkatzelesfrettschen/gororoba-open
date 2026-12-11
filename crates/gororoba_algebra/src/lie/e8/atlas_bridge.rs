//! Cross-validation against the external `atlas-embeddings` crate.
//!
//! The Atlas of Resonance Classes is a 96-vertex graph (UOR Foundation, 2024)
//! that embeds canonically into the 240-root E8 system. The external
//! `atlas-embeddings` crate provides a verified embedding using exact
//! `HalfInteger` arithmetic; this module compares it against our `f64`
//! implementation in [`super::root_system`].
//!
//! # What we cross-check
//! - Root counts (240 = 240).
//! - Distinct doubled coordinate vectors and all unordered pairwise inner products.
//! - Cartan entries under a simultaneous permutation of rows and columns.
//! - Atlas vertex and sign-class counts (96 vertices, 48 sign classes).
//!
//! The Cartan comparison reads the table `CartanMatrix::e8()` publishes; the
//! simple-root vectors of `atlas_embeddings::e8` stay outside it, so a
//! simple-root correspondence needs its own check.
//!
//! # Reference
//! UOR Foundation (2024). *Atlas of Resonance Classes.*
//! DOI: 10.5281/zenodo.17289540.

use std::collections::HashSet;

use atlas_embeddings::{atlas::Atlas, e8::E8RootSystem};

use super::root_system::{E8Root, e8_cartan_matrix, generate_e8_roots};

// ============================================================================
// Cross-validation result types
// ============================================================================

/// Side-by-side comparison of our E8 vs `atlas-embeddings`.
#[derive(Debug, Clone)]
pub struct AtlasE8CrossValidation {
    /// Roots in our implementation.
    pub our_root_count: usize,
    /// Roots in `atlas_embeddings::e8::E8RootSystem`.
    pub atlas_root_count: usize,
    /// Whether root counts agree.
    pub counts_match: bool,
    /// Number of roots with verified atlas correspondence.
    pub matching_roots: usize,
    /// Whether every unordered inner-product multiplicity agrees.
    pub inner_products_match: bool,
    /// Atlas vertex count (expected: 96).
    pub atlas_vertices: usize,
    /// Atlas sign classes (expected: 48 = 96 / 2).
    pub atlas_sign_classes: usize,
}

/// Provenance of the certified Atlas-E8 embedding.
#[derive(Debug, Clone)]
pub struct AtlasEmbeddingInfo {
    /// Atlas vertex count (expected: 96).
    pub atlas_vertex_count: usize,
    /// Atlas edge count.
    pub atlas_edge_count: usize,
    /// Whether the embedding's verification predicate passed.
    pub embedding_verified: bool,
}

/// Root counts of the five exceptional Lie groups, derived from the Atlas.
#[derive(Debug, Clone)]
pub struct ExceptionalGroupsFromAtlas {
    /// `G_2` root count: 12.
    pub g2_roots: usize,
    /// `F_4` root count: 48.
    pub f4_roots: usize,
    /// `E_6` root count: 72.
    pub e6_roots: usize,
    /// `E_7` root count: 126.
    pub e7_roots: usize,
    /// `E_8` root count: 240.
    pub e8_roots: usize,
}

// ============================================================================
// Operations
// ============================================================================

/// Cross-validate our E8 against `atlas-embeddings`.
///
/// Both libraries use the standard Euclidean frame and even spinor parity.
/// Enumeration order varies. Doubling each coordinate gives an integer key.
pub fn cross_validate_with_atlas() -> AtlasE8CrossValidation {
    compare_roots(&generate_e8_roots(), &E8RootSystem::new())
}

fn compare_roots(ours: &[E8Root], atlas_e8: &E8RootSystem) -> AtlasE8CrossValidation {
    let atlas = Atlas::new();
    let atlas_keys: HashSet<_> = atlas_e8
        .roots()
        .iter()
        .map(|r| r.coords().map(|x| x.numerator()))
        .collect();
    let our_keys: HashSet<_> = ours
        .iter()
        .filter(|r| r.is_valid_root())
        .map(|r| r.coords.map(|x| (2.0 * x) as i64))
        .collect();

    // The sorted samples represent every histogram multiplicity, including duplicate roots.
    let mut local_products = Vec::new();
    for (i, a) in ours.iter().enumerate() {
        for b in &ours[..i] {
            local_products.push(a.inner_product(b));
        }
    }
    let mut atlas_products = Vec::new();
    for i in 0..atlas_e8.num_roots() {
        for j in 0..i {
            let value = atlas_e8.inner_product(i, j);
            atlas_products.push(*value.numer() as f64 / *value.denom() as f64);
        }
    }
    local_products.sort_unstable_by(f64::total_cmp);
    atlas_products.sort_unstable_by(f64::total_cmp);
    AtlasE8CrossValidation {
        our_root_count: ours.len(),
        atlas_root_count: atlas_e8.num_roots(),
        counts_match: ours.len() == atlas_e8.num_roots(),
        matching_roots: our_keys.intersection(&atlas_keys).count(),
        inner_products_match: local_products == atlas_products,
        atlas_vertices: atlas.num_vertices(),
        atlas_sign_classes: atlas_e8
            .count_sign_classes(atlas_embeddings::embedding::AtlasE8Embedding::new().mapping()),
    }
}

/// Atlas vertex/edge counts plus the certification status of the embedding.
pub fn get_atlas_embedding_info() -> AtlasEmbeddingInfo {
    use atlas_embeddings::{atlas::Atlas, embedding::AtlasE8Embedding};

    let atlas = Atlas::new();
    let embedding = AtlasE8Embedding::new();

    AtlasEmbeddingInfo {
        atlas_vertex_count: atlas.labels().len(),
        atlas_edge_count: atlas.num_edges(),
        embedding_verified: embedding.verify_all(),
    }
}

/// Compare the full Cartan matrices up to a simultaneous relabeling of nodes.
pub fn verify_cartan_matrix_with_atlas() -> bool {
    use atlas_embeddings::cartan::CartanMatrix;

    let atlas = CartanMatrix::<8>::e8();
    let entries = atlas.entries().map(|row| row.map(i32::from));
    cartan_diagrams_match(&e8_cartan_matrix(), &entries)
}

fn cartan_diagrams_match(a: &[[i32; 8]; 8], b: &[[i32; 8]; 8]) -> bool {
    // Extend an injective labeling only when all entries on its prefix agree.
    fn extend(a: &[[i32; 8]; 8], b: &[[i32; 8]; 8], map: &mut [usize; 8], i: usize) -> bool {
        if i == map.len() {
            return true;
        }
        for j in 0..map.len() {
            if a[i][i] == b[j][j]
                && !map[..i].contains(&j)
                && (0..i).all(|k| a[i][k] == b[j][map[k]] && a[k][i] == b[map[k]][j])
            {
                map[i] = j;
                if extend(a, b, map, i + 1) {
                    return true;
                }
            }
        }
        false
    }
    extend(a, b, &mut [0; 8], 0)
}

/// Hard-coded textbook root counts for the five exceptional Lie groups.
///
/// These match `MagicSquareLieAlgebra::*.root_count()` in
/// [`super::magic_square`]; the values are repeated here because the Atlas
/// frames them as distinct categorical operations on the 96-vertex graph
/// (Klein x Z/3 product, 96/+- quotient, etc.).
pub fn exceptional_groups_from_atlas() -> ExceptionalGroupsFromAtlas {
    ExceptionalGroupsFromAtlas {
        g2_roots: 12,
        f4_roots: 48,
        e6_roots: 72,
        e7_roots: 126,
        e8_roots: 240,
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // atlas-embeddings 0.1.1 uses e7 + e8 as its seventh root. This joins
    // nodes 6 and 8 into a path. The shared e6 + e7 branches at node 5
    // (one-based). A permutation preserves degrees, so it cannot repair A8.
    #[test]
    fn atlas_simple_roots_span_an_a8_subsystem() {
        let simple = E8RootSystem::simple_roots();
        let roots = crate::e8_basis::root_coordinates();
        assert_eq!(
            simple[6].coords().map(|x| x.numerator()),
            [0, 0, 0, 0, 0, 0, 2, 2]
        );
        for root in &simple {
            assert!(roots.contains(&root.coords().map(|x| x.numerator() as f64 / 2.0)));
        }
        let gram = simple.each_ref().map(|a| {
            simple.each_ref().map(|b| {
                let dot = a.inner_product(b);
                assert_eq!(*dot.denom(), 1);
                i32::try_from(*dot.numer()).unwrap()
            })
        });
        for (i, row) in gram.iter().enumerate() {
            for (j, &value) in row.iter().enumerate() {
                let expected = match i.abs_diff(j) {
                    0 => 2,
                    1 => -1,
                    _ => 0,
                };
                assert_eq!(value, expected, "Atlas Gram ({i}, {j})");
            }
        }
        assert!(!cartan_diagrams_match(&gram, &e8_cartan_matrix()));
        assert!(verify_cartan_matrix_with_atlas());
    }

    #[test]
    fn root_counts_match_atlas() {
        let v = cross_validate_with_atlas();
        assert!(
            v.counts_match,
            "root counts differ: ours={}, atlas={}",
            v.our_root_count, v.atlas_root_count
        );
        assert_eq!(v.our_root_count, 240);
        assert_eq!(v.atlas_root_count, 240);
        assert_eq!(v.matching_roots, 240);
        assert!(v.inner_products_match);
        assert_eq!(v.atlas_vertices, 96);
        assert_eq!(v.atlas_sign_classes, 48);
    }

    #[test]
    fn equal_counts_distinguish_duplicates_and_reflected_chirality() {
        let atlas = E8RootSystem::new();
        let mut roots = generate_e8_roots();
        roots.reverse();
        for root in &mut roots {
            root.coords[0] = -root.coords[0];
        }
        let reflected = compare_roots(&roots, &atlas);
        assert!(reflected.counts_match && reflected.inner_products_match);
        assert_eq!(reflected.matching_roots, 112);

        let mut roots = generate_e8_roots();
        roots[1] = roots[0].clone();
        let duplicate = compare_roots(&roots, &atlas);
        assert!(duplicate.counts_match);
        assert!(!duplicate.inner_products_match);
        assert_eq!(duplicate.matching_roots, 239);
    }

    #[test]
    fn diagram_comparison_detects_one_changed_edge_under_relabeling() {
        let a = e8_cartan_matrix();
        let mut b = a;
        b.reverse();
        for row in &mut b {
            row.reverse();
        }
        assert!(cartan_diagrams_match(&a, &b));
        b[7][6] = 0;
        assert!(!cartan_diagrams_match(&a, &b));
        b[6][7] = 0;
        assert!(!cartan_diagrams_match(&a, &b));
    }

    #[test]
    fn atlas_certifies_its_own_embedding() {
        let info = get_atlas_embedding_info();
        assert_eq!(info.atlas_vertex_count, 96);
        assert!(info.embedding_verified);
    }

    #[test]
    fn our_cartan_matches_atlas_shape() {
        assert!(verify_cartan_matrix_with_atlas());
    }

    #[test]
    fn exceptional_root_counts_sum_to_498() {
        let g = exceptional_groups_from_atlas();
        assert_eq!(g.g2_roots, 12);
        assert_eq!(g.f4_roots, 48);
        assert_eq!(g.e6_roots, 72);
        assert_eq!(g.e7_roots, 126);
        assert_eq!(g.e8_roots, 240);
        let total = g.g2_roots + g.f4_roots + g.e6_roots + g.e7_roots + g.e8_roots;
        assert_eq!(total, 498);
    }
}
