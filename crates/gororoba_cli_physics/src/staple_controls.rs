//! Temporal-window controls for the staple-associator detector.
//!
//! The staple associator at position k consumes rows k..k+5 (three
//! overlapping 4-lag staples) and is, by the coefficient census
//! (C-1630), the norm of a fixed 1848-term sparse cubic filter with
//! coefficients in {-2, +2}. Any fair mechanism comparison therefore
//! needs controls with the SAME six-sample receptive field, and --
//! for the tensor controls -- the same sparsity pattern, coefficient
//! magnitude, normalization, and arithmetic budget. The decisive
//! question: does the Cayley-Dickson coefficient pattern outperform
//! generic six-sample cubic temporal geometry, or does any cubic
//! filter with this support do as well?
//!
//! Two control families live here:
//!
//! Tensor controls -- `SparseCubicTensor` evaluates sum_{i,j,k}
//! c_{ijk} a_i b_j c_k e_{i XOR j XOR k} over staple triples with the
//! associator's own normalization. `from_associator` extracts the
//! exact CD tensor (and reproduces `joint_associator_norms` to
//! floating-point identity); `sign_scrambled` keeps the support and
//! |c| = 2 but redraws every sign from a seeded stream, destroying the
//! CD sign coherence while preserving everything else.
//!
//! Classical window baselines -- cumulative rotation, maximum
//! rotation, maximum PVI (partial variance of increments, normalized
//! per file by the RMS lag-1 increment), and the maximum Gram
//! determinant volume |det(dB_i, dB_{i+1}, dB_{i+2})| over the three
//! consecutive increment triples, which is cubic in the increments and
//! is the natural "generic cubic geometry" statistic. PVI's full-file
//! normalization extends its dependency beyond the six-sample window;
//! score alignment alone therefore establishes only numerator support.
//!
//! Channel-axis probes permute (Bx, By, Bz) BEFORE embedding via
//! `permute_channels`; Cayley-Dickson multiplication is not SO(3)
//! equivariant, so a detector edge that survives axis permutation is
//! intrinsic while one that vanishes is coordinate-encoded.

use cd_kernel::mult_table::CdMultTable;
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::staple_associator::STAPLE_DIM;

/// Require both label classes before computing a Mann-Whitney ROC-AUC.
pub fn require_auc_classes(labels: &[bool], population: &str) -> anyhow::Result<()> {
    anyhow::ensure!(
        labels.iter().any(|&label| label) && labels.iter().any(|&label| !label),
        "{population} requires at least one positive and one negative label"
    );
    Ok(())
}

/// A sign function sigma(i,j) in {+1,-1} on the 16-element basis: the twist
/// of a unital XOR-graded algebra, e_i e_j = sigma(i,j) e_{i XOR j}.
pub type Twist = [[i8; STAPLE_DIM]; STAPLE_DIM];

/// The Cayley-Dickson twist read off the SHA-verified multiplication
/// table, so a random-twist ladder has the true sedenion twist at rung
/// zero in the same representation.
pub fn cd_twist(table: &CdMultTable) -> Twist {
    let mut sigma = [[0i8; STAPLE_DIM]; STAPLE_DIM];
    for (i, row) in sigma.iter_mut().enumerate() {
        for (j, entry) in row.iter_mut().enumerate() {
            let (sign, index) = table.multiply_basis(i, j);
            assert_eq!(
                index,
                i ^ j,
                "the CD product of e_{i} and e_{j} is XOR-graded"
            );
            *entry = sign;
        }
    }
    sigma
}

/// A uniformly random unital twist: sigma(0,j) = sigma(i,0) = +1 and every
/// other sign is an independent fair draw from the seeded stream.
pub fn random_unital_twist(rng: &mut ChaCha8Rng) -> Twist {
    let mut sigma = [[1i8; STAPLE_DIM]; STAPLE_DIM];
    for row in sigma.iter_mut().skip(1) {
        for entry in row.iter_mut().skip(1) {
            *entry = if rng.random_range(0..2) == 0 { 1 } else { -1 };
        }
    }
    sigma
}

/// Row-major sha256 of the twist as bytes 0x01 / 0xff, so a draw can be
/// named and reproduced from its hash alone.
pub fn twist_sha256(sigma: &Twist) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    for row in sigma {
        for &entry in row {
            hasher.update([entry as u8]);
        }
    }
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The 35 lines of PG(3, 2), ordered canonically: each line is (a, b, c)
/// with 1 <= a < b < c <= 15 and a ^ b = c.
pub const PG32_LINE_COUNT: usize = 35;

/// Enumerate all 35 projective lines in PG(3, 2) = ((Z_2)^4 \ {0}) / ~ .
pub fn pg32_lines() -> [(usize, usize, usize); PG32_LINE_COUNT] {
    let mut lines = [(0, 0, 0); PG32_LINE_COUNT];
    let mut count = 0;
    for a in 1..STAPLE_DIM {
        for b in (a + 1)..STAPLE_DIM {
            let c = a ^ b;
            if b < c {
                lines[count] = (a, b, c);
                count += 1;
            }
        }
    }
    assert_eq!(count, PG32_LINE_COUNT);
    lines
}

/// The 15 Fano planes of PG(3, 2): kernels of the 15 nonzero linear forms
/// on (Z_2)^4, each with 7 nonzero points.
pub fn pg32_planes() -> [[usize; 7]; 15] {
    let mut planes = [[0usize; 7]; 15];
    for (slot, func) in (1u32..16).enumerate() {
        let mut n = 0;
        for x in 1..16u32 {
            if (func & x).count_ones() % 2 == 0 {
                planes[slot][n] = x as usize;
                n += 1;
            }
        }
        assert_eq!(n, 7);
    }
    planes
}

/// Associator support of `sigma` restricted to one Fano plane.
/// Cayley-Dickson sedenions put this at 168 on exactly eight of the fifteen
/// planes (those planes are octonion subalgebras).
pub fn plane_associator_terms(sigma: &Twist, plane: &[usize; 7]) -> usize {
    let mut terms = 0;
    for &i in plane {
        for &j in plane {
            for &k in plane {
                let c = i32::from(sigma[i][j]) * i32::from(sigma[i ^ j][k])
                    - i32::from(sigma[j][k]) * i32::from(sigma[i][j ^ k]);
                if c != 0 {
                    terms += 1;
                }
            }
        }
    }
    terms
}

/// How many of the 15 planes are octonion (168 associator terms) for `sigma`.
pub fn octonion_plane_count(sigma: &Twist) -> usize {
    pg32_planes()
        .iter()
        .filter(|plane| plane_associator_terms(sigma, plane) == 168)
        .count()
}

/// Number of the 15 planes that contain the line and are octonion for `sigma`.
pub fn line_octonion_incidence(sigma: &Twist, line: (usize, usize, usize)) -> usize {
    let (a, b, c) = line;
    pg32_planes()
        .iter()
        .filter(|plane| {
            plane.contains(&a)
                && plane.contains(&b)
                && plane.contains(&c)
                && plane_associator_terms(sigma, plane) == 168
        })
        .count()
}

/// Build a basis-alternative, anticommutative unital twist from orientation
/// signs on the 35 lines of PG(3, 2).
///
/// For each line (a, b, c) with a ^ b = c, sign s in {+1, -1}:
/// cyclic pairs: sigma(a, b) = sigma(b, c) = sigma(c, a) = s
/// anticyclic:   sigma(b, a) = sigma(c, b) = sigma(a, c) = -s
/// imaginary squares: sigma(i, i) = -1
/// identity row/col: sigma(0, i) = sigma(i, 0) = +1.
///
/// This construction guarantees that every pair of basis elements generates
/// an associative (quaternionic or sub-quaternionic) algebra: [e_i, e_i, e_j] = 0,
/// [e_i, e_j, e_j] = 0, and [e_i, e_j, e_i] = 0 identically for all i, j.
pub fn twist_from_line_orientations(
    lines: &[(usize, usize, usize); PG32_LINE_COUNT],
    signs: &[i8; PG32_LINE_COUNT],
) -> Twist {
    let mut sigma = [[1i8; STAPLE_DIM]; STAPLE_DIM];
    for (i, row) in sigma.iter_mut().enumerate().skip(1) {
        row[i] = -1;
    }
    for (&(a, b, c), &s) in lines.iter().zip(signs.iter()) {
        sigma[a][b] = s;
        sigma[b][c] = s;
        sigma[c][a] = s;
        sigma[b][a] = -s;
        sigma[c][b] = -s;
        sigma[a][c] = -s;
    }
    sigma
}

/// Extract line orientations from an existing basis-alternative twist (e.g. CD).
pub fn extract_line_orientations(
    sigma: &Twist,
    lines: &[(usize, usize, usize); PG32_LINE_COUNT],
) -> [i8; PG32_LINE_COUNT] {
    let mut signs = [0i8; PG32_LINE_COUNT];
    for (k, &(a, b, _c)) in lines.iter().enumerate() {
        signs[k] = sigma[a][b];
    }
    signs
}

/// A uniformly random basis-alternative twist: fair draw of the 35 line signs.
pub fn random_alternative_twist(
    lines: &[(usize, usize, usize); PG32_LINE_COUNT],
    rng: &mut ChaCha8Rng,
) -> Twist {
    let mut signs = [1i8; PG32_LINE_COUNT];
    for s in signs.iter_mut() {
        *s = if rng.random_range(0..2) == 0 { 1 } else { -1 };
    }
    twist_from_line_orientations(lines, &signs)
}

/// Generate a uniformly random invertible 4x4 matrix over GF(2) (an element of GL(4, Z_2)).
/// Group order is (16-1)(16-2)(16-4)(16-8) = 15 * 14 * 12 * 8 = 20,160.
pub fn random_gl4_z2(rng: &mut ChaCha8Rng) -> [u8; 4] {
    let r0 = rng.random_range(1..16) as u8;
    let mut r1 = rng.random_range(1..16) as u8;
    while r1 == r0 {
        r1 = rng.random_range(1..16) as u8;
    }
    let span2 = [0, r0, r1, r0 ^ r1];
    let mut r2 = rng.random_range(1..16) as u8;
    while span2.contains(&r2) {
        r2 = rng.random_range(1..16) as u8;
    }
    let mut span3 = [0u8; 8];
    for (idx, &x) in span2.iter().enumerate() {
        span3[idx] = x;
        span3[idx + 4] = x ^ r2;
    }
    let mut r3 = rng.random_range(1..16) as u8;
    while span3.contains(&r3) {
        r3 = rng.random_range(1..16) as u8;
    }
    [r0, r1, r2, r3]
}

