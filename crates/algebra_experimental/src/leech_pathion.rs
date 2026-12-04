//! Leech lattice embedding into Cayley-Dickson tower algebras.
//!
//! The Leech lattice (Lambda_24) is the unique 24D even unimodular lattice with
//! no vectors of norm 2. Since 24 is not a power of 2, there is no 24D
//! Cayley-Dickson algebra. The nearest CD algebra is the 32D Pathion (2^5).
//!
//! This module provides:
//! - `LeechPathionEmbedding`: 24D -> 32D coordinate embedding; the block is axes
//!   0..23 and its complement is axes 24..31
//! - `LeechCdEmbedding`: Generalized 24D -> any CD dim embedding (32, 64, 128, ...)
//! - `CrossSectorResult`: XOR-index counts of products between the block and its
//!   complement
//! - `sweep_leech_tower`: Sweep all CD dimensions and collect those counts
//!
//! The partition is a coordinate convention of the Cayley-Dickson basis, with
//! e_i e_j = +-e_{i xor j}. The code, field and type names that say "dark sector"
//! name the complement axes only. No field, Lagrangian, coupling or observable
//! map is supplied, so the complement carries no physical sector content.
//! A direct-sum coordinate split is not a tensor-product subsystem split, so
//! cross-block products do not indicate entanglement.
//!
//! # Coordinate-block closure
//!
//! The block {e_0, ..., e_23} is not closed under multiplication: e_8 e_16 =
//! +-e_24. For the Pathion (dim=32), the complement is axes 24-31. Two complement
//! indices share bits 3 and 4, so their XOR is below 8 and lands in the block.
//! At dim D = 2^n the complement {e_24, ..., e_{D - 1}} has D - 24 axes. For
//! D >= 64 its products land partly in the block and partly in the complement:
//! (D - 32)(D - 40) / 2 unordered pairs keep their product index in the
//! complement. Block x complement products land in the block for 128 ordered
//! pairs at every D, and in the complement for 24D - 704.
//!
//! # Pair-domain counts
//!
//! The number of complement pairs (i, j) whose product index i xor j lies in the
//! block depends on the pair domain, with D the algebra dimension (D >= 32):
//!
//! | Domain | Count | D = 32 |
//! |---|---|---|
//! | ordered, including i = j | 24D - 704 | 64 |
//! | ordered, i != j | 23D - 680 | 56 |
//! | unordered, i < j | (23D - 680) / 2 | 28 |
//!
//! The cross-sector loops of this module count unordered pairs i < j for
//! complement x complement, and all 24 x (D - 24) ordered (block, complement)
//! pairs for block x complement.
//!
//! # References
//! - BIB-0318 (Conway 1968): Leech lattice characterization
//! - BIB-0312 (Brown 1967): Generalized Cayley-Dickson norm, division criterion and
//!   zero divisors at dimension 16
//! - BIB-0131 (Conway & Sloane 1999): Sphere Packings, Lattices and Groups

use cd_kernel::cayley_dickson::SignTable;

/// Leech lattice dimension.
pub const LEECH_DIM: usize = 24;
/// Pathion CD algebra dimension (2^5).
pub const PATHION_DIM: usize = 32;
/// Complement dimension for Pathion (32 - 24 = 8).
pub const DARK_SECTOR_DIM: usize = PATHION_DIM - LEECH_DIM;

/// Coordinate embedding of the 24D Leech lattice into the 32D Pathion CD algebra.
///
/// The block occupies axes 0..23; its complement is axes 24..31. The field names
/// `leech_axes` and `dark_axes` name these two index sets.
///
/// # Complement products
///
/// The complement {e_24, ..., e_31} is not a subalgebra of the Pathion. Both
/// operand indices have bits 3 and 4 set, so for i != j the product index i XOR j
/// is below 8 and lies in the block. Concretely: 24 XOR 25 = 1, 24 XOR 31 = 7,
/// 30 XOR 31 = 1. The analysis counts unordered pairs i < j, so
/// dark_dark_to_dark = 0 and dark_dark_to_leech = 28 = C(8, 2). The ordered
/// i != j domain gives 56 = 8 * 7.
///
/// The block x complement loop covers all 24 * 8 = 192 ordered (block,
/// complement) pairs: 128 products land in the block and 64 in the complement.
/// `entanglement_fraction` is the share of all counted products that land in the
/// block: (128 + 28) / (192 + 28) = 0.7091. The value is an index-count ratio and
/// carries no entanglement or physical meaning.
pub struct LeechPathionEmbedding {
    /// Block axes (0..23).
    pub leech_axes: [usize; LEECH_DIM],
    /// Complement axes (24..31).
    pub dark_axes: [usize; DARK_SECTOR_DIM],
}

