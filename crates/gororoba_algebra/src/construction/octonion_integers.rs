// SPDX-License-Identifier: GPL-2.0-or-later
//! Exact Coxeter-Dickson integral octonions and Wilson's octonionic Leech lattice.
//!
//! Coordinates are stored as doubled integers `c : [i32; 8]` representing
//! `sum_i (c_i / 2) e_i` under the `cd_kernel` octonion multiplication table
//! (`cd_basis_mul_sign_iter(8, p, q)`). The squared octonion norm is
//! `N(x) = (sum_i c_i^2) / 4`, and the trace is `Tr(x) = 2 Re(x) = c_0`.
//!
//! Kirmse's 240 units (16 signed basis vectors plus 224 half-integer vectors
//! supported on the seven quaternionic Fano quads `{0, a, b, c}` and their
//! complements) fail multiplicative closure on 43,008 of 57,600 ordered pairs.
//! Swapping index `0` with any imaginary index `m` in `1..=7` produces the
//! seven maximal Coxeter-Dickson orders `O_Z`, each closed over all 57,600
//! unit products with integral trace and norm.
//!
//! Over a Coxeter order `O_Z` and norm-2 element `s` of odd trace `-1`,
//! Wilson's octonionic Leech lattice is
//! `Lambda_24 = { (x, y, z) in O_Z^3 : x + y + z in s O_Z, x = y = z (mod s_bar O_Z) }`
//! whose minimal norm-4 shell splits as `720 + 11,520 + 184,320 = 196,560`.
//!
//! # References
//! - Coxeter (1946), "Integral Cayley Numbers", Duke Math. J. 13, 561-578
//! - Conway & Smith (2003), "On Quaternions and Octonions", Ch. 9
//! - Wilson (2009), "Octonions and the Leech lattice", J. Algebra 322, 2186-2190

use cd_kernel::cayley_dickson::cd_basis_mul_sign_iter;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Add, Neg, Sub};

/// Octonion stored as doubled integer coordinates `c_i` representing `c_i / 2`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HalfIntOctonion(pub [i32; 8]);

impl HalfIntOctonion {
    /// Zero octonion.
    pub const fn zero() -> Self {
        Self([0; 8])
    }

    /// Construct from doubled coordinates.
    pub const fn from_doubled(coords: [i32; 8]) -> Self {
        Self(coords)
    }

    /// Octonion conjugate `(c_0, -c_1, ..., -c_7) / 2`.
    pub const fn conj(self) -> Self {
        Self([
            self.0[0], -self.0[1], -self.0[2], -self.0[3], -self.0[4], -self.0[5], -self.0[6],
            -self.0[7],
        ])
    }

    /// Trace `Tr(x) = 2 Re(x) = c_0` (always integral for doubled half-integers).
    pub const fn trace(self) -> i32 {
        self.0[0]
    }

    /// Quadrupled squared norm `4 * N(x) = sum_i c_i^2`, accumulated in `i128` so all eight
    /// `i32` coordinates (including `i32::MIN`) never overflow (`8 * 2^62 = 2^65 << i128::MAX`).
    pub fn norm_quadrupled(self) -> i128 {
        self.0.iter().map(|&c| i128::from(c) * i128::from(c)).sum()
    }

    /// Raw product scaled by 4 (the un-divided numerator of `(a / 2) * (b / 2)`), accumulated in
    /// `i128` so all eight `i32` coordinates (including `i32::MIN`) never overflow.
    pub fn mul_quadrupled(self, other: Self) -> [i128; 8] {
        let mut out = [0i128; 8];
        for p in 0..8 {
            let ap = i128::from(self.0[p]);
            if ap == 0 {
                continue;
            }
            for q in 0..8 {
                let bq = i128::from(other.0[q]);
                if bq == 0 {
                    continue;
                }
                let s = i128::from(cd_basis_mul_sign_iter(8, p, q));
                out[p ^ q] += s * ap * bq;
            }
        }
        out
    }

    /// Exact product as a `HalfIntOctonion` (returns `None` if any doubled coordinate is
    /// non-integral or exceeds the `i32` coordinate range).
    pub fn mul_half_int(self, other: Self) -> Option<Self> {
        let raw = self.mul_quadrupled(other);
        let mut out = [0i32; 8];
        for (o, &r) in out.iter_mut().zip(raw.iter()) {
            if r % 2 != 0 {
                return None;
            }
            *o = i32::try_from(r / 2).ok()?;
        }
        Some(Self(out))
    }

    /// Convert to floating-point octonion coordinates `c_i / 2.0`.
    pub fn to_f64_octonion(self) -> [f64; 8] {
        std::array::from_fn(|i| f64::from(self.0[i]) * 0.5)
    }
}