/// Apply a GL(4, Z_2) matrix to an index in 0..15.
pub fn apply_gl4(matrix: &[u8; 4], v: usize) -> usize {
    let mut out = 0;
    for (bit, &row) in matrix.iter().enumerate() {
        let dot = (row as usize & v).count_ones() % 2;
        out |= dot << bit;
    }
    out as usize
}

/// Construct an algebra-isomorphic relabeling of the Cayley-Dickson twist.
///
/// Under any linear automorphism pi in GL(4, Z_2) and signs s in {+1, -1}^16 (`s[0]=+1`):
/// `sigma'(i, j) = s[i] * s[j] * s[i ^ j] * sigma0(pi(i), pi(j))`.
///
/// The map `F: e_i -> s[i] * e_{pi(i)}` is an algebra isomorphism from (A, sigma')
/// to (A, sigma0). Its associator tensor has identically 1848 terms (924 positive,
/// 924 negative) with coefficients in {-2, +2}. GL relabelings can move the
/// nonzero coordinate triples; equal cardinality does not imply equal support.
pub fn isomorphic_twist(sigma0: &Twist, matrix: &[u8; 4], signs: &[i8; STAPLE_DIM]) -> Twist {
    let mut perm = [0usize; STAPLE_DIM];
    for (i, p) in perm.iter_mut().enumerate() {
        *p = apply_gl4(matrix, i);
    }
    let mut sigma = [[1i8; STAPLE_DIM]; STAPLE_DIM];
    for i in 0..STAPLE_DIM {
        for j in 0..STAPLE_DIM {
            let pi_i = perm[i];
            let pi_j = perm[j];
            let raw = sigma0[pi_i][pi_j];
            let s = signs[i] * signs[j] * signs[i ^ j];
            sigma[i][j] = raw * s;
        }
    }
    sigma
}

/// Random draw from the algebra-isomorphic relabeling orbit.
pub fn random_isomorphic_twist(sigma0: &Twist, rng: &mut ChaCha8Rng) -> Twist {
    let matrix = random_gl4_z2(rng);
    let mut signs = [1i8; STAPLE_DIM];
    for s in signs.iter_mut().skip(1) {
        *s = if rng.random_range(0..2) == 0 { 1 } else { -1 };
    }
    isomorphic_twist(sigma0, &matrix, &signs)
}

/// Generate a uniformly random normalized 2-cocycle on (Z_2)^4:
/// sigma(i, j) = (-1)^{i^T B j} * tau(i) * tau(j) * tau(i ^ j)
/// where B is a random 4x4 matrix over GF(2) and tau: {0..15} -> {+1, -1}
/// with tau(0) = +1.
///
/// A normalized 2-cocycle defines an associative twisted group algebra,
/// so its associator tensor is identically zero (0 terms).
pub fn random_normalized_cocycle(rng: &mut ChaCha8Rng) -> Twist {
    let mut b = [[0u8; 4]; 4];
    for row in b.iter_mut() {
        for entry in row.iter_mut() {
            *entry = rng.random_range(0..2) as u8;
        }
    }
    let mut tau = [1i8; STAPLE_DIM];
    for entry in tau.iter_mut().skip(1) {
        *entry = if rng.random_range(0..2) == 0 { 1 } else { -1 };
    }
    let mut sigma = [[1i8; STAPLE_DIM]; STAPLE_DIM];
    for i in 0..STAPLE_DIM {
        for j in 0..STAPLE_DIM {
            let mut quad = 0u32;
            for (p, row) in b.iter().enumerate() {
                if ((i >> p) & 1) != 0 {
                    for (q, &entry) in row.iter().enumerate() {
                        if ((j >> q) & 1) != 0 && entry == 1 {
                            quad ^= 1;
                        }
                    }
                }
            }
            let sign_b: i8 = if quad == 1 { -1 } else { 1 };
            sigma[i][j] = sign_b * tau[i] * tau[j] * tau[i ^ j];
        }
    }
    sigma
}

/// Where a canonical score sits relative to an ensemble's central 95 percent interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnsembleIntervalPosition {
    Below,
    Inside,
    Above,
}

/// Compare `canonical` to `[p2_5, p97_5]`. Equality on a fence sits inside.
pub fn ensemble_interval_position(
    canonical: f64,
    p2_5: f64,
    p97_5: f64,
) -> EnsembleIntervalPosition {
    if canonical > p97_5 {
        EnsembleIntervalPosition::Above
    } else if canonical < p2_5 {
        EnsembleIntervalPosition::Below
    } else {
        EnsembleIntervalPosition::Inside
    }
}

/// Sparse rank-3 tensor over the 16-component staple space: terms are
/// (i, j, k, coefficient), output component is i XOR j XOR k.
pub struct SparseCubicTensor {
    terms: Vec<(u8, u8, u8, i8)>,
}

impl SparseCubicTensor {
    /// Extract the exact basis-associator tensor from the SHA-verified
    /// multiplication table: coefficient of [e_i, e_j, e_k] is
    /// s(i,j)s(i^j,k) - s(j,k)s(i,j^k), nonzero on 1848 of 4096 triples.
    pub fn from_associator(table: &CdMultTable) -> Self {
        let mut terms = Vec::with_capacity(1848);
        for i in 0..STAPLE_DIM {
            for j in 0..STAPLE_DIM {
                for k in 0..STAPLE_DIM {
                    let (s_ij, ij) = table.multiply_basis(i, j);
                    let (s_ij_k, _) = table.multiply_basis(ij, k);
                    let (s_jk, jk) = table.multiply_basis(j, k);
                    let (s_i_jk, _) = table.multiply_basis(i, jk);
                    let c =
                        i32::from(s_ij) * i32::from(s_ij_k) - i32::from(s_jk) * i32::from(s_i_jk);
                    if c != 0 {
                        terms.push((i as u8, j as u8, k as u8, c as i8));
                    }
                }
            }
        }
        Self { terms }
    }

    /// The associator tensor of the unital XOR-graded algebra with
    /// multiplication e_i e_j = sigma(i,j) e_{i XOR j}: the coefficient of
    /// [e_i, e_j, e_k] is sigma(i,j) sigma(i^j,k) - sigma(j,k) sigma(i,j^k),
    /// the same formula `from_associator` evaluates on the Cayley-Dickson
    /// sign table. `from_twist(&cd_twist(table))` therefore reproduces
    /// `from_associator(table)` term for term, and a random twist yields a
    /// genuine (in general non-alternative) algebra with its own zero
    /// pattern, one rung above the sign scramble that keeps the CD support
    /// but is no algebra at all.
    pub fn from_twist(sigma: &Twist) -> Self {
        let mut terms = Vec::with_capacity(2048);
        for i in 0..STAPLE_DIM {
            for j in 0..STAPLE_DIM {
                for k in 0..STAPLE_DIM {
                    let ij = i ^ j;
                    let jk = j ^ k;
                    let c = i32::from(sigma[i][j]) * i32::from(sigma[ij][k])
                        - i32::from(sigma[j][k]) * i32::from(sigma[i][jk]);
                    if c != 0 {
                        terms.push((i as u8, j as u8, k as u8, c as i8));
                    }
                }
            }
        }
        Self { terms }
    }

    /// Positive and negative coefficient counts over the support.
    pub fn sign_counts(&self) -> (usize, usize) {
        let positive = self.terms.iter().filter(|t| t.3 > 0).count();
        (positive, self.terms.len() - positive)
    }

    /// Same support and |coefficient| = 2, every sign redrawn from a
    /// seeded ChaCha8 stream: the CD sign coherence is destroyed while
    /// sparsity, magnitude, receptive field, normalization, and
    /// arithmetic budget stay fixed.
    pub fn sign_scrambled(&self, seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let terms = self
            .terms
            .iter()
            .map(|&(i, j, k, c)| {
                let sign: i8 = if rng.random_range(0..2) == 0 { 1 } else { -1 };
                (i, j, k, c.abs() * sign)
            })
            .collect();
        Self { terms }
    }

    /// Same support and |coefficient| = 2, signs redrawn from a seeded
    /// ChaCha8 stream with the sign of (k, j, i) tied to minus the sign of
    /// (i, j, k). The tie keeps the flexible law [x, y, x] = 0 of the
    /// Cayley-Dickson associator, so the form vanishes on three equal
    /// staples, as the associator does on a steady field; `sign_scrambled`
    /// draws the two signs independently and responds to field direction
    /// there. The tie keeps no other identity: a steady staple s is an
    /// alternative element, [x, s, s] = [s, s, x] = 0, so the associator is
    /// second order in the departure from a steady field, while this
    /// scramble has T(x, s, s) != 0 and is first order.
    pub fn sign_scrambled_flexible(&self, seed: u64) -> anyhow::Result<Self> {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let magnitude: std::collections::HashMap<(u8, u8, u8), i8> = self
            .terms
            .iter()
            .map(|&(i, j, k, c)| ((i, j, k), c.abs()))
            .collect();
        let mut drawn = std::collections::HashMap::with_capacity(self.terms.len() / 2);
        for &(i, j, k, c) in &self.terms {
            anyhow::ensure!(i != k, "term ({i}, {j}, {i}) breaks the flexible law");
            anyhow::ensure!(
                magnitude.get(&(k, j, i)) == Some(&c.abs()),
                "term ({i}, {j}, {k}) has no outer-swap partner of equal magnitude"
            );
            if i < k {
                let sign: i8 = if rng.random_range(0..2) == 0 { 1 } else { -1 };
                drawn.insert((i, j, k), sign);
            }
        }
        let terms = self
            .terms
            .iter()
            .map(|&(i, j, k, c)| {
                let sign = if i < k {
                    drawn.get(&(i, j, k)).copied()
                } else {
                    drawn.get(&(k, j, i)).map(|&partner| -partner)
                };
                let sign = sign.ok_or_else(|| {
                    anyhow::anyhow!("term ({i}, {j}, {k}) has no outer-swap partner")
                })?;
                Ok((i, j, k, c.abs() * sign))
            })
            .collect::<anyhow::Result<Vec<_>>>()?;
        Ok(Self { terms })
    }