impl LeechPathionEmbedding {
    /// Create the canonical embedding: block axes 0..23, complement axes 24..31.
    pub fn canonical() -> Self {
        let mut leech_axes = [0usize; LEECH_DIM];
        let mut dark_axes = [0usize; DARK_SECTOR_DIM];
        for (i, ax) in leech_axes.iter_mut().enumerate() {
            *ax = i;
        }
        for (i, ax) in dark_axes.iter_mut().enumerate() {
            *ax = LEECH_DIM + i;
        }
        Self {
            leech_axes,
            dark_axes,
        }
    }

    /// Embed a 24D Leech lattice vector into 32D Pathion space by zero-padding.
    ///
    /// The resulting vector has the Leech components in axes 0..23 and zeros in
    /// axes 24..31 (the complement). This preserves all inner products and norms.
    pub fn embed(&self, leech_vec: &[f64; LEECH_DIM]) -> [f64; PATHION_DIM] {
        let mut result = [0.0f64; PATHION_DIM];
        for (i, &ax) in self.leech_axes.iter().enumerate() {
            result[ax] = leech_vec[i];
        }
        result
    }

    /// Project a 32D Pathion vector down to its 24D Leech component.
    pub fn project_leech(&self, pathion_vec: &[f64; PATHION_DIM]) -> [f64; LEECH_DIM] {
        let mut result = [0.0f64; LEECH_DIM];
        for (i, &ax) in self.leech_axes.iter().enumerate() {
            result[i] = pathion_vec[ax];
        }
        result
    }

    /// Extract the 8D complement component (axes 24..31) from a 32D Pathion vector.
    pub fn project_dark(&self, pathion_vec: &[f64; PATHION_DIM]) -> [f64; DARK_SECTOR_DIM] {
        let mut result = [0.0f64; DARK_SECTOR_DIM];
        for (i, &ax) in self.dark_axes.iter().enumerate() {
            result[i] = pathion_vec[ax];
        }
        result
    }

    /// Verify that embedding preserves the L2 norm (isometry).
    pub fn norm_preserved(&self, leech_vec: &[f64; LEECH_DIM]) -> bool {
        let embedded = self.embed(leech_vec);
        let leech_norm_sq: f64 = leech_vec.iter().map(|x| x * x).sum();
        let pathion_norm_sq: f64 = embedded.iter().map(|x| x * x).sum();
        (leech_norm_sq - pathion_norm_sq).abs() < 1e-12
    }

    /// Report whether a CD basis index lies in the complement (axes 24..31).
    pub fn is_dark_axis(&self, axis: usize) -> bool {
        (LEECH_DIM..PATHION_DIM).contains(&axis)
    }

    /// Count where products land, by XOR product index, in the Pathion.
    ///
    /// Block x complement: all ordered pairs (i, j), i in 0..23, j in 24..31
    /// (192 pairs). Complement x complement: unordered pairs i < j (28 pairs).
    /// Each pair is classified by whether i XOR j is below 24.
    pub fn cross_sector_analysis(&self) -> CrossSectorResult {
        let table = SignTable::new(PATHION_DIM);
        let mut leech_to_leech = 0usize;
        let mut leech_to_dark = 0usize;
        let mut dark_to_leech = 0usize;
        let mut dark_to_dark = 0usize;

        // Leech x Dark products
        for &i in &self.leech_axes {
            for &j in &self.dark_axes {
                let product_idx = i ^ j;
                let _sign = table.sign(i, j);
                if product_idx < LEECH_DIM {
                    leech_to_leech += 1;
                } else {
                    leech_to_dark += 1;
                }
            }
        }

        // Dark x Dark products
        for (di, &i) in self.dark_axes.iter().enumerate() {
            for &j in &self.dark_axes[di + 1..] {
                let product_idx = i ^ j;
                let _sign = table.sign(i, j);
                if product_idx < LEECH_DIM {
                    dark_to_leech += 1;
                } else {
                    dark_to_dark += 1;
                }
            }
        }

        CrossSectorResult {
            leech_dark_to_leech: leech_to_leech,
            leech_dark_to_dark: leech_to_dark,
            dark_dark_to_leech: dark_to_leech,
            dark_dark_to_dark: dark_to_dark,
        }
    }
}