impl Add for HalfIntOctonion {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        let mut out = [0i32; 8];
        for (o, (a, b)) in out.iter_mut().zip(self.0.iter().zip(other.0.iter())) {
            *o = a + b;
        }
        Self(out)
    }
}

impl Sub for HalfIntOctonion {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        let mut out = [0i32; 8];
        for (o, (a, b)) in out.iter_mut().zip(self.0.iter().zip(other.0.iter())) {
            *o = a - b;
        }
        Self(out)
    }
}

impl Neg for HalfIntOctonion {
    type Output = Self;

    fn neg(self) -> Self {
        let mut out = [0i32; 8];
        for (o, a) in out.iter_mut().zip(self.0.iter()) {
            *o = -a;
        }
        Self(out)
    }
}

/// The seven Fano triples `(a, b, c)` of `cd_kernel`'s octonion table (`e_a * e_b = +e_c`).
pub fn cd_kernel_fano_triples() -> Vec<(usize, usize, usize)> {
    let mut triples = Vec::with_capacity(7);
    for a in 1..8usize {
        for b in (a + 1)..8usize {
            let c = a ^ b;
            if c > b {
                if cd_basis_mul_sign_iter(8, a, b) == 1 {
                    triples.push((a, b, c));
                } else {
                    triples.push((b, a, c));
                }
            }
        }
    }
    triples
}

/// The 14 four-element support masks of Kirmse's set: seven quaternionic quads `{0, a, b, c}`
/// and their seven complements in `0..8`.
fn kirmse_quad_masks() -> Vec<u8> {
    let mut masks = BTreeSet::new();
    for (a, b, c) in cd_kernel_fano_triples() {
        let q = (1u8 << 0) | (1u8 << a) | (1u8 << b) | (1u8 << c);
        masks.insert(q);
        masks.insert(0xFFu8 ^ q);
    }
    masks.into_iter().collect()
}

/// Apply the transposition `(0, swap_index)` to an 8-bit support mask.
fn swap_zero_mask(mask: u8, swap_index: usize) -> u8 {
    let mut out = 0u8;
    for i in 0..8usize {
        if (mask >> i) & 1 == 1 {
            let mapped = if i == 0 {
                swap_index
            } else if i == swap_index {
                0
            } else {
                i
            };
            out |= 1u8 << mapped;
        }
    }
    out
}

/// Build 240 unit half-integer octonions from 14 weight-4 support masks.
fn build_units_from_masks(masks: &[u8]) -> Vec<HalfIntOctonion> {
    let mut units = BTreeSet::new();
    for i in 0..8usize {
        for s in [-2i32, 2i32] {
            let mut c = [0i32; 8];
            c[i] = s;
            units.insert(HalfIntOctonion(c));
        }
    }
    for &mask in masks {
        let idxs: Vec<usize> = (0..8).filter(|&i| (mask >> i) & 1 == 1).collect();
        for sign_bits in 0..16u8 {
            let mut c = [0i32; 8];
            for (bit, &idx) in idxs.iter().enumerate() {
                c[idx] = if (sign_bits >> bit) & 1 == 1 { -1 } else { 1 };
            }
            units.insert(HalfIntOctonion(c));
        }
    }
    units.into_iter().collect()
}

/// Generate the 240 Kirmse units (which fail multiplicative closure).
pub fn generate_kirmse_units() -> Vec<HalfIntOctonion> {
    build_units_from_masks(&kirmse_quad_masks())
}

/// The 16-word `[8, 4, 4]` extended Hamming parity code defining the maximal Coxeter-Dickson
/// order obtained by swapping index `0` with `swap_index` (`1..=7`).
///
/// # Panics
/// Panics if `swap_index` is outside `1..=7`.
pub fn coxeter_hamming_code(swap_index: usize) -> [u8; 16] {
    assert!((1..=7).contains(&swap_index), "swap_index must be in 1..=7");
    let mut code = BTreeSet::new();
    code.insert(0x00u8);
    code.insert(0xFFu8);
    for mask in kirmse_quad_masks() {
        code.insert(swap_zero_mask(mask, swap_index));
    }
    let vec: Vec<u8> = code.into_iter().collect();
    vec.try_into().expect("extended Hamming code has 16 words")
}

/// Generate the 240 units of one of the seven maximal Coxeter-Dickson octonion integer orders
/// (`swap_index` in `1..=7`).
///
/// # Panics
/// Panics if `swap_index` is outside `1..=7`.
pub fn generate_coxeter_units(swap_index: usize) -> Vec<HalfIntOctonion> {
    assert!((1..=7).contains(&swap_index), "swap_index must be in 1..=7");
    let masks: Vec<u8> = kirmse_quad_masks()
        .into_iter()
        .map(|m| swap_zero_mask(m, swap_index))
        .collect();
    build_units_from_masks(&masks)
}

