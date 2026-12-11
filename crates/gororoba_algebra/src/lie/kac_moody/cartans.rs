//! Generalized Cartan matrices for the E-series and the classical `A_n`, `D_n` families.
//!
//! All E-series factories share the **branch-at-node-4** Dynkin numbering, so
//! they extend cleanly via the affine node `8` attached to the far end of the
//! long arm at node `0` (`E_9`), and beyond (`E_10`, `E_11`).
//!
//! Sister convention: [`crate::lie::e8::root_system::e8_cartan_matrix`]
//! returns the same 8x8 entries as [`e8_cartan`] but as a `[`[i32; 8]`; 8]`
//! rather than a [`super::GeneralizedCartanMatrix`].

use super::GeneralizedCartanMatrix;

// === E-series Cartan matrices ===

/// E8 Cartan matrix (finite, simply-laced, exceptional).
///
/// Node numbering matches the standard root vectors in `E9RootSystem::new()`:
///
/// ```text
///     0 -- 1 -- 2 -- 3 -- 4 -- 5
///                          |
///                          6 -- 7
/// ```
///
/// Branching at node 4 (degree 3). This is the Gram matrix of the root vectors:
///   alpha_0 = (1,-1,0,0,0,0,0,0), alpha_1 = (0,1,-1,0,0,0,0,0), ...,
///   alpha_6 = (0,0,0,0,0,1,1,0), alpha_7 = (-1/2,-1/2,...,-1/2).
///
/// The shared basis branches at node 4. The affine node attaches to node 0.
pub fn e8_cartan() -> GeneralizedCartanMatrix {
    GeneralizedCartanMatrix::from_array(crate::e8_basis::CARTAN).expect("E8 Cartan matrix is valid")
}

/// Attach the affine node to node zero and extend its chain outwards.
fn extended_cartan<const N: usize>() -> GeneralizedCartanMatrix {
    let mut matrix = [[0; N]; N];
    for (row, entries) in matrix.iter_mut().zip(crate::e8_basis::CARTAN) {
        row[..8].copy_from_slice(&entries);
    }
    for i in 8..N {
        let parent = if i == 8 { 0 } else { i - 1 };
        matrix[i][i] = 2;
        matrix[i][parent] = -1;
        matrix[parent][i] = -1;
    }
    GeneralizedCartanMatrix::from_array(matrix).expect("valid extended E8 Cartan matrix")
}

/// E9 = E8^{(1)} Cartan matrix (affine extension of E8).
///
/// E9 is the affine Kac-Moody algebra associated with E8.
/// It has rank 9 with determinant 0 (one null direction).
/// Important in heterotic string theory compactifications.
///
/// Node numbering: E8 nodes 0-7 (matching `e8_cartan()` and root vectors),
/// plus affine extension node 8 connected to node 0 (end of the long arm).
///
/// The highest root of E8 (in our 0-indexed root-vector convention) is:
///   theta = 2*alpha_0 + 3*alpha_1 + 4*alpha_2 + 5*alpha_3
///         + 6*alpha_4 + 3*alpha_5 + 4*alpha_6 + 2*alpha_7
///         = (1, 0, 0, 0, 0, 0, 0, -1)
/// with <theta, alpha_0> = 1, <theta, alpha_i> = 0 for i > 0.
/// The affine root is alpha_8 = delta - theta, connecting to node 0.
///
/// ```text
///     8 -- 0 -- 1 -- 2 -- 3 -- 4 -- 5
///                               |
///                               6 -- 7
/// ```
pub fn e9_cartan() -> GeneralizedCartanMatrix {
    extended_cartan::<9>()
}

/// E10 Cartan matrix (hyperbolic, Lorentzian signature).
///
/// E10 is conjectured to be a symmetry of M-theory (Damour-Henneaux-Nicolai).
/// The Cartan matrix has signature (9, 1).
///
/// Node numbering: E8 nodes 0-7, affine node 8, hyperbolic node 9.
/// Consistent with `e8_cartan()` / `e9_cartan()` and root vectors.
///
/// ```text
///     9 -- 8 -- 0 -- 1 -- 2 -- 3 -- 4 -- 5
///                                    |
///                                    6 -- 7
/// ```
pub fn e10_cartan() -> GeneralizedCartanMatrix {
    extended_cartan::<10>()
}

/// E11 Cartan matrix (very extended E8).
///
/// E11 is proposed as a hidden symmetry of 11D supergravity (West 2001).
/// Contains E10 as a subalgebra.
///
/// Node numbering: E8 nodes 0-7, affine 8, hyperbolic 9, very extended 10.
///
/// ```text
///     10 -- 9 -- 8 -- 0 -- 1 -- 2 -- 3 -- 4 -- 5
///                                          |
///                                          6 -- 7
/// ```
pub fn e11_cartan() -> GeneralizedCartanMatrix {
    extended_cartan::<11>()
}

/// Create the A_n Cartan matrix (SL(n+1)).
pub fn a_n_cartan(n: usize) -> GeneralizedCartanMatrix {
    let mut entries = vec![vec![0; n]; n];
    for i in 0..n {
        entries[i][i] = 2;
        if i > 0 {
            entries[i][i - 1] = -1;
        }
        if i < n - 1 {
            entries[i][i + 1] = -1;
        }
    }
    GeneralizedCartanMatrix::new(entries).expect("A_n Cartan matrix is valid")
}

/// Create the D_n Cartan matrix (SO(2n)).
pub fn d_n_cartan(n: usize) -> GeneralizedCartanMatrix {
    assert!(n >= 4, "D_n requires n >= 4");
    let mut entries = vec![vec![0; n]; n];

    // Linear chain 0 - 1 - 2 - ... - (n-3) - (n-2)
    for (i, row) in entries.iter_mut().enumerate() {
        row[i] = 2;
    }
    for i in 0..(n - 2) {
        entries[i][i + 1] = -1;
        entries[i + 1][i] = -1;
    }

    // Branch: (n-3) connected to both (n-2) and (n-1)
    entries[n - 3][n - 1] = -1;
    entries[n - 1][n - 3] = -1;

    GeneralizedCartanMatrix::new(entries).expect("D_n Cartan matrix is valid")
}