/// Result of cross-sector multiplication analysis.
#[derive(Debug, Clone)]
pub struct CrossSectorResult {
    /// Block x complement ordered pairs whose product index lies in the block.
    pub leech_dark_to_leech: usize,
    /// Block x complement ordered pairs whose product index lies in the complement.
    pub leech_dark_to_dark: usize,
    /// Complement x complement unordered pairs i < j whose product index lies in the block.
    pub dark_dark_to_leech: usize,
    /// Complement x complement unordered pairs i < j whose product index lies in the complement.
    pub dark_dark_to_dark: usize,
}

impl CrossSectorResult {
    /// Share of counted pairs whose product index lies in the block.
    pub fn entanglement_fraction(&self) -> f64 {
        let total = self.leech_dark_to_leech
            + self.leech_dark_to_dark
            + self.dark_dark_to_leech
            + self.dark_dark_to_dark;
        if total == 0 {
            return 0.0;
        }
        let crossing = self.leech_dark_to_leech + self.dark_dark_to_leech;
        crossing as f64 / total as f64
    }
}

// ---------------------------------------------------------------------------
// Generalized Leech embedding into arbitrary CD dimensions
// ---------------------------------------------------------------------------

/// Generalized embedding of the 24D Leech lattice into any CD algebra dim >= 32.
///
/// For CD dimension N (must be a power of 2, N >= 32):
/// - Block: axes 0..23 (always 24D)
/// - Complement: axes 24..N-1 (N-24 dimensional)
///
/// The complement grows with CD dimension:
/// - Pathion (32):  8 axes
/// - Chingon (64):  40 axes
/// - Routon (128):  104 axes
/// - Voudon (256):  232 axes
/// - Eriston (512): 488 axes
///
/// The product-index counts change with dimension because the XOR product
/// index depends on which bits the operands share. Complement x complement
/// counts use unordered pairs i < j.
pub struct LeechCdEmbedding {
    /// CD algebra dimension.
    pub cd_dim: usize,
    /// Complement size (cd_dim - 24).
    pub dark_dim: usize,
}

impl LeechCdEmbedding {
    /// Create a Leech embedding for the given CD dimension.
    ///
    /// Panics if `cd_dim` is not a power of 2 or is less than 32.
    pub fn new(cd_dim: usize) -> Self {
        assert!(cd_dim.is_power_of_two(), "CD dim must be a power of 2");
        assert!(cd_dim >= 32, "CD dim must be >= 32 to contain 24D Leech");
        Self {
            cd_dim,
            dark_dim: cd_dim - LEECH_DIM,
        }
    }

    /// Report whether a basis index lies in the block (axes 0..23).
    pub fn is_leech(&self, axis: usize) -> bool {
        axis < LEECH_DIM
    }

    /// Report whether a basis index lies in the complement (axes 24..cd_dim-1).
    pub fn is_dark(&self, axis: usize) -> bool {
        axis >= LEECH_DIM && axis < self.cd_dim
    }