/// Count ordered pairs `(u, v)` in `units` whose product fails to lie in `units`, returning
/// `(failure_count, first_failing_pair)`.
pub fn count_unit_closure_failures(
    units: &[HalfIntOctonion],
) -> (usize, Option<(HalfIntOctonion, HalfIntOctonion)>) {
    let set: BTreeSet<HalfIntOctonion> = units.iter().copied().collect();
    let mut failures = 0usize;
    let mut witness = None;
    for &u in units {
        for &v in units {
            let ok = u.mul_half_int(v).is_some_and(|p| set.contains(&p));
            if !ok {
                failures += 1;
                if witness.is_none() {
                    witness = Some((u, v));
                }
            }
        }
    }
    (failures, witness)
}

/// Test whether a doubled-coordinate octonion belongs to the Coxeter-Dickson order
/// `O_Z = { w in Z^8 : (w mod 2) in H_8 }`.
pub fn is_in_coxeter_order(w: HalfIntOctonion, code: &[u8; 16]) -> bool {
    let mut parity = 0u8;
    for (i, &c) in w.0.iter().enumerate() {
        if (c & 1) != 0 {
            parity |= 1u8 << i;
        }
    }
    code.contains(&parity)
}

/// Test whether `w` lies in the right ideal `generator_bar * O_Z` for a norm-2 generator
/// (`generator * generator_bar = 2`): equivalently `generator * w in 2 * O_Z`, i.e.,
/// `mul_quadrupled(generator, w)` is divisible by 4 and its quotient lies in `O_Z`.
fn is_in_complement_ideal(generator: HalfIntOctonion, w: HalfIntOctonion, code: &[u8; 16]) -> bool {
    let raw = generator.mul_quadrupled(w);
    let mut q = [0i32; 8];
    for (dst, &r) in q.iter_mut().zip(raw.iter()) {
        if r % 4 != 0 {
            return false;
        }
        let Ok(val) = i32::try_from(r / 4) else {
            return false;
        };
        *dst = val;
    }
    is_in_coxeter_order(HalfIntOctonion(q), code)
}

/// Shell counts `(shape_4_0_0, shape_2_2_0, shape_2_1_1)` for Wilson's octonionic Leech
/// lattice `Lambda_24 subset O_Z^3`, summing to `196,560`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WilsonLeechShellCounts {
    pub shape_4_0_0: usize,
    pub shape_2_2_0: usize,
    pub shape_2_1_1: usize,
}

impl WilsonLeechShellCounts {
    /// Total minimal norm-4 vectors in `Lambda_24`.
    pub const fn total(self) -> usize {
        self.shape_4_0_0 + self.shape_2_2_0 + self.shape_2_1_1
    }
}

