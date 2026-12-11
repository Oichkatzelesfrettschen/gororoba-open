// SPDX-License-Identifier: GPL-2.0-or-later
//! Standard Euclidean coordinates and node numbering shared by both E8 APIs.

pub(crate) const SIMPLE_ROOTS: [[f64; 8]; 8] = [
    [1.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0],
    [-0.5, -0.5, -0.5, -0.5, -0.5, -0.5, -0.5, -0.5],
];

pub(crate) const CARTAN: [[i32; 8]; 8] = [
    [2, -1, 0, 0, 0, 0, 0, 0],
    [-1, 2, -1, 0, 0, 0, 0, 0],
    [0, -1, 2, -1, 0, 0, 0, 0],
    [0, 0, -1, 2, -1, 0, 0, 0],
    [0, 0, 0, -1, 2, -1, -1, 0], // branch at node 4 (degree 3)
    [0, 0, 0, 0, -1, 2, 0, 0],
    [0, 0, 0, 0, -1, 0, 2, -1],
    [0, 0, 0, 0, 0, 0, -1, 2],
];

pub(crate) fn root_coordinates() -> Vec<[f64; 8]> {
    let mut roots = Vec::with_capacity(240);

    for i in 0..8 {
        for j in (i + 1)..8 {
            for sign_i in [-1.0, 1.0] {
                for sign_j in [-1.0, 1.0] {
                    let mut coords = [0.0; 8];
                    coords[i] = sign_i;
                    coords[j] = sign_j;
                    roots.push(coords);
                }
            }
        }
    }

    for sign_pattern in 0u8..=255 {
        let minus_count = sign_pattern.count_ones();
        if minus_count.is_multiple_of(2) {
            let mut coords = [0.5; 8];
            for (bit, coord) in coords.iter_mut().enumerate() {
                if (sign_pattern >> bit) & 1 == 1 {
                    *coord = -0.5;
                }
            }
            roots.push(coords);
        }
    }

    assert_eq!(roots.len(), 240, "E8 should have exactly 240 roots");
    roots
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(a: &[f64; 8], b: &[f64; 8]) -> f64 {
        a.iter().zip(b).map(|(x, y)| x * y).sum()
    }

    #[test]
    fn roots_are_distinct_norm_two_vectors_containing_the_simple_roots() {
        let roots = root_coordinates();
        for (i, r) in roots.iter().enumerate() {
            assert_eq!(dot(r, r), 2.0, "root {i}");
            assert!(roots[..i].iter().all(|s| s != r), "root {i} repeats");
        }
        for alpha in &SIMPLE_ROOTS {
            assert!(roots.contains(alpha), "{alpha:?} is not a root");
        }
    }

    #[test]
    fn simple_root_gram_matrix_is_the_cartan_table() {
        for (i, a) in SIMPLE_ROOTS.iter().enumerate() {
            for (j, b) in SIMPLE_ROOTS.iter().enumerate() {
                assert_eq!(dot(a, b), f64::from(CARTAN[i][j]), "({i},{j})");
            }
        }
    }
}