    /// Count where block x complement and complement x complement products land.
    ///
    /// Block x complement uses all ordered pairs; complement x complement uses
    /// unordered pairs i < j.
    pub fn cross_sector_analysis(&self) -> CrossSectorResult {
        let table = SignTable::new(self.cd_dim);
        let mut leech_to_leech = 0usize;
        let mut leech_to_dark = 0usize;
        let mut dark_to_leech = 0usize;
        let mut dark_to_dark = 0usize;

        // Leech x Dark products: i in 0..24, j in 24..cd_dim
        for i in 0..LEECH_DIM {
            for j in LEECH_DIM..self.cd_dim {
                let product_idx = i ^ j;
                let _sign = table.sign(i, j);
                if product_idx < LEECH_DIM {
                    leech_to_leech += 1;
                } else {
                    leech_to_dark += 1;
                }
            }
        }

        // Complement x complement: unordered pairs i < j
        for i in LEECH_DIM..self.cd_dim {
            for j in (i + 1)..self.cd_dim {
                let product_idx = i ^ j;
                let _sign = table.sign(i, j);
                if product_idx < LEECH_DIM {
                    dark_to_leech += 1;
                } else {
                    dark_to_dark += 1;
                }
            }
        }

        CrossSectorResult {
            leech_dark_to_leech: leech_to_leech,
            leech_dark_to_dark: leech_to_dark,
            dark_dark_to_leech: dark_to_leech,
            dark_dark_to_dark: dark_to_dark,
        }
    }

    /// Count the same pair domains as `cross_sector_analysis` from XOR index
    /// arithmetic alone, with no SignTable. Suitable for large dimensions.
    pub fn xor_sector_analysis(&self) -> CrossSectorResult {
        let mut leech_to_leech = 0usize;
        let mut leech_to_dark = 0usize;
        let mut dark_to_leech = 0usize;
        let mut dark_to_dark = 0usize;

        // Leech x Dark
        for i in 0..LEECH_DIM {
            for j in LEECH_DIM..self.cd_dim {
                let product_idx = i ^ j;
                if product_idx < LEECH_DIM {
                    leech_to_leech += 1;
                } else {
                    leech_to_dark += 1;
                }
            }
        }

        // Complement x complement: unordered pairs i < j
        for i in LEECH_DIM..self.cd_dim {
            for j in (i + 1)..self.cd_dim {
                let product_idx = i ^ j;
                if product_idx < LEECH_DIM {
                    dark_to_leech += 1;
                } else {
                    dark_to_dark += 1;
                }
            }
        }

        CrossSectorResult {
            leech_dark_to_leech: leech_to_leech,
            leech_dark_to_dark: leech_to_dark,
            dark_dark_to_leech: dark_to_leech,
            dark_dark_to_dark: dark_to_dark,
        }
    }
}

/// Summary of block and complement product-index counts for one CD dimension.
#[derive(Debug, Clone)]
pub struct DarkSectorSummary {
    /// CD algebra dimension.
    pub cd_dim: usize,
    /// CD algebra name.
    pub cd_name: &'static str,
    /// Complement size (cd_dim - 24).
    pub dark_dim: usize,
    /// Product-index counts.
    pub cross_sector: CrossSectorResult,
    /// Share of counted pairs whose product index lies in the block.
    pub entanglement_fraction: f64,
    /// Fraction of complement x complement unordered pairs whose product index stays in the complement.
    pub dark_dark_retention: f64,
}

