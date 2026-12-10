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