    /// The same tensor read through a relabeling of the staple coordinates
    /// (`staple_relabeling`): T'(x, y, z) = T(Px, Py, Pz). Every permutation
    /// of a two-bit index is affine over GF(2), so the relabeling p satisfies
    /// p(i) ^ p(j) ^ p(k) = p(i ^ j ^ k); the XOR output grading is kept up
    /// to a permutation of outputs, which leaves the norm unchanged. The
    /// stored tensor is that contraction with its outputs permuted, so it
    /// keeps the norm of every contraction and with it each vanishing identity
    /// of the associator; since a steady staple maps to a steady staple, it
    /// keeps the second-order response to a departure from a steady field.
    /// The 9216 relabelings give 192 distinct score functions: the signs act
    /// through their parity alone and channel permutations in classes of three.
    pub fn relabeled(&self, seed: u64) -> Self {
        let (target, sign) = staple_relabeling(seed);
        self.relabeled_by(&target, &sign)
    }

    /// The tensor read through the relabeling that moves lag block l to block
    /// `lag_orders()[lag_index][l]` and permutes the channels of every block by the
    /// representative of channel class `class_index`, with every sign +1. The 24 lag
    /// orders and 8 channel classes index the 192 score functions of the relabeling family.
    pub fn relabeled_enumerated(
        &self,
        lag_index: usize,
        class_index: usize,
    ) -> anyhow::Result<Self> {
        anyhow::ensure!(
            lag_index < LAG_ORDER_COUNT,
            "lag index {lag_index} is outside 0..24"
        );
        anyhow::ensure!(
            class_index < CHANNEL_CLASS_COUNT,
            "channel class {class_index} is outside 0..8"
        );
        let (target, sign) = relabeling(
            &lag_orders()[lag_index],
            &channel_class_representatives()[class_index],
            &[1; 4],
        );
        Ok(self.relabeled_by(&target, &sign))
    }

    fn relabeled_by(&self, target: &[usize; STAPLE_DIM], sign: &[i8; STAPLE_DIM]) -> Self {
        let coefficient: std::collections::HashMap<(u8, u8, u8), i8> = self
            .terms
            .iter()
            .map(|&(i, j, k, c)| ((i, j, k), c))
            .collect();
        let mut terms = Vec::with_capacity(self.terms.len());
        for i in 0..STAPLE_DIM {
            for j in 0..STAPLE_DIM {
                for k in 0..STAPLE_DIM {
                    let source = (target[i] as u8, target[j] as u8, target[k] as u8);
                    if let Some(&c) = coefficient.get(&source) {
                        terms.push((i as u8, j as u8, k as u8, c * sign[i] * sign[j] * sign[k]));
                    }
                }
            }
        }
        Self { terms }
    }

    /// Number of nonzero terms.
    pub fn term_count(&self) -> usize {
        self.terms.len()
    }

    /// Norm of the tensor contraction over one staple triple, divided
    /// by |a||b||c| + 1e-30 -- the associator's own normalization.
    pub fn normalized_score(
        &self,
        a: &[f64; STAPLE_DIM],
        b: &[f64; STAPLE_DIM],
        c: &[f64; STAPLE_DIM],
    ) -> f64 {
        let mut out = [0.0_f64; STAPLE_DIM];
        for &(i, j, k, coeff) in &self.terms {
            let prod = a[i as usize] * b[j as usize] * c[k as usize];
            if prod != 0.0 {
                out[(i ^ j ^ k) as usize] += f64::from(coeff) * prod;
            }
        }
        let raw = out.iter().map(|x| x * x).sum::<f64>().sqrt();
        let na = a.iter().map(|x| x * x).sum::<f64>().sqrt();
        let nb = b.iter().map(|x| x * x).sum::<f64>().sqrt();
        let nc = c.iter().map(|x| x * x).sum::<f64>().sqrt();
        raw / (na * nb * nc + 1e-30)
    }

    /// Read-only access to the non-zero terms (i, j, k, coeff).
    pub fn terms(&self) -> &[(u8, u8, u8, i8)] {
        &self.terms
    }

    /// Score a single staple triple with a precomputed inverse denominator.
    pub fn score_triple_precomputed(
        &self,
        a: &[f64; STAPLE_DIM],
        b: &[f64; STAPLE_DIM],
        c: &[f64; STAPLE_DIM],
        inv_denom: f64,
    ) -> f64 {
        if self.terms.is_empty() {
            return 0.0;
        }
        let mut out = [0.0_f64; STAPLE_DIM];
        for &(i, j, k, coeff) in &self.terms {
            let prod = a[i as usize] * b[j as usize] * c[k as usize];
            if prod != 0.0 {
                out[(i ^ j ^ k) as usize] += f64::from(coeff) * prod;
            }
        }
        let raw_sq: f64 = out.iter().map(|x| x * x).sum();
        raw_sq.sqrt() * inv_denom
    }

    /// Scores over consecutive staple triples, aligned with
    /// `joint_associator_norms`.
    pub fn scores(&self, staples: &[[f64; STAPLE_DIM]]) -> Vec<f64> {
        if staples.len() < 3 {
            return Vec::new();
        }
        (0..staples.len() - 2)
            .map(|k| self.normalized_score(&staples[k], &staples[k + 1], &staples[k + 2]))
            .collect()
    }
}

/// A relabeling of the staple coordinates that the staple packing admits:
/// one permutation of the four lag blocks, one permutation of the four
/// channels applied inside every block and one sign per channel, drawn from a
/// seeded ChaCha8 stream. Coordinate n maps to `target[n]` with sign
/// `sign[n]`, so a steady staple (q, q, q, q) maps to a steady staple.
fn staple_relabeling(seed: u64) -> ([usize; STAPLE_DIM], [i8; STAPLE_DIM]) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut permutation = || {
        let mut order = [0_usize, 1, 2, 3];
        for last in (1..4).rev() {
            order.swap(last, rng.random_range(0..=last));
        }
        order
    };
    let lags = permutation();
    let channels = permutation();
    let signs: [i8; 4] = std::array::from_fn(|_| if rng.random_range(0..2) == 0 { 1 } else { -1 });
    relabeling(&lags, &channels, &signs)
}

/// The coordinate map of one relabeling: coordinate n of lag block n / 4 and
/// channel n % 4 goes to block `lags[n / 4]`, channel `channels[n % 4]`, with
/// the sign of its channel.
fn relabeling(
    lags: &[usize; 4],
    channels: &[usize; 4],
    signs: &[i8; 4],
) -> ([usize; STAPLE_DIM], [i8; STAPLE_DIM]) {
    (
        std::array::from_fn(|n| 4 * lags[n / 4] + channels[n % 4]),
        std::array::from_fn(|n| signs[n % 4]),
    )
}

/// Number of orders of the four lag blocks.
pub const LAG_ORDER_COUNT: usize = 24;
/// Number of classes of channel permutations that give one score function.
pub const CHANNEL_CLASS_COUNT: usize = 8;

/// Lag orders not drawn by any relabeling seed of 1000..=1018, other than the identity.
/// An order is the array `lags` of a relabeling: lag block l moves to block `order[l]`.
pub const UNSAMPLED_LAG_ORDERS: [[usize; 4]; 9] = [
    [0, 1, 3, 2],
    [0, 2, 1, 3],
    [0, 3, 1, 2],
    [1, 0, 2, 3],
    [1, 0, 3, 2],
    [1, 2, 0, 3],
    [1, 3, 2, 0],
    [3, 0, 1, 2],
    [3, 1, 2, 0],
];

fn permutations_of_four() -> Vec<[usize; 4]> {
    let mut orders = Vec::with_capacity(LAG_ORDER_COUNT);
    for a in 0..4_usize {
        for b in (0..4).filter(|&b| b != a) {
            for c in (0..4).filter(|&c| c != a && c != b) {
                orders.push([a, b, c, 6 - a - b - c]);
            }
        }
    }
    orders
}

/// The 24 orders of the four lag blocks, lexicographic from 0123 to 3210.
pub fn lag_orders() -> [[usize; 4]; LAG_ORDER_COUNT] {
    permutations_of_four()
        .try_into()
        .expect("four elements have 24 orders")
}

/// `order[0] - order[1] - order[2] + order[3]`: the parity character of Z2 x Z2 on the
/// profile that `order` lists, zero exactly when the profile is affine in the lag bits.
pub fn lag_parity(order: &[usize; 4]) -> i32 {
    order[0] as i32 - order[1] as i32 - order[2] as i32 + order[3] as i32
}

/// The inverse of an order: the lag block that `order` sends to block m is
/// `inverse[m]`.
pub fn inverse_lag_order(order: &[usize; 4]) -> [usize; 4] {
    let mut inverse = [0; 4];
    for (block, &target) in order.iter().enumerate() {
        inverse[target] = block;
    }
    inverse
}

/// The parity that sets the response to a linear trend. A relabeling with array `lags`
/// places block l at `lags[l]`, so a ramp that is l in block l reads
/// `inverse_lag_order(lags)` in the relabeled blocks, and the second-order response is
/// proportional to the parity of that profile.
pub fn trend_parity(order: &[usize; 4]) -> i32 {
    lag_parity(&inverse_lag_order(order))
}

type TermList = Vec<(u8, u8, u8, i8)>;

/// Classes of channel permutations that give the same relabeled tensor, each in
/// lexicographic order, classes ordered by their least member (identity lags, signs +1).
///
/// The permutations 0231 and 0312, the rotations of the three imaginary quaternion units,
/// leave the canonical tensor term for term unchanged, so channel permutations that differ by
/// them on the output side give one tensor and one score function; the 24 permutations form
/// 8 classes of 3.
fn channel_classes() -> &'static [Vec<[usize; 4]>] {
    static CLASSES: std::sync::OnceLock<Vec<Vec<[usize; 4]>>> = std::sync::OnceLock::new();
    CLASSES.get_or_init(|| {
        let table = CdMultTable::generate(STAPLE_DIM);
        let canonical = SparseCubicTensor::from_associator(&table);
        let mut classes: Vec<(TermList, Vec<[usize; 4]>)> = Vec::new();
        for channels in permutations_of_four() {
            let (target, sign) = relabeling(&[0, 1, 2, 3], &channels, &[1; 4]);
            let terms = canonical.relabeled_by(&target, &sign).terms;
            match classes.iter_mut().find(|(known, _)| *known == terms) {
                Some((_, members)) => members.push(channels),
                None => classes.push((terms, vec![channels])),
            }
        }
        assert_eq!(
            classes.len(),
            CHANNEL_CLASS_COUNT,
            "channel classes of the canonical tensor"
        );
        classes.into_iter().map(|(_, members)| members).collect()
    })
}