/// Enumerate the minimal norm-4 shell of Wilson's octonionic Leech lattice
/// `Lambda_24 = { (x, y, z) in O_Z^3 : x + y + z in s O_Z, x = y = z (mod s_bar O_Z) }`
/// over the maximal Coxeter order with `swap_index` (`1..=7`).
///
/// Uses the exact CRT coset decomposition `O_Z / (s_bar O_Z)` (16 cosets) and `O_Z / (s O_Z)`
/// (16 cosets) over the 240 norm-1 units and 2,160 norm-2 vectors of `O_Z`.
pub fn wilson_octonionic_leech_minimal_shell(swap_index: usize) -> WilsonLeechShellCounts {
    let code = coxeter_hamming_code(swap_index);
    let units = generate_coxeter_units(swap_index);

    // Generate all 2,160 norm-2 vectors of O_Z (norm_quadrupled == 8) as unit sums.
    let mut norm2_set = BTreeSet::new();
    for (i, &u) in units.iter().enumerate() {
        for &v in &units[i..] {
            let w = u.add(v);
            if w.norm_quadrupled() == 8 {
                norm2_set.insert(w);
            }
        }
    }
    let norm2: Vec<HalfIntOctonion> = norm2_set.into_iter().collect();

    // Select a norm-2 generator s with all coordinates +-1 and trace s.0[0] = -1 (so s + s_bar = -1,
    // guaranteeing s O_Z + s_bar O_Z = O_Z and s O_Z cap s_bar O_Z = 2 O_Z).
    let s = norm2
        .iter()
        .copied()
        .find(|w| w.0[0] == -1 && w.0.iter().all(|&c| c.abs() == 1))
        .expect("Coxeter order contains norm-2 elements with trace -1");
    let s_bar = s.conj();

    let mut all = Vec::with_capacity(1 + units.len() + norm2.len());
    all.push(HalfIntOctonion::zero());
    all.extend_from_slice(&units);
    all.extend_from_slice(&norm2);

    let assign_cosets =
        |generator: HalfIntOctonion| -> (Vec<HalfIntOctonion>, BTreeMap<HalfIntOctonion, usize>) {
            let mut reps: Vec<HalfIntOctonion> = Vec::with_capacity(16);
            let mut ids = BTreeMap::new();
            for &w in &all {
                let mut found = None;
                for (idx, &r) in reps.iter().enumerate() {
                    if is_in_complement_ideal(generator, w.sub(r), &code) {
                        found = Some(idx);
                        break;
                    }
                }
                let cid = match found {
                    Some(idx) => idx,
                    None => {
                        let idx = reps.len();
                        reps.push(w);
                        idx
                    }
                };
                ids.insert(w, cid);
            }
            (reps, ids)
        };

    // d in s_bar O_Z <=> s * d in 2 O_Z; d in s O_Z <=> s_bar * d in 2 O_Z.
    let (_reps_sbar, id_sbar) = assign_cosets(s);
    let (reps_s, id_s) = assign_cosets(s_bar);
    let zero_sbar = id_sbar[&HalfIntOctonion::zero()];

    // Shape (4, 0, 0) and permutations: (2u, 0, 0) over 240 units * 3 positions = 720.
    let shape_4_0_0 = 3 * units.len();

    // Shape (2, 2, 0) and permutations: x, y in norm2 cap s_bar O_Z with x + y in s O_Z.
    let n2_in_sbar: Vec<HalfIntOctonion> = norm2
        .iter()
        .copied()
        .filter(|w| id_sbar[w] == zero_sbar)
        .collect();
    let mut pair_220 = 0usize;
    for &x in &n2_in_sbar {
        for &y in &n2_in_sbar {
            if is_in_complement_ideal(s_bar, x.add(y), &code) {
                pair_220 += 1;
            }
        }
    }
    let shape_2_2_0 = 3 * pair_220;

    // Precompute negation-sum table on the 16 cosets of O_Z / (s O_Z).
    let mut neg_sum_s = [[0usize; 16]; 16];
    for (i1, &r1) in reps_s.iter().enumerate() {
        for (i2, &r2) in reps_s.iter().enumerate() {
            let target = r1.add(r2).neg();
            for (i3, &r3) in reps_s.iter().enumerate() {
                if is_in_complement_ideal(s_bar, r3.sub(target), &code) {
                    neg_sum_s[i1][i2] = i3;
                    break;
                }
            }
        }
    }

    let mut n1_by_sbar: BTreeMap<usize, Vec<HalfIntOctonion>> = BTreeMap::new();
    for &u in &units {
        n1_by_sbar.entry(id_sbar[&u]).or_default().push(u);
    }
    let mut n2_counts: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for &w in &norm2 {
        *n2_counts.entry((id_sbar[&w], id_s[&w])).or_insert(0) += 1;
    }

    // Shape (2, 1, 1) and permutations: b, c units in same coset g mod s_bar O_Z,
    // a in norm2 in coset g mod s_bar O_Z with a + b + c in s O_Z.
    let mut triple_211 = 0usize;
    for (&g, ulist) in &n1_by_sbar {
        for &b in ulist {
            let ib = id_s[&b];
            for &c in ulist {
                let need_s = neg_sum_s[ib][id_s[&c]];
                triple_211 += n2_counts.get(&(g, need_s)).copied().unwrap_or(0);
            }
        }
    }
    let shape_2_1_1 = 3 * triple_211;

    WilsonLeechShellCounts {
        shape_4_0_0,
        shape_2_2_0,
        shape_2_1_1,
    }
}

/// Generate the 240 unit octonions of the standard Coxeter-Dickson order (`swap_index = 1`)
/// in `f64` coordinates (exact unit norm and integral trace/norm).
pub fn generate_e8_octonion_units() -> Vec<[f64; 8]> {
    generate_coxeter_units(1)
        .into_iter()
        .map(HalfIntOctonion::to_f64_octonion)
        .collect()
}