/// Sweep all CD dimensions from 32 to `max_dim` and collect the product-index counts.
///
/// Uses `xor_sector_analysis` (fast, no SignTable).
pub fn sweep_leech_tower(max_dim: usize) -> Vec<DarkSectorSummary> {
    use super::cd_tower_violations::CD_TOWER;

    CD_TOWER
        .iter()
        .filter(|&&(dim, _)| dim >= 32 && dim <= max_dim)
        .map(|&(dim, name)| {
            let emb = LeechCdEmbedding::new(dim);
            let cs = emb.xor_sector_analysis();
            let entanglement = cs.entanglement_fraction();
            let dd_total = cs.dark_dark_to_leech + cs.dark_dark_to_dark;
            let dark_retention = if dd_total > 0 {
                cs.dark_dark_to_dark as f64 / dd_total as f64
            } else {
                0.0
            };
            DarkSectorSummary {
                cd_dim: dim,
                cd_name: name,
                dark_dim: dim - LEECH_DIM,
                cross_sector: cs,
                entanglement_fraction: entanglement,
                dark_dark_retention: dark_retention,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cd_kernel::cayley_dickson::cd_multiply;

    // --- Pathion-specific tests (32D) ---

    #[test]
    fn test_leech_pathion_embedding_isometry() {
        let emb = LeechPathionEmbedding::canonical();
        // Unit vector along first axis
        let mut v = [0.0f64; LEECH_DIM];
        v[0] = 1.0;
        assert!(emb.norm_preserved(&v));

        // Arbitrary non-trivial vector
        let v2 = [
            1.0, 2.0, 3.0, 0.0, -1.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 4.0, 0.0, 0.0, 0.0, 0.0,
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -7.0,
        ];
        assert!(emb.norm_preserved(&v2));
    }

    #[test]
    fn test_leech_pathion_roundtrip() {
        let emb = LeechPathionEmbedding::canonical();
        let v = [
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
            17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0,
        ];
        let embedded = emb.embed(&v);
        let projected = emb.project_leech(&embedded);
        for i in 0..LEECH_DIM {
            assert!(
                (projected[i] - v[i]).abs() < 1e-12,
                "roundtrip mismatch at axis {i}: {} vs {}",
                projected[i],
                v[i]
            );
        }
        // Dark sector should be zero
        let dark = emb.project_dark(&embedded);
        for (i, &d) in dark.iter().enumerate().take(DARK_SECTOR_DIM) {
            assert!(
                d.abs() < 1e-12,
                "complement should be zero, got {} at axis {}",
                d,
                i
            );
        }
    }

    #[test]
    fn test_dark_sector_xor_structure() {
        // Verify: i XOR j for distinct i, j in 24..31 always lands in 0..7 (the block).
        let emb = LeechPathionEmbedding::canonical();
        for &i in &emb.dark_axes {
            for &j in &emb.dark_axes {
                if i == j {
                    continue;
                }
                let product_idx = i ^ j;
                assert!(
                    product_idx < LEECH_DIM,
                    "complement x complement product should land in Leech: {} XOR {} = {}",
                    i,
                    j,
                    product_idx
                );
            }
        }
    }

    #[test]
    fn test_cross_sector_analysis() {
        let emb = LeechPathionEmbedding::canonical();
        let result = emb.cross_sector_analysis();

        // All complement x complement products land in the block (XOR clears bits 3 and 4)
        assert_eq!(
            result.dark_dark_to_dark, 0,
            "complement x complement cannot stay in dark: i XOR j clears bit 4"
        );
        assert!(
            result.dark_dark_to_leech > 0,
            "complement x complement must produce Leech-sector products"
        );

        // Total Leech x Dark pairs = 24 * 8 = 192
        let total_ld = result.leech_dark_to_leech + result.leech_dark_to_dark;
        assert_eq!(
            total_ld,
            LEECH_DIM * DARK_SECTOR_DIM,
            "should cover all Leech x Dark pairs"
        );
    }

    #[test]
    fn test_pathion_complement_pairs_unordered_28() {
        let emb = LeechPathionEmbedding::canonical();
        let cs = emb.cross_sector_analysis();
        assert_eq!(cs.dark_dark_to_leech, 28, "unordered pairs i < j");
        assert_eq!(cs.dark_dark_to_dark, 0);
        let general = LeechCdEmbedding::new(32).cross_sector_analysis();
        assert_eq!(general.dark_dark_to_leech, 28);
        assert_eq!(general.dark_dark_to_dark, 0);
    }

    #[test]
    fn test_complement_pair_counts_by_domain() {
        for &d in &[32usize, 64, 128] {
            let mut ordered_with_diag = 0usize;
            let mut ordered_off_diag = 0usize;
            let mut unordered = 0usize;
            for i in LEECH_DIM..d {
                for j in LEECH_DIM..d {
                    if (i ^ j) >= LEECH_DIM {
                        continue;
                    }
                    ordered_with_diag += 1;
                    if i != j {
                        ordered_off_diag += 1;
                    }
                    if i < j {
                        unordered += 1;
                    }
                }
            }
            assert_eq!(ordered_with_diag, 24 * d - 704, "D={d}");
            assert_eq!(ordered_off_diag, 23 * d - 680, "D={d}");
            assert_eq!(unordered, (23 * d - 680) / 2, "D={d}");
            let emb = LeechCdEmbedding::new(d);
            let (ds, dark) = (d as i64, (d - LEECH_DIM) as i64);
            let retained = ((ds - 32) * (ds - 40) / 2) as usize;
            assert_eq!(
                dark * (dark - 1) / 2,
                (unordered + retained) as i64,
                "D={d}"
            );
            for cs in [emb.xor_sector_analysis(), emb.cross_sector_analysis()] {
                assert_eq!(cs.leech_dark_to_leech, 128, "D={d}");
                assert_eq!(cs.leech_dark_to_dark, 24 * d - 704, "D={d}");
                assert_eq!(cs.dark_dark_to_leech, unordered, "D={d}");
                assert_eq!(cs.dark_dark_to_dark, retained, "D={d}");
            }
        }
    }

    #[test]
    fn test_coordinate_block_is_not_closed() {
        // e_8 e_16 = +-e_24 with the crate's own multiplication.
        let mut a = vec![0.0f64; PATHION_DIM];
        let mut b = vec![0.0f64; PATHION_DIM];
        a[8] = 1.0;
        b[16] = 1.0;
        let p = cd_multiply(&a, &b);
        assert_eq!(p[24].abs(), 1.0);
        for (k, &c) in p.iter().enumerate() {
            if k != 24 {
                assert_eq!(c, 0.0, "unexpected component at {k}");
            }
        }
    }

    #[test]
    fn test_is_dark_axis() {
        let emb = LeechPathionEmbedding::canonical();
        for i in 0..24 {
            assert!(!emb.is_dark_axis(i), "axis {i} should be Leech sector");
        }
        for i in 24..32 {
            assert!(emb.is_dark_axis(i), "axis {i} should be complement");
        }
    }

    // --- Generalized Leech embedding tests ---

    #[test]
    fn test_leech_cd_embedding_pathion_matches() {
        // LeechCdEmbedding at dim=32 should produce identical cross-sector
        // results as LeechPathionEmbedding.
        let pathion = LeechPathionEmbedding::canonical();
        let pathion_cs = pathion.cross_sector_analysis();

        let general = LeechCdEmbedding::new(32);
        let general_cs = general.cross_sector_analysis();

        assert_eq!(
            pathion_cs.leech_dark_to_leech,
            general_cs.leech_dark_to_leech
        );
        assert_eq!(pathion_cs.leech_dark_to_dark, general_cs.leech_dark_to_dark);
        assert_eq!(pathion_cs.dark_dark_to_leech, general_cs.dark_dark_to_leech);
        assert_eq!(pathion_cs.dark_dark_to_dark, general_cs.dark_dark_to_dark);
    }

    #[test]
    fn test_xor_matches_full_analysis_at_32() {
        // xor_sector_analysis should produce identical sector counts as
        // cross_sector_analysis (which also computes signs).
        let emb = LeechCdEmbedding::new(32);
        let full = emb.cross_sector_analysis();
        let xor = emb.xor_sector_analysis();

        assert_eq!(full.leech_dark_to_leech, xor.leech_dark_to_leech);
        assert_eq!(full.leech_dark_to_dark, xor.leech_dark_to_dark);
        assert_eq!(full.dark_dark_to_leech, xor.dark_dark_to_leech);
        assert_eq!(full.dark_dark_to_dark, xor.dark_dark_to_dark);
    }

    #[test]
    fn test_dark_dim_grows_with_cd_dim() {
        for &dim in &[32, 64, 128, 256, 512] {
            let emb = LeechCdEmbedding::new(dim);
            assert_eq!(emb.dark_dim, dim - 24);
        }
    }

    #[test]
    fn test_chingon_dark_sector_structure() {
        // At dim=64 (Chingon), complement is 40D (axes 24..63).
        // Dark x Dark: i XOR j for i, j in 24..63.
        // Some products land in Leech (0..23), some stay in dark (24..63).
        let emb = LeechCdEmbedding::new(64);
        let cs = emb.xor_sector_analysis();

        // Dark x Dark should have both Leech and dark landing zones at dim >= 64
        // because the complement is large enough to contain XOR products.
        // e.g., 24 XOR 25 = 1 (Leech), but 32 XOR 33 = 1 (also Leech),
        //       while 24 XOR 32 = 56 (dark).
        assert!(
            cs.dark_dark_to_leech > 0,
            "some dark products should land in Leech"
        );
        // At dim=64, complement has 40 axes, so some complement x complement products
        // can stay in dark: e.g., 24 XOR 48 = 40 (still dark at dim=64).
        assert!(
            cs.dark_dark_to_dark > 0,
            "at dim=64, some complement x complement products stay in dark"
        );

        // Total dark pairs = C(40, 2) = 780
        let dd_total = cs.dark_dark_to_leech + cs.dark_dark_to_dark;
        assert_eq!(dd_total, 40 * 39 / 2, "should cover all C(40,2) dark pairs");
    }

    #[test]
    fn test_routon_dark_sector_structure() {
        // At dim=128 (Routon), complement is 104D (axes 24..127).
        let emb = LeechCdEmbedding::new(128);
        let cs = emb.xor_sector_analysis();

        let dd_total = cs.dark_dark_to_leech + cs.dark_dark_to_dark;
        assert_eq!(dd_total, 104 * 103 / 2);

        // Entanglement fraction should be well-defined
        let ef = cs.entanglement_fraction();
        assert!(
            ef > 0.0 && ef < 1.0,
            "entanglement fraction {ef} should be in (0,1)"
        );
    }

    #[test]
    fn test_sweep_leech_tower() {
        let summaries = sweep_leech_tower(512);
        // Should include: 32, 64, 128, 256, 512 = 5 entries
        assert_eq!(summaries.len(), 5);

        // Verify dark dims
        assert_eq!(summaries[0].dark_dim, 8); // Pathion
        assert_eq!(summaries[1].dark_dim, 40); // Chingon
        assert_eq!(summaries[2].dark_dim, 104); // Routon
        assert_eq!(summaries[3].dark_dim, 232); // Voudon
        assert_eq!(summaries[4].dark_dim, 488); // Eriston

        // All should have non-zero entanglement
        for s in &summaries {
            assert!(
                s.entanglement_fraction > 0.0,
                "dim={} should have non-zero entanglement",
                s.cd_dim
            );
        }

        // Pathion: dark_dark_retention should be 0 (all escape to Leech)
        assert!(
            (summaries[0].dark_dark_retention).abs() < 1e-12,
            "Pathion complement x complement should have 0% retention"
        );

        // Higher dims: dark_dark_retention should be > 0
        for s in &summaries[1..] {
            assert!(
                s.dark_dark_retention > 0.0,
                "dim={} should have positive dark retention",
                s.cd_dim
            );
        }
    }

    #[test]
    fn test_entanglement_fraction_trend() {
        // As CD dimension grows, the complement dominates and the fraction
        // of products landing in the 24D Leech sector should decrease.
        let summaries = sweep_leech_tower(512);
        for i in 1..summaries.len() {
            // Entanglement fraction should generally decrease with dimension
            // (more complement axes means a smaller share of XOR products lands in 0..23)
            // This is a structural property of XOR topology.
            assert!(
                summaries[i].entanglement_fraction <= summaries[i - 1].entanglement_fraction + 0.01,
                "entanglement should not increase significantly: dim={} ({:.4}) vs dim={} ({:.4})",
                summaries[i].cd_dim,
                summaries[i].entanglement_fraction,
                summaries[i - 1].cd_dim,
                summaries[i - 1].entanglement_fraction
            );
        }
    }

    #[test]
    fn test_dark_dark_retention_increases() {
        // As CD dimension grows, the complement retains more of its own products.
        let summaries = sweep_leech_tower(512);
        for i in 1..summaries.len() {
            assert!(
                summaries[i].dark_dark_retention >= summaries[i - 1].dark_dark_retention,
                "dark retention should increase: dim={} ({:.4}) vs dim={} ({:.4})",
                summaries[i].cd_dim,
                summaries[i].dark_dark_retention,
                summaries[i - 1].cd_dim,
                summaries[i - 1].dark_dark_retention
            );
        }
    }
}