/// The least channel permutation of each class that gives one score function, classes in
/// lexicographic order of their representative; class 0 holds the identity.
///
/// The three-element subgroup H = {0123, 0231, 0312} of channel permutations acts trivially
/// on the score: each member leaves the associator tensor unchanged term for term, so the
/// class of a permutation c is `{n -> h[c[n]] : h in H}`. The lag order does not enter the
/// class. The sign pattern acts through its parity: an odd parity maps each class to a fixed
/// partner class (the test of the relabeling family records the pairing).
pub fn channel_class_representatives() -> [[usize; 4]; CHANNEL_CLASS_COUNT] {
    let classes = channel_classes();
    std::array::from_fn(|index| classes[index][0])
}

/// Apply a channel permutation to (Bx, By, Bz) rows before embedding.
/// The magnitude channel is permutation-invariant, so this probes the
/// detector's dependence on the physical axis-to-basis assignment.
pub fn permute_channels(rows: &[[f64; 3]], perm: [usize; 3]) -> Vec<[f64; 3]> {
    rows.iter()
        .map(|r| [r[perm[0]], r[perm[1]], r[perm[2]]])
        .collect()
}

/// Angle between consecutive field vectors: acos of the clamped cosine,
/// zero when either vector vanishes.
fn pair_angle(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    let na = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    let nb = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt();
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    let cosv = ((a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / (na * nb)).clamp(-1.0, 1.0);
    cosv.acos()
}

/// Window statistics aligned with the associator. Entry k uses rows
/// k..k+5 for rotation, Gram volume, and the PVI numerator. PVI also
/// uses the RMS increment across all input rows as calibration context.
/// Output length is rows.len().saturating_sub(5).
pub struct SixSampleBaselines {
    pub cum_rotation: Vec<f64>,
    pub max_rotation: Vec<f64>,
    pub max_pvi: Vec<f64>,
    pub max_gram_volume: Vec<f64>,
}

/// Compute all four classical baselines in one pass. PVI normalizes
/// each lag-1 increment by the file-level RMS increment (Greco &
/// Matthaeus convention applied per daily file). PVI therefore depends
/// on samples outside its six-sample numerator window, including later
/// samples; its score describes an offline daily-file measurement.
pub fn six_sample_baselines(rows: &[[f64; 3]]) -> SixSampleBaselines {
    let n = rows.len();
    if n < 6 {
        return SixSampleBaselines {
            cum_rotation: Vec::new(),
            max_rotation: Vec::new(),
            max_pvi: Vec::new(),
            max_gram_volume: Vec::new(),
        };
    }
    // Lag-1 increments and their file-level RMS for PVI normalization.
    let inc: Vec<[f64; 3]> = (1..n)
        .map(|i| {
            [
                rows[i][0] - rows[i - 1][0],
                rows[i][1] - rows[i - 1][1],
                rows[i][2] - rows[i - 1][2],
            ]
        })
        .collect();
    let inc_norm: Vec<f64> = inc
        .iter()
        .map(|d| (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt())
        .collect();
    let rms = (inc_norm.iter().map(|x| x * x).sum::<f64>() / inc_norm.len() as f64).sqrt();
    let pvi_denom = rms + 1e-30;

    let angles: Vec<f64> = (1..n).map(|i| pair_angle(&rows[i - 1], &rows[i])).collect();

    let windows = n - 5;
    let mut cum_rotation = Vec::with_capacity(windows);
    let mut max_rotation = Vec::with_capacity(windows);
    let mut max_pvi = Vec::with_capacity(windows);
    let mut max_gram_volume = Vec::with_capacity(windows);
    for k in 0..windows {
        // Window rows k..k+5 own increments/angles k..k+4 (five pairs).
        let a = &angles[k..k + 5];
        cum_rotation.push(a.iter().sum::<f64>());
        max_rotation.push(a.iter().copied().fold(0.0_f64, f64::max));
        max_pvi.push(
            inc_norm[k..k + 5]
                .iter()
                .map(|x| x / pvi_denom)
                .fold(0.0_f64, f64::max),
        );
        // Three consecutive increment triples fit in five increments;
        // |det| is the parallelepiped volume, cubic in the increments.
        let mut vol = 0.0_f64;
        for t in k..k + 3 {
            let (d0, d1, d2) = (&inc[t], &inc[t + 1], &inc[t + 2]);
            let det = d0[0] * (d1[1] * d2[2] - d1[2] * d2[1])
                - d0[1] * (d1[0] * d2[2] - d1[2] * d2[0])
                + d0[2] * (d1[0] * d2[1] - d1[1] * d2[0]);
            vol = vol.max(det.abs());
        }
        max_gram_volume.push(vol);
    }
    SixSampleBaselines {
        cum_rotation,
        max_rotation,
        max_pvi,
        max_gram_volume,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::staple_associator::{joint_associator_norms, staple_embedding};

    fn synthetic_rows(n: usize) -> Vec<[f64; 3]> {
        (0..n)
            .map(|i| {
                let t = i as f64 * 0.37;
                [t.sin() * 3.0 + 1.0, (t * 1.7).cos() * 2.0, t * 0.1 - 0.5]
            })
            .collect()
    }

    #[test]
    fn associator_tensor_reproduces_joint_associator_norms() {
        let table = CdMultTable::generate(STAPLE_DIM);
        let tensor = SparseCubicTensor::from_associator(&table);
        assert_eq!(tensor.term_count(), 1848);
        let staples = staple_embedding(&synthetic_rows(24));
        let via_tensor = tensor.scores(&staples);
        let via_table = joint_associator_norms(&staples, true);
        assert_eq!(via_tensor.len(), via_table.len());
        for (t, m) in via_tensor.iter().zip(&via_table) {
            assert!(
                (t - m).abs() <= 1e-12 * m.abs().max(1.0),
                "tensor {t} vs mult-table {m}"
            );
        }
    }

    #[test]
    fn from_twist_of_the_cd_twist_reproduces_from_associator() {
        let table = CdMultTable::generate(STAPLE_DIM);
        let cd = SparseCubicTensor::from_associator(&table);
        let sigma = cd_twist(&table);
        let twisted = SparseCubicTensor::from_twist(&sigma);
        assert_eq!(twisted.terms, cd.terms);
        assert_eq!(cd.term_count(), 1848);
        assert_eq!(sigma[0][5], 1);
        assert_eq!(sigma[5][0], 1);
    }

    #[test]
    fn random_twist_is_unital_and_yields_a_different_algebra() {
        let mut rng = ChaCha8Rng::seed_from_u64(7);
        let sigma = random_unital_twist(&mut rng);
        assert!(sigma[0].iter().all(|&s| s == 1));
        assert!(sigma.iter().all(|row| row[0] == 1));
        let t = SparseCubicTensor::from_twist(&sigma);
        assert!(t.term_count() > 0);
        let table = CdMultTable::generate(STAPLE_DIM);
        let cd = SparseCubicTensor::from_associator(&table);
        assert_ne!(t.terms, cd.terms);
        let (pos, neg) = t.sign_counts();
        assert_eq!(pos + neg, t.term_count());
        let again = random_unital_twist(&mut ChaCha8Rng::seed_from_u64(7));
        assert_eq!(twist_sha256(&again), twist_sha256(&sigma));
        assert_ne!(twist_sha256(&sigma), twist_sha256(&cd_twist(&table)));
    }

    #[test]
    fn flexible_scramble_keeps_outer_antisymmetry_and_vanishes_on_equal_staples() {
        let table = CdMultTable::generate(STAPLE_DIM);
        let canonical = SparseCubicTensor::from_associator(&table);
        let flexible = canonical.sign_scrambled_flexible(1007).unwrap();
        let free = canonical.sign_scrambled(1007);
        assert_eq!(flexible.term_count(), canonical.term_count());
        assert_ne!(flexible.terms(), canonical.terms());
        for tensor in [&canonical, &flexible] {
            let coefficient: std::collections::HashMap<(u8, u8, u8), i8> = tensor
                .terms()
                .iter()
                .map(|&(i, j, k, c)| ((i, j, k), c))
                .collect();
            for (&(i, j, k), &c) in &coefficient {
                assert_ne!(i, k);
                assert_eq!(coefficient.get(&(k, j, i)), Some(&-c));
            }
        }
        let v: [f64; STAPLE_DIM] = std::array::from_fn(|n| 0.3 + 0.1 * n as f64);
        assert!(canonical.normalized_score(&v, &v, &v) < 1e-12);
        assert!(flexible.normalized_score(&v, &v, &v) < 1e-12);
        assert!(free.normalized_score(&v, &v, &v) > 1e-6);
        let w: [f64; STAPLE_DIM] = std::array::from_fn(|n| 1.0 - 0.07 * ((n * n) % 11) as f64);
        assert!(canonical.normalized_score(&v, &w, &v) < 1e-12);
        assert!(flexible.normalized_score(&v, &w, &v) < 1e-12);
        assert!(free.normalized_score(&v, &w, &v) > 1e-6);
    }

    #[test]
    fn steady_staple_is_alternative_for_the_associator_and_not_for_the_flexible_scramble() {
        let table = CdMultTable::generate(STAPLE_DIM);
        let canonical = SparseCubicTensor::from_associator(&table);
        let flexible = canonical.sign_scrambled_flexible(1007).unwrap();
        let steady = staple_embedding(&[[3.1, -4.2, 5.3]; 4])[0];
        let w: [f64; STAPLE_DIM] = std::array::from_fn(|n| 1.0 - 0.07 * ((n * n) % 11) as f64);
        assert!(canonical.normalized_score(&w, &steady, &steady) < 1e-12);
        assert!(canonical.normalized_score(&steady, &steady, &w) < 1e-12);
        assert!(canonical.normalized_score(&steady, &w, &steady) < 1e-12);
        assert!(flexible.normalized_score(&steady, &w, &steady) < 1e-12);
        assert!(flexible.normalized_score(&w, &steady, &steady) > 1e-6);
        assert!(flexible.normalized_score(&steady, &steady, &w) > 1e-6);
    }

    #[test]
    fn relabeled_associator_is_the_associator_of_relabeled_staples() {
        let table = CdMultTable::generate(STAPLE_DIM);
        let canonical = SparseCubicTensor::from_associator(&table);
        let vector = |shift: usize| -> [f64; STAPLE_DIM] {
            std::array::from_fn(|n| 1.0 - 0.07 * (((n + shift) * (n + 3 * shift + 1)) % 11) as f64)
        };
        let (a, b, c) = (vector(0), vector(2), vector(5));
        let steady = staple_embedding(&[[3.1, -4.2, 5.3]; 4])[0];
        let mut distinct = 0;
        for seed in [1000, 1001, 1002, 1003] {
            let relabeled = canonical.relabeled(seed);
            assert_eq!(relabeled.term_count(), canonical.term_count());
            let (target, sign) = staple_relabeling(seed);
            let apply = |v: &[f64; STAPLE_DIM]| {
                let mut out = [0.0_f64; STAPLE_DIM];
                for ((&to, &s), &value) in target.iter().zip(&sign).zip(v) {
                    out[to] = f64::from(s) * value;
                }
                out
            };
            let score = relabeled.normalized_score(&a, &b, &c);
            let direct = canonical.normalized_score(&apply(&a), &apply(&b), &apply(&c));
            assert!(
                (score - direct).abs() < 1e-12,
                "seed {seed}: {score} vs {direct}"
            );
            assert!(relabeled.normalized_score(&a, &b, &a) < 1e-12);
            assert!(relabeled.normalized_score(&a, &steady, &steady) < 1e-12);
            assert!(relabeled.normalized_score(&steady, &steady, &a) < 1e-12);
            if (score - canonical.normalized_score(&a, &b, &c)).abs() > 1e-6 {
                distinct += 1;
            }
        }
        assert!(
            distinct >= 2,
            "{distinct} of 4 relabelings change the score"
        );
    }

    #[test]
    fn relabeling_family_holds_192_score_functions() {
        let table = CdMultTable::generate(STAPLE_DIM);
        let canonical = SparseCubicTensor::from_associator(&table);
        let vector = |shift: usize| -> [f64; STAPLE_DIM] {
            std::array::from_fn(|n| {
                (0.37 * (n * n + 3 * shift * n + shift + 1) as f64).sin() + 0.1 * shift as f64
            })
        };
        let probes = [
            [vector(1), vector(2), vector(3)],
            [vector(4), vector(5), vector(6)],
        ];
        let mut permutations = Vec::new();
        for a in 0..4_usize {
            for b in (0..4).filter(|&b| b != a) {
                for c in (0..4).filter(|&c| c != a && c != b) {
                    permutations.push([a, b, c, 6 - a - b - c]);
                }
            }
        }
        assert_eq!(permutations.len(), 24);
        let mut classes = std::collections::HashMap::<String, usize>::new();
        for lags in &permutations {
            for channels in &permutations {
                for mask in 0..16_u8 {
                    let signs: [i8; 4] =
                        std::array::from_fn(|bit| if (mask >> bit) & 1 == 1 { -1 } else { 1 });
                    let (target, sign) = relabeling(lags, channels, &signs);
                    let apply = |v: &[f64; STAPLE_DIM]| {
                        let mut out = [0.0_f64; STAPLE_DIM];
                        for ((&to, &s), &value) in target.iter().zip(&sign).zip(v) {
                            out[to] = f64::from(s) * value;
                        }
                        out
                    };
                    let key = probes
                        .iter()
                        .map(|[a, b, c]| {
                            let score = canonical.normalized_score(&apply(a), &apply(b), &apply(c));
                            format!("{score:.9e}")
                        })
                        .collect::<Vec<_>>()
                        .join(" ");
                    *classes.entry(key).or_default() += 1;
                }
            }
        }
        assert_eq!(classes.len(), 192);
        assert!(classes.values().all(|&members| members == 48));
        let (target, sign) = relabeling(&[1, 0, 3, 2], &[2, 3, 0, 1], &[1, -1, 1, 1]);
        let [a, b, c] = &probes[0];
        let apply = |v: &[f64; STAPLE_DIM]| {
            let mut out = [0.0_f64; STAPLE_DIM];
            for ((&to, &s), &value) in target.iter().zip(&sign).zip(v) {
                out[to] = f64::from(s) * value;
            }
            out
        };
        let stored = canonical
            .relabeled_by(&target, &sign)
            .normalized_score(a, b, c);
        let direct = canonical.normalized_score(&apply(a), &apply(b), &apply(c));
        assert!((stored - direct).abs() < 1e-12, "{stored} vs {direct}");
    }

    #[test]
    fn flexible_scramble_rejects_a_support_without_equal_outer_swap_partners() {
        let unpaired = SparseCubicTensor {
            terms: vec![(0, 1, 2, 2)],
        };
        assert!(unpaired.sign_scrambled_flexible(1).is_err());
        let unequal = SparseCubicTensor {
            terms: vec![(0, 1, 2, 2), (2, 1, 0, -1)],
        };
        assert!(unequal.sign_scrambled_flexible(1).is_err());
        let repeated = SparseCubicTensor {
            terms: vec![(3, 1, 3, 2)],
        };
        assert!(repeated.sign_scrambled_flexible(1).is_err());
    }

    #[test]
    fn sign_scrambled_keeps_support_changes_scores() {
        let table = CdMultTable::generate(STAPLE_DIM);
        let tensor = SparseCubicTensor::from_associator(&table);
        let scrambled = tensor.sign_scrambled(7);
        assert_eq!(scrambled.term_count(), 1848);
        let staples = staple_embedding(&synthetic_rows(24));
        let a = tensor.scores(&staples);
        let b = scrambled.scores(&staples);
        let diff: f64 = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).sum();
        assert!(diff > 1e-6, "scrambling the signs changes the scores");
    }

    #[test]
    fn identity_permutation_is_identity() {
        let rows = synthetic_rows(12);
        let same = permute_channels(&rows, [0, 1, 2]);
        assert_eq!(rows, same[..]);
        let swapped = permute_channels(&rows, [1, 0, 2]);
        assert!(rows.iter().zip(&swapped).any(|(a, b)| a != b));
    }

    #[test]
    fn pvi_calibration_uses_increments_outside_the_scored_window() {
        let original_rows: Vec<[f64; 3]> =
            (1..=7).map(|value| [f64::from(value), 0.0, 0.0]).collect();
        let mut changed_rows = original_rows.clone();
        changed_rows[6] = [106.0, 0.0, 0.0];
        assert_eq!(original_rows[..6], changed_rows[..6]);

        let original = six_sample_baselines(&original_rows);
        let changed = six_sample_baselines(&changed_rows);
        assert_eq!(original.max_pvi[0], 1.0);
        let expected_pvi = (6.0_f64 / 10005.0).sqrt();
        assert!((changed.max_pvi[0] - expected_pvi).abs() < 1e-14);
        assert!(changed.max_pvi[0] < original.max_pvi[0]);
    }

    #[test]
    fn local_window_statistics_ignore_suffix_changes() {
        let original_rows = synthetic_rows(12);
        let mut changed_rows = original_rows.clone();
        for row in &mut changed_rows[6..] {
            *row = [106.0, -42.0, 17.0];
        }
        let original = six_sample_baselines(&original_rows);
        let changed = six_sample_baselines(&changed_rows);
        assert_eq!(original.cum_rotation[0], changed.cum_rotation[0]);
        assert_eq!(original.max_rotation[0], changed.max_rotation[0]);
        assert_eq!(original.max_gram_volume[0], changed.max_gram_volume[0]);
        let original_associator = joint_associator_norms(&staple_embedding(&original_rows), true);
        let changed_associator = joint_associator_norms(&staple_embedding(&changed_rows), true);
        assert_eq!(original_associator[0], changed_associator[0]);
        assert_ne!(original.max_pvi[0], changed.max_pvi[0]);
    }

    #[test]
    fn baselines_align_with_associator_length() {
        let rows = synthetic_rows(40);
        let staples = staple_embedding(&rows);
        let assoc = joint_associator_norms(&staples, true);
        let base = six_sample_baselines(&rows);
        assert_eq!(base.cum_rotation.len(), assoc.len());
        assert_eq!(base.max_pvi.len(), assoc.len());
        assert_eq!(base.max_gram_volume.len(), assoc.len());
        assert!(
            base.cum_rotation
                .iter()
                .all(|&x| (0.0..=5.0 * std::f64::consts::PI).contains(&x))
        );
        assert!(
            base.max_rotation
                .iter()
                .zip(&base.cum_rotation)
                .all(|(m, c)| m <= c)
        );
    }

    #[test]
    fn score_triple_precomputed_matches_normalized_score() {
        let table = CdMultTable::generate(STAPLE_DIM);
        let cd = SparseCubicTensor::from_associator(&table);
        let rows = synthetic_rows(10);
        let staples = staple_embedding(&rows);
        let a = &staples[0];
        let b = &staples[1];
        let c = &staples[2];
        let na = a.iter().map(|x| x * x).sum::<f64>().sqrt();
        let nb = b.iter().map(|x| x * x).sum::<f64>().sqrt();
        let nc = c.iter().map(|x| x * x).sum::<f64>().sqrt();
        let inv_denom = 1.0 / (na * nb * nc + 1e-30);
        let s1 = cd.normalized_score(a, b, c);
        let s2 = cd.score_triple_precomputed(a, b, c, inv_denom);
        assert!((s1 - s2).abs() <= 1e-12 * s1.abs().max(1.0));
    }

    #[test]
    fn pg32_lines_reproduce_cd_twist() {
        let lines = pg32_lines();
        assert_eq!(lines.len(), 35);
        let table = CdMultTable::generate(STAPLE_DIM);
        let cd = cd_twist(&table);
        let signs = extract_line_orientations(&cd, &lines);
        let reconstructed = twist_from_line_orientations(&lines, &signs);
        assert_eq!(reconstructed, cd);
    }

    #[test]
    fn normalized_cocycles_have_zero_associator() {
        let mut rng = ChaCha8Rng::seed_from_u64(12345);
        for _ in 0..20 {
            let cocycle = random_normalized_cocycle(&mut rng);
            // Verify unital
            for (i, row) in cocycle.iter().enumerate() {
                assert_eq!(cocycle[0][i], 1);
                assert_eq!(row[0], 1);
            }
            let tensor = SparseCubicTensor::from_twist(&cocycle);
            assert_eq!(
                tensor.term_count(),
                0,
                "any 2-cocycle must have vanishing associator"
            );
        }
    }

    #[test]
    fn isomorphic_twists_preserve_terms_and_balance() {
        let table = CdMultTable::generate(STAPLE_DIM);
        let cd = cd_twist(&table);
        let canonical = SparseCubicTensor::from_twist(&cd);
        let support = |tensor: &SparseCubicTensor| {
            tensor
                .terms()
                .iter()
                .map(|&(first, second, third, _)| (first, second, third))
                .collect::<std::collections::BTreeSet<_>>()
        };
        let canonical_support = support(&canonical);
        let mut moved_support = false;
        let mut rng = ChaCha8Rng::seed_from_u64(54321);
        for _ in 0..10 {
            let iso = random_isomorphic_twist(&cd, &mut rng);
            let tensor = SparseCubicTensor::from_twist(&iso);
            assert_eq!(
                tensor.term_count(),
                1848,
                "isomorphic twists must have 1848 terms"
            );
            let (pos, neg) = tensor.sign_counts();
            assert_eq!(pos, 924);
            assert_eq!(neg, 924);
            moved_support |= support(&tensor) != canonical_support;
        }
        assert!(
            moved_support,
            "GL relabeling can move support despite matching cardinality"
        );
    }

    #[test]
    fn auc_requires_both_classes() {
        for labels in [&[][..], &[true, true], &[false, false]] {
            assert!(require_auc_classes(labels, "fixture").is_err());
        }
        assert!(require_auc_classes(&[false, true], "fixture").is_ok());
    }

    #[test]
    fn random_alternative_twists_satisfy_basis_alternativity() {
        let lines = pg32_lines();
        let mut rng = ChaCha8Rng::seed_from_u64(999);
        for _ in 0..5 {
            let sigma = random_alternative_twist(&lines, &mut rng);
            for i in 1..STAPLE_DIM {
                assert_eq!(sigma[i][i], -1);
                for j in 1..STAPLE_DIM {
                    if i != j {
                        assert_eq!(sigma[i][j], -sigma[j][i], "anticommutative");
                        // Left alternativity [e_i, e_i, e_j] = 0 <=> sigma(i, i ^ j) == -sigma(i, j)
                        assert_eq!(sigma[i][i ^ j], -sigma[i][j], "left alternative on basis");
                    }
                }
            }
        }
    }

    #[test]
    fn pg32_hyperplane_octonion_count_is_eight() {
        let table = CdMultTable::generate(STAPLE_DIM);
        let cd = cd_twist(&table);
        assert_eq!(octonion_plane_count(&cd), 8);
    }

    #[test]
    fn alternative_twist_term_counts_are_1080_plus_96k() {
        let lines = pg32_lines();
        let table = CdMultTable::generate(STAPLE_DIM);
        let cd = cd_twist(&table);
        let cd_n = SparseCubicTensor::from_twist(&cd).term_count();
        assert_eq!(cd_n, 1848);
        assert_eq!((cd_n - 1080) % 96, 0);
        assert_eq!((cd_n - 1080) / 96, 8);

        let mut rng = ChaCha8Rng::seed_from_u64(42);
        for _ in 0..128 {
            let sigma = random_alternative_twist(&lines, &mut rng);
            let n = SparseCubicTensor::from_twist(&sigma).term_count();
            assert_eq!(n % 24, 0);
            assert!((1080..=1656).contains(&n) || n == 1848);
            assert_eq!((n - 1080) % 96, 0, "term count {n} is not 1080 + 96 k");
        }
    }

    #[test]
    fn hamming1_term_drop_tracks_octonion_incidence() {
        let lines = pg32_lines();
        let table = CdMultTable::generate(STAPLE_DIM);
        let cd = cd_twist(&table);
        let cd_signs = extract_line_orientations(&cd, &lines);
        let mut drop_by_inc = [Vec::<usize>::new(), Vec::new(), Vec::new(), Vec::new()];
        let mut inc3_points = std::collections::BTreeSet::new();
        let mut inc3_lines = 0usize;
        for (k, &line) in lines.iter().enumerate() {
            let inc = line_octonion_incidence(&cd, line);
            let mut signs = cd_signs;
            signs[k] = -signs[k];
            let n = SparseCubicTensor::from_twist(&twist_from_line_orientations(&lines, &signs))
                .term_count();
            let drop = 1848 - n;
            drop_by_inc[inc].push(drop);
            if inc == 3 {
                inc3_lines += 1;
                inc3_points.insert(line.0);
                inc3_points.insert(line.1);
                inc3_points.insert(line.2);
            }
        }
        assert_eq!(inc3_lines, 7);
        assert_eq!(inc3_points.len(), 15);
        let inc3: Vec<(usize, usize, usize)> = lines
            .iter()
            .copied()
            .filter(|line| line_octonion_incidence(&cd, *line) == 3)
            .collect();
        let mut common: Vec<usize> = vec![inc3[0].0, inc3[0].1, inc3[0].2];
        for &(a, b, c) in &inc3 {
            common.retain(|p| *p == a || *p == b || *p == c);
        }
        assert_eq!(common, vec![8], "288-drop lines are the pencil through e_8");
        assert_eq!(8 / 4, 2, "e_8 is lag 2 in the staple packing");
        assert_eq!(8 % 4, 0, "e_8 is channel 0 (Bx) in the staple packing");
        for (inc, drops) in drop_by_inc.iter().enumerate() {
            if drops.is_empty() {
                continue;
            }
            let lo = *drops.iter().min().unwrap();
            let hi = *drops.iter().max().unwrap();
            assert_eq!(
                lo, hi,
                "Hamming-1 drop is not constant on octonion-incidence {inc}: {drops:?}"
            );
        }
        assert!(
            !drop_by_inc[0].is_empty() || !drop_by_inc[1].is_empty(),
            "expected some lines off the octonion planes"
        );
    }

    #[test]
    fn reconstructed_cd_has_1848_terms_random_alternative_twists_do_not() {
        let lines = pg32_lines();
        let table = CdMultTable::generate(STAPLE_DIM);
        let cd = cd_twist(&table);
        let reconstructed =
            twist_from_line_orientations(&lines, &extract_line_orientations(&cd, &lines));
        let cd_tensor = SparseCubicTensor::from_twist(&reconstructed);
        assert_eq!(cd_tensor.term_count(), 1848);
        let (cd_pos, cd_neg) = cd_tensor.sign_counts();
        assert_eq!((cd_pos, cd_neg), (924, 924));

        let mut rng = ChaCha8Rng::seed_from_u64(42);
        let mut max_terms = 0;
        for _ in 0..64 {
            let sigma = random_alternative_twist(&lines, &mut rng);
            let tensor = SparseCubicTensor::from_twist(&sigma);
            let (pos, neg) = tensor.sign_counts();
            assert_eq!(pos, neg, "35-line twists keep sign balance");
            assert!(tensor.term_count() < 1848);
            max_terms = max_terms.max(tensor.term_count());
        }
        assert!(max_terms >= 1080);
    }

    #[test]
    fn cd_1848_term_orientation_is_isolated_at_hamming_one() {
        let lines = pg32_lines();
        let table = CdMultTable::generate(STAPLE_DIM);
        let cd_signs = extract_line_orientations(&cd_twist(&table), &lines);
        let cd_terms =
            SparseCubicTensor::from_twist(&twist_from_line_orientations(&lines, &cd_signs))
                .term_count();
        assert_eq!(cd_terms, 1848);

        let mut hamming1_max = 0usize;
        let mut hamming1_at_1848 = 0usize;
        for k in 0..PG32_LINE_COUNT {
            let mut signs = cd_signs;
            signs[k] = -signs[k];
            let n = SparseCubicTensor::from_twist(&twist_from_line_orientations(&lines, &signs))
                .term_count();
            hamming1_max = hamming1_max.max(n);
            if n == 1848 {
                hamming1_at_1848 += 1;
            }
        }
        assert_eq!(
            hamming1_at_1848, 0,
            "a Hamming-1 neighbor of the CD orientation has 1848 terms"
        );
        assert!(
            hamming1_max < 1848,
            "Hamming-1 neighbor term-count max is {hamming1_max}"
        );

        let mut hamming2_at_1848 = 0usize;
        for a in 0..PG32_LINE_COUNT {
            for b in (a + 1)..PG32_LINE_COUNT {
                let mut signs = cd_signs;
                signs[a] = -signs[a];
                signs[b] = -signs[b];
                let n =
                    SparseCubicTensor::from_twist(&twist_from_line_orientations(&lines, &signs))
                        .term_count();
                if n == 1848 {
                    hamming2_at_1848 += 1;
                }
            }
        }
        assert_eq!(
            hamming2_at_1848, 0,
            "a Hamming-2 neighbor of the CD orientation has 1848 terms"
        );
    }

    #[test]
    fn ensemble_interval_position_splits_on_the_fences() {
        assert_eq!(
            ensemble_interval_position(0.8274, 0.8280, 0.8373),
            EnsembleIntervalPosition::Below
        );
        assert_eq!(
            ensemble_interval_position(0.8300, 0.8280, 0.8373),
            EnsembleIntervalPosition::Inside
        );
        assert_eq!(
            ensemble_interval_position(0.8400, 0.8280, 0.8373),
            EnsembleIntervalPosition::Above
        );
        assert_eq!(
            ensemble_interval_position(0.8280, 0.8280, 0.8373),
            EnsembleIntervalPosition::Inside
        );
    }

    fn probe_triples() -> [[[f64; STAPLE_DIM]; 3]; 2] {
        let vector = |shift: usize| -> [f64; STAPLE_DIM] {
            std::array::from_fn(|n| {
                (0.37 * (n * n + 3 * shift * n + shift + 1) as f64).sin() + 0.1 * shift as f64
            })
        };
        [
            [vector(1), vector(2), vector(3)],
            [vector(4), vector(5), vector(6)],
        ]
    }

    #[test]
    fn enumerated_members_reproduce_every_relabeling_of_the_family() {
        let table = CdMultTable::generate(STAPLE_DIM);
        let canonical = SparseCubicTensor::from_associator(&table);
        let probes = probe_triples();
        let orders = lag_orders();
        let classes = channel_classes();
        assert_eq!(classes.len(), CHANNEL_CLASS_COUNT);
        let member_scores: Vec<Vec<Vec<f64>>> = (0..LAG_ORDER_COUNT)
            .map(|lag| {
                (0..CHANNEL_CLASS_COUNT)
                    .map(|class| {
                        let member = canonical.relabeled_enumerated(lag, class).unwrap();
                        probes
                            .iter()
                            .map(|[a, b, c]| member.normalized_score(a, b, c))
                            .collect()
                    })
                    .collect()
            })
            .collect();
        let keys: std::collections::BTreeSet<String> = member_scores
            .iter()
            .flatten()
            .map(|scores| {
                scores
                    .iter()
                    .map(|score| format!("{score:.9e}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect();
        assert_eq!(keys.len(), 192);
        let mut partner: [Option<usize>; CHANNEL_CLASS_COUNT] = [None; CHANNEL_CLASS_COUNT];
        let mut checked = 0;
        for (lag, lags) in orders.iter().enumerate() {
            for (class, channel_orders) in classes.iter().enumerate() {
                for channels in channel_orders {
                    for mask in 0..16_u8 {
                        let signs: [i8; 4] =
                            std::array::from_fn(|bit| if (mask >> bit) & 1 == 1 { -1 } else { 1 });
                        let (target, sign) = relabeling(lags, channels, &signs);
                        let apply = |v: &[f64; STAPLE_DIM]| {
                            let mut out = [0.0_f64; STAPLE_DIM];
                            for ((&to, &s), &value) in target.iter().zip(&sign).zip(v) {
                                out[to] = f64::from(s) * value;
                            }
                            out
                        };
                        let direct: Vec<f64> = probes
                            .iter()
                            .map(|[a, b, c]| {
                                canonical.normalized_score(&apply(a), &apply(b), &apply(c))
                            })
                            .collect();
                        let matching: Vec<usize> = (0..CHANNEL_CLASS_COUNT)
                            .filter(|&other| {
                                direct
                                    .iter()
                                    .zip(&member_scores[lag][other])
                                    .all(|(d, m)| (d - m).abs() <= 1e-12 * d.abs().max(1.0))
                            })
                            .collect();
                        assert_eq!(
                            matching.len(),
                            1,
                            "lags {lags:?} channels {channels:?} mask {mask}: members {matching:?}"
                        );
                        if mask.count_ones() % 2 == 0 {
                            assert_eq!(
                                matching[0], class,
                                "lags {lags:?} channels {channels:?} mask {mask}"
                            );
                        } else {
                            assert_ne!(matching[0], class, "lags {lags:?} channels {channels:?}");
                            assert_eq!(*partner[class].get_or_insert(matching[0]), matching[0]);
                        }
                        checked += 1;
                    }
                }
            }
        }
        assert_eq!(checked, 24 * 24 * 16);
        for (class, entry) in partner.iter().enumerate() {
            let other = entry.expect("an odd sign mask moves every class");
            assert_eq!(
                partner[other],
                Some(class),
                "class {class} pairs with {other}"
            );
        }
    }

    #[test]
    fn enumerated_member_zero_is_the_canonical_tensor_and_indices_are_checked() {
        let table = CdMultTable::generate(STAPLE_DIM);
        let canonical = SparseCubicTensor::from_associator(&table);
        let as_map = |tensor: &SparseCubicTensor| {
            tensor
                .terms()
                .iter()
                .map(|&(i, j, k, c)| ((i, j, k), c))
                .collect::<std::collections::BTreeMap<_, _>>()
        };
        let member = canonical.relabeled_enumerated(0, 0).unwrap();
        assert_eq!(lag_orders()[0], [0, 1, 2, 3]);
        assert_eq!(channel_class_representatives()[0], [0, 1, 2, 3]);
        assert_eq!(as_map(&member), as_map(&canonical));
        assert_eq!(member.term_count(), 1848);
        assert!(canonical.relabeled_enumerated(LAG_ORDER_COUNT, 0).is_err());
        assert!(
            canonical
                .relabeled_enumerated(0, CHANNEL_CLASS_COUNT)
                .is_err()
        );
        let orders = lag_orders();
        assert_eq!(orders[23], [3, 2, 1, 0]);
        assert!(orders.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn channel_classes_are_cosets_of_the_quaternion_rotations() {
        let table = CdMultTable::generate(STAPLE_DIM);
        let canonical = SparseCubicTensor::from_associator(&table);
        let subgroup = [[0, 1, 2, 3], [0, 2, 3, 1], [0, 3, 1, 2]];
        let classes = channel_classes();
        assert_eq!(classes[0], subgroup.to_vec());
        let terms_of = |channels: &[usize; 4]| {
            let (target, sign) = relabeling(&[0, 1, 2, 3], channels, &[1; 4]);
            canonical.relabeled_by(&target, &sign).terms
        };
        for h in &subgroup {
            assert_eq!(terms_of(h), canonical.terms, "{h:?} moves a term");
        }
        let mut seen = std::collections::BTreeSet::new();
        for class in classes {
            assert_eq!(class.len(), 3);
            let representative = class[0];
            for h in &subgroup {
                let member: [usize; 4] = std::array::from_fn(|n| h[representative[n]]);
                assert!(
                    class.contains(&member),
                    "{member:?} missing from the class of {representative:?}"
                );
            }
            let terms = terms_of(&representative);
            assert!(class.iter().all(|member| terms_of(member) == terms));
            assert!(seen.insert(terms), "two classes hold one tensor");
        }
        assert_eq!(seen.len(), CHANNEL_CLASS_COUNT);
        let outside = permutations_of_four()
            .into_iter()
            .filter(|p| !subgroup.contains(p));
        for channels in outside {
            assert_ne!(
                terms_of(&channels),
                canonical.terms,
                "{channels:?} acts trivially"
            );
        }
    }

    #[test]
    fn unsampled_lag_orders_are_absent_from_the_sampled_seeds() {
        let sampled: std::collections::BTreeSet<[usize; 4]> = (1000..=1018_u64)
            .map(|seed| {
                let (target, _) = staple_relabeling(seed);
                std::array::from_fn(|block| target[4 * block] / 4)
            })
            .collect();
        let unsampled: std::collections::BTreeSet<[usize; 4]> =
            UNSAMPLED_LAG_ORDERS.iter().copied().collect();
        assert_eq!(unsampled.len(), 9);
        assert!(
            sampled.is_disjoint(&unsampled),
            "sampled orders {sampled:?}"
        );
        for order in lag_orders() {
            if !unsampled.contains(&order) {
                assert!(
                    sampled.contains(&order) || order == [0, 1, 2, 3],
                    "{order:?} is neither sampled nor the identity; sampled {sampled:?}"
                );
            }
        }
    }

    fn contraction(
        tensor: &SparseCubicTensor,
        a: &[f64; STAPLE_DIM],
        b: &[f64; STAPLE_DIM],
        c: &[f64; STAPLE_DIM],
    ) -> [f64; STAPLE_DIM] {
        let mut out = [0.0_f64; STAPLE_DIM];
        for &(i, j, k, coefficient) in tensor.terms() {
            let (i, j, k) = (usize::from(i), usize::from(j), usize::from(k));
            out[i ^ j ^ k] += f64::from(coefficient) * a[i] * b[j] * c[k];
        }
        out
    }

    /// Norm of the even part in the ramp amplitude of the unnormalized cubic on the three
    /// staples of the window B(t) = field + amplitude t ramp, t = 0..5, divided by
    /// amplitude squared. The magnitude channel bends at second order in the amplitude,
    /// which puts a third-order term of odd parity in the amplitude into the one-sided response.
    fn trend_response(
        tensor: &SparseCubicTensor,
        field: [f64; 3],
        ramp: [f64; 3],
        amplitude: f64,
    ) -> f64 {
        let contract = |direction: f64| {
            let rows: Vec<[f64; 3]> = (0..6_u8)
                .map(|t| {
                    std::array::from_fn(|axis| {
                        field[axis] + direction * amplitude * f64::from(t) * ramp[axis]
                    })
                })
                .collect();
            let staples = staple_embedding(&rows);
            contraction(tensor, &staples[0], &staples[1], &staples[2])
        };
        let (up, down) = (contract(1.0), contract(-1.0));
        let squares: f64 = up
            .iter()
            .zip(&down)
            .map(|(u, d)| (0.5 * (u + d)).powi(2))
            .sum();
        squares.sqrt() / (amplitude * amplitude)
    }

    #[test]
    fn trend_response_is_set_by_the_parity_of_the_inverse_lag_order() {
        let table = CdMultTable::generate(STAPLE_DIM);
        let canonical = SparseCubicTensor::from_associator(&table);
        assert_ne!(
            lag_parity(&[0, 3, 1, 2]).abs(),
            trend_parity(&[0, 3, 1, 2]).abs()
        );
        let orders = lag_orders();
        let (amplitude, half) = (2e-4, 1e-4);
        let fields = [
            ([1.3, -0.7, 0.9], [0.4, 0.9, -0.6]),
            ([-0.8, 1.1, 2.0], [1.0, -0.5, 0.3]),
        ];
        for (field, ramp) in fields {
            let response = |lag: usize, class: usize, step: f64| {
                let tensor = canonical.relabeled_enumerated(lag, class).unwrap();
                trend_response(&tensor, field, ramp, step)
            };
            let full: Vec<f64> = (0..LAG_ORDER_COUNT)
                .map(|lag| response(lag, 0, amplitude))
                .collect();
            let largest = full.iter().copied().fold(0.0, f64::max);
            assert!(largest > 1.0, "largest scaled response {largest}");
            let mut census = [0_usize; 3];
            for (lag, order) in orders.iter().enumerate() {
                let value = full[lag];
                let converged = response(lag, 0, half);
                assert!(
                    (value - converged).abs() <= 1e-5 * largest,
                    "order {order:?}: {value} at {amplitude}, {converged} at {half}"
                );
                match trend_parity(order).abs() {
                    0 => {
                        assert!(
                            value < 1e-6 * largest,
                            "order {order:?}: {value} of {largest}"
                        );
                        census[0] += 1;
                    }
                    2 => {
                        assert!(
                            (value / largest - 0.5).abs() < 1e-3,
                            "order {order:?}: {value} of {largest}"
                        );
                        census[1] += 1;
                    }
                    4 => {
                        assert!(
                            (value / largest - 1.0).abs() < 1e-3,
                            "order {order:?}: {value} of {largest}"
                        );
                        census[2] += 1;
                    }
                    other => panic!("order {order:?} has parity {other}"),
                }
            }
            assert_eq!(census, [8, 8, 8]);
            for class in 0..CHANNEL_CLASS_COUNT {
                let in_class: Vec<f64> = (0..LAG_ORDER_COUNT)
                    .map(|lag| response(lag, class, amplitude))
                    .collect();
                let top = in_class.iter().copied().fold(0.0, f64::max);
                assert!(top > 1.0, "class {class}: largest scaled response {top}");
                for (order, &value) in orders.iter().zip(&in_class) {
                    let parity = trend_parity(order).abs();
                    let label = format!("class {class} order {order:?}: {value} of {top}");
                    if parity == 0 {
                        assert!(value < 1e-6 * top, "{label}");
                    } else {
                        assert!(
                            (value / top - f64::from(parity) / 4.0).abs() < 1e-3,
                            "{label}"
                        );
                    }
                }
            }
        }
    }

    fn product(table: &CdMultTable, x: &[i64], y: &[i64]) -> Vec<i64> {
        let mut out = vec![0_i64; table.dim];
        for (i, &xi) in x.iter().enumerate().filter(|&(_, &v)| v != 0) {
            for (j, &yj) in y.iter().enumerate().filter(|&(_, &v)| v != 0) {
                let (sign, k) = table.multiply_basis(i, j);
                out[k] += xi * yj * i64::from(sign);
            }
        }
        out
    }

    fn bracket(table: &CdMultTable, x: &[i64], y: &[i64], z: &[i64]) -> Vec<i64> {
        let left = product(table, &product(table, x, y), z);
        let right = product(table, x, &product(table, y, z));
        left.iter().zip(&right).map(|(l, r)| l - r).collect()
    }

    fn sum_of(terms: &[Vec<i64>]) -> Vec<i64> {
        (0..terms[0].len())
            .map(|n| terms.iter().map(|term| term[n]).sum())
            .collect()
    }

    fn is_zero(vector: &[i64]) -> bool {
        vector.iter().all(|&entry| entry == 0)
    }

    /// The element with coordinate 4 l + a equal to profile[l] quaternion[a].
    fn profile_times(profile: &[i64], quaternion: &[i64; 4]) -> Vec<i64> {
        profile
            .iter()
            .flat_map(|&p| quaternion.iter().map(move |&q| p * q))
            .collect()
    }

    fn quaternion_unit(a: usize) -> [i64; 4] {
        std::array::from_fn(|n| i64::from(n == a))
    }

    #[test]
    fn walsh_profiles_of_weight_two_break_the_symmetrized_bracket_identity() {
        for n in 4..=6_u32 {
            let table = CdMultTable::generate(1 << n);
            let lags = 1_usize << (n - 2);
            let ones = vec![1_i64; lags];
            let mut unsymmetrized_nonzero = false;
            for m in 0..lags {
                let walsh: Vec<i64> = (0..lags)
                    .map(|l| if (m & l).count_ones() % 2 == 0 { 1 } else { -1 })
                    .collect();
                let mut nonzero = false;
                for a in 0..4 {
                    for b in 0..4 {
                        for c in 0..4 {
                            let one = |index| profile_times(&ones, &quaternion_unit(index));
                            let character = |index| profile_times(&walsh, &quaternion_unit(index));
                            let first = bracket(&table, &one(a), &character(b), &one(c));
                            let second = bracket(&table, &character(b), &one(a), &one(c));
                            let third = bracket(&table, &one(a), &character(c), &one(b));
                            let fourth = bracket(&table, &character(c), &one(a), &one(b));
                            let pair = sum_of(&[first.clone(), second.clone()]);
                            let total = sum_of(&[first, second, third, fourth]);
                            nonzero |= !is_zero(&total);
                            if m.count_ones() <= 1 {
                                assert!(
                                    is_zero(&total),
                                    "n {n} m {m} (a, b, c) = ({a}, {b}, {c}) has a nonzero sum"
                                );
                                unsymmetrized_nonzero |= !is_zero(&pair);
                            }
                        }
                    }
                }
                if m.count_ones() >= 2 {
                    assert!(nonzero, "n {n} m {m}: the symmetrized sum vanishes");
                }
            }
            assert!(
                unsymmetrized_nonzero,
                "n {n}: the first two brackets vanish alone"
            );
        }
    }

    /// The staple of four consecutive samples: coordinate 4 l + a holds channel a of sample
    /// start + l.
    fn window_staple(signal: &[[i64; 4]], start: usize) -> Vec<i64> {
        (0..4).flat_map(|lag| signal[start + lag]).collect()
    }

    #[test]
    fn alternating_signals_separate_the_associator_from_the_parity_stencil() {
        let table = CdMultTable::generate(16);
        let (x, w, c) = ([2_i64, -3, 5, 7], [3_i64, 5, -2, 4], [1_i64, 4, -6, 2]);
        let signal = |slope: i64, alternation: &[i64; 4]| -> Vec<[i64; 4]> {
            (0..6_i64)
                .map(|t| {
                    let sign = if t % 2 == 0 { 1 } else { -1 };
                    std::array::from_fn(|a| x[a] + slope * t * w[a] + sign * alternation[a])
                })
                .collect()
        };
        let bracket_of = |rows: &[[i64; 4]]| {
            let [first, second, third] = [0, 1, 2].map(|start| window_staple(rows, start));
            bracket(&table, &first, &second, &third)
        };
        let parity_stencil_vanishes = |rows: &[[i64; 4]]| {
            (0..3).all(|k| {
                (0..4).all(|a| rows[k][a] - rows[k + 1][a] - rows[k + 2][a] + rows[k + 3][a] == 0)
            })
        };
        let steady = signal(0, &c);
        let trending = signal(1, &c);
        let parallel = signal(1, &w);
        for rows in [&steady, &trending, &parallel] {
            assert!(parity_stencil_vanishes(rows));
        }
        assert!(is_zero(&bracket_of(&steady)));
        assert!(!is_zero(&bracket_of(&trending)));
        assert!(!is_zero(&bracket_of(&parallel)));
        // A field along the direction (3, 4, 0) with its magnitude as the fourth channel, the
        // constraint of the measured staples.
        let radial = |slope: i64| -> Vec<[i64; 4]> {
            (0..6_i64)
                .map(|t| {
                    let value = 10 + slope * t + if t % 2 == 0 { 1 } else { -1 };
                    [3 * value, 4 * value, 0, 5 * value]
                })
                .collect()
        };
        let (radial_trending, radial_steady) = (radial(1), radial(0));
        assert!(parity_stencil_vanishes(&radial_trending));
        assert!(parity_stencil_vanishes(&radial_steady));
        assert!(!is_zero(&bracket_of(&radial_trending)));
        assert!(is_zero(&bracket_of(&radial_steady)));
        // The bracket is not nonzero on every trend with an alternation: a signal in channel 0
        // alone stays in the associative span of e_0, e_4, e_8, e_12. The same signal in any
        // other channel has a nonzero bracket.
        for channel in 0..4 {
            let single_channel: Vec<[i64; 4]> = (0..6_i64)
                .map(|t| {
                    let mut row = [0_i64; 4];
                    row[channel] = 2 + 3 * t + if t % 2 == 0 { 5 } else { -5 };
                    row
                })
                .collect();
            assert!(parity_stencil_vanishes(&single_channel));
            assert_eq!(
                is_zero(&bracket_of(&single_channel)),
                channel == 0,
                "channel {channel}"
            );
        }
    }

    #[test]
    fn consecutive_staples_of_a_linear_signal_have_vanishing_brackets() {
        // Proved at all levels by Tower.affineTrend in gororoba-math,
        // f1e7357506a821e62e004369df917f7ce2d4633a, SHA-256
        // 883d3a756b100466201ab3638b46c8e11b92730e6af98f54bc53ec3495ffcdc5.
        let (x, w) = ([2_i64, -3, 5, 7], [3_i64, 5, -2, 4]);
        for n in 4..=6_u32 {
            let table = CdMultTable::generate(1 << n);
            let lags = 1_usize << (n - 2);
            let ones = vec![1_i64; lags];
            let sigma = profile_times(&ones, &w);
            let steady = profile_times(&ones, &x);
            let ramp: Vec<i64> = (0..lags as i64).collect();
            let affine: Vec<i64> = (0..lags)
                .map(|l| {
                    3 + 2 * (l & 1) as i64 - 5 * ((l >> 1) & 1) as i64 + 4 * ((l >> 2) & 1) as i64
                })
                .collect();
            for profile in [&ramp, &affine] {
                let staple: Vec<i64> = steady
                    .iter()
                    .zip(profile_times(profile, &w))
                    .map(|(s, d)| s + d)
                    .collect();
                for [first, second, third] in [
                    [&staple, &staple, &sigma],
                    [&staple, &sigma, &sigma],
                    [&sigma, &staple, &staple],
                    [&sigma, &sigma, &staple],
                ] {
                    assert!(is_zero(&bracket(&table, first, second, third)), "n {n}");
                }
                let next: Vec<i64> = staple.iter().zip(&sigma).map(|(s, d)| s + d).collect();
                let last: Vec<i64> = staple.iter().zip(&sigma).map(|(s, d)| s + 2 * d).collect();
                assert!(is_zero(&bracket(&table, &staple, &next, &last)), "n {n}");
            }
            let quadratic: Vec<i64> = (0..lags as i64).map(|l| l * l).collect();
            let bent: Vec<i64> = steady
                .iter()
                .zip(profile_times(&quadratic, &w))
                .map(|(s, d)| s + d)
                .collect();
            assert!(!is_zero(&bracket(&table, &bent, &bent, &sigma)), "n {n}");
        }
    }
}