/// Deterministically verify that all 240 x 240 = 57,600 ordered products of the Coxeter-Dickson
/// octonion units close inside the 240-element Moufang unit loop.
pub fn verify_e8_unit_loop_closure() -> bool {
    let units = generate_coxeter_units(1);
    units.len() == 240 && count_unit_closure_failures(&units).0 == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "lie")]
    use crate::construction::leech_lattice::theta_series_coefficient;

    #[test]
    fn test_kirmse_fails_multiplicative_closure_with_explicit_witness() {
        let kirmse = generate_kirmse_units();
        assert_eq!(kirmse.len(), 240);
        let (failures, witness) = count_unit_closure_failures(&kirmse);
        assert_eq!(failures, 43_008);
        let (u, v) = witness.expect("Kirmse set has non-closing unit pairs");
        let kirmse_set: BTreeSet<HalfIntOctonion> = kirmse.iter().copied().collect();
        assert!(u.mul_half_int(v).is_none_or(|p| !kirmse_set.contains(&p)));
    }

    #[test]
    fn test_all_seven_coxeter_orders_close_over_all_57600_unit_pairs() {
        for swap_idx in 1..=7 {
            let units = generate_coxeter_units(swap_idx);
            assert_eq!(units.len(), 240, "swap_idx={swap_idx}");
            for &u in &units {
                assert_eq!(u.norm_quadrupled(), 4, "unit norm must be 1");
            }
            let (failures, witness) = count_unit_closure_failures(&units);
            assert_eq!(
                failures, 0,
                "Coxeter order swap(0, {swap_idx}) failed on {witness:?}"
            );
        }
    }

    #[test]
    fn test_wilson_octonionic_leech_minimal_shell_equals_196560() {
        for swap_idx in 1..=7 {
            let counts = wilson_octonionic_leech_minimal_shell(swap_idx);
            assert_eq!(counts.shape_4_0_0, 720, "swap_idx={swap_idx}");
            assert_eq!(counts.shape_2_2_0, 11_520, "swap_idx={swap_idx}");
            assert_eq!(counts.shape_2_1_1, 184_320, "swap_idx={swap_idx}");
            assert_eq!(counts.total(), 196_560, "swap_idx={swap_idx}");
            #[cfg(feature = "lie")]
            assert_eq!(
                theta_series_coefficient(4),
                Some(counts.total() as u64),
                "Wilson octonionic shell must match Leech theta series coefficient at norm^2 = 4"
            );
        }
    }

    #[test]
    fn test_coxeter_non_unit_ring_closure_and_wide_arithmetic_safety() {
        let code = coxeter_hamming_code(1);
        let units = generate_coxeter_units(1);
        // Verify Z-linear combinations of units (non-unit elements of O_Z) remain closed under +, -, *.
        let samples = [
            units[0] + units[17],
            units[31] - units[89] + units[142],
            units[5] + units[5] + units[203],
            units[11] - units[77] + units[199] + units[239],
        ];
        for &a in &samples {
            assert!(is_in_coxeter_order(a, &code));
            assert!(a.norm_quadrupled() > 4);
            for &b in &samples {
                assert!(is_in_coxeter_order(a + b, &code));
                assert!(is_in_coxeter_order(a - b, &code));
                let prod = a.mul_half_int(b).expect("Coxeter order is closed under *");
                assert!(is_in_coxeter_order(prod, &code));
                assert_eq!(
                    4 * prod.norm_quadrupled(),
                    a.norm_quadrupled() * b.norm_quadrupled()
                );
            }
        }
        // Wide-integer norm and multiplication do not overflow across all i32 coordinates,
        // including four i32::MIN entries whose squared sum 4 * 2^62 = 2^64 exceeds i64::MAX.
        let large = HalfIntOctonion([50_000, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(large.norm_quadrupled(), 2_500_000_000i128);
        assert_eq!(large.mul_quadrupled(large)[0], 2_500_000_000i128);
        assert_eq!(
            large.mul_half_int(large),
            Some(HalfIntOctonion([1_250_000_000, 0, 0, 0, 0, 0, 0, 0]))
        );
        let extreme = HalfIntOctonion([0, i32::MIN, i32::MIN, i32::MIN, i32::MIN, 0, 0, 0]);
        let expected_norm = 4i128 * i128::from(i32::MIN) * i128::from(i32::MIN);
        assert_eq!(extreme.norm_quadrupled(), expected_norm);
        assert_eq!(extreme.mul_quadrupled(extreme)[0], -expected_norm);
        assert_eq!(extreme.mul_half_int(extreme), None);
    }

    #[test]
    fn test_e8_octonion_units_count_and_exact_closure() {
        let units = generate_e8_octonion_units();
        assert_eq!(units.len(), 240);
        for u in &units {
            let norm: f64 = u.iter().map(|x| x * x).sum();
            assert!((norm - 1.0).abs() < 1e-12, "not a unit octonion");
        }
        assert!(verify_e8_unit_loop_closure());
    }
}
