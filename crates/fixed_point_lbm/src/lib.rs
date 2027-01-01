//! Fixed-point arithmetic types for Lattice Boltzmann methods.
//!
//! Cross-pollinated from steinmarder CUDA LBM kernels. The key insight:
//! GPU SASS reverse engineering measured IADD3 (integer add) at 0.53 cycles
//! vs FFMA (floating multiply-add) at 4.53 cycles on Ada Lovelace (SM 8.9).
//! By storing LBM distributions as fixed-point integers, momentum accumulation
//! uses the 8.5x faster integer pipeline.
//!
//! Addition and subtraction are exact for representable raw integer sums.
//! Conversion quantizes distributions and can change mass; the demonstration
//! solver performs collision in f32, so storage precision alone does not
//! establish exact mass conservation or GPU throughput.
//!
//! # Types
//!
//! - [`Q16_16`]: 32-bit fixed-point, 16 fractional bits. Same size as f32.
//! - [`Q32_32`]: 64-bit fixed-point, 32 fractional bits. Same size as f64.
//! - [`Q16Lm`]: Adaptive-range Q16.16 (Lloyd-Max principle from TurboQuant).
//!
//! # Example
//!
//! ```
//! use fixed_point_lbm::{Q16_16, Q32_32};
//!
//! let a = Q16_16::from_f32(0.333333);
//! let b = Q16_16::from_f32(0.055556);
//! let sum = a + b;  // Exact integer add, no rounding
//! assert!((sum.to_f32() - 0.388889).abs() < 1e-4);
//!
//! let rho = Q32_32::from_f64(1.0);
//! let f_eq = Q32_32::from_f64(1.0 / 3.0);
//! let check = rho - f_eq;
//! assert!((check.to_f64() - 2.0/3.0).abs() < 1e-9);
//! ```

pub mod solver;

use std::{
    fmt,
    ops::{Add, AddAssign, Neg, Sub, SubAssign},
};

// ============================================================================
// Q16.16: 32-bit fixed-point with 16 fractional bits
// ============================================================================

/// 32-bit fixed-point number with 16 fractional bits.
///
/// Range: [-32768.0, 32767.99998] with resolution 1/65536 ~ 1.5e-5.
/// Arithmetic is exact in range and panics on overflow instead of wrapping.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Q16_16(pub i32);

impl Q16_16 {
    pub const FRAC_BITS: u32 = 16;
    pub const SCALE: f32 = 65536.0;
    pub const INV_SCALE: f32 = 1.0 / 65536.0;
    pub const ZERO: Self = Self(0);

    /// Quantize toward zero.
    ///
    /// # Panics
    /// Panics if the input is nonfinite or the scaled value is out of range.
    #[inline]
    pub fn from_f32(v: f32) -> Self {
        let scaled = v * Self::SCALE;
        let limit = -(i32::MIN as f32);
        assert!(
            (-limit..limit).contains(&scaled),
            "Q16.16 input is not representable"
        );
        Self(scaled as i32)
    }

    /// Decode to the nearest representable f32. This is not a lossless raw
    /// roundtrip: the highest raw values round to the excluded +32768.0
    /// constructor boundary. Use `raw` and `from_raw` for exact preservation.
    #[inline]
    pub fn to_f32(self) -> f32 {
        self.0 as f32 * Self::INV_SCALE
    }

    /// Raw integer value (for inspection/serialization).
    #[inline]
    pub fn raw(self) -> i32 {
        self.0
    }

    /// Construct from raw integer.
    #[inline]
    pub fn from_raw(v: i32) -> Self {
        Self(v)
    }
}

impl Add for Q16_16 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self(
            self.0
                .checked_add(rhs.0)
                .expect("fixed-point addition overflow"),
        )
    }
}

impl AddAssign for Q16_16 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Q16_16 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self(
            self.0
                .checked_sub(rhs.0)
                .expect("fixed-point subtraction overflow"),
        )
    }
}

impl SubAssign for Q16_16 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Neg for Q16_16 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self(self.0.checked_neg().expect("fixed-point negation overflow"))
    }
}

impl fmt::Debug for Q16_16 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Q16_16({:.6})", self.to_f32())
    }
}

impl fmt::Display for Q16_16 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.6}", self.to_f32())
    }
}

// ============================================================================
// Q32.32: 64-bit fixed-point with 32 fractional bits
// ============================================================================

/// 64-bit fixed-point number with 32 fractional bits.
///
/// Range: [-2^31, 2^31 - 2^-32], resolution 2^-32 (~2.3e-10).
/// Arithmetic is exact in range and panics on overflow instead of wrapping.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Q32_32(pub i64);

impl Q32_32 {
    pub const FRAC_BITS: u32 = 32;
    pub const SCALE: f64 = 4294967296.0; // 2^32
    pub const INV_SCALE: f64 = 1.0 / 4294967296.0;
    pub const ZERO: Self = Self(0);

    /// Quantize toward zero.
    ///
    /// # Panics
    /// Panics if the input is nonfinite or the scaled value is out of range.
    #[inline]
    pub fn from_f64(v: f64) -> Self {
        let scaled = v * Self::SCALE;
        // The floating representation of i64::MAX rounds to 2^63.
        let limit = -(i64::MIN as f64);
        assert!(
            (-limit..limit).contains(&scaled),
            "Q32.32 input is not representable"
        );
        Self(scaled as i64)
    }

    /// Decode to the nearest representable f64. This is not a lossless raw
    /// roundtrip: the highest raw values round to the excluded +2^31
    /// constructor boundary. Use `raw` and `from_raw` for exact preservation.
    #[inline]
    pub fn to_f64(self) -> f64 {
        self.0 as f64 * Self::INV_SCALE
    }

    /// Quantize an f32 input using the Q32.32 conversion contract.
    ///
    /// # Panics
    /// Panics if the input is nonfinite or out of range.
    #[inline]
    pub fn from_f32(v: f32) -> Self {
        Self::from_f64(v as f64)
    }

    /// Decode through f64 to f32, with additional rounding. The highest raw
    /// values can round to the excluded +2^31 constructor boundary.
    #[inline]
    pub fn to_f32(self) -> f32 {
        self.to_f64() as f32
    }

    #[inline]
    pub fn raw(self) -> i64 {
        self.0
    }

    #[inline]
    pub fn from_raw(v: i64) -> Self {
        Self(v)
    }
}

impl Add for Q32_32 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self(
            self.0
                .checked_add(rhs.0)
                .expect("fixed-point addition overflow"),
        )
    }
}

impl AddAssign for Q32_32 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Q32_32 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self(
            self.0
                .checked_sub(rhs.0)
                .expect("fixed-point subtraction overflow"),
        )
    }
}

impl SubAssign for Q32_32 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Neg for Q32_32 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self(self.0.checked_neg().expect("fixed-point negation overflow"))
    }
}

impl fmt::Debug for Q32_32 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Q32_32({:.10})", self.to_f64())
    }
}

impl fmt::Display for Q32_32 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.10}", self.to_f64())
    }
}

// ============================================================================
// Q16Lm: Adaptive-range Q16.16 (Lloyd-Max / TurboQuant principle)
// ============================================================================

/// Adaptive-range Q16.16 for D3Q19 LBM distributions.
///
/// Concentrates all 65536 levels in the occupied range [-0.05, 0.45]
/// instead of the full Q16.16 range. Inspired by TurboQuant's Lloyd-Max
/// optimal quantization for known distributions.
///
/// Resolution: 65536 / 0.50 = 131072 levels per unit (2x Q16.16).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Q16Lm(pub u16);

impl Q16Lm {
    pub const RANGE_MIN: f32 = -0.05;
    pub const RANGE_MAX: f32 = 0.45;
    pub const RANGE: f32 = 0.50;
    pub const SCALE: f32 = 65535.0 / 0.50;
    pub const INV_SCALE: f32 = 0.50 / 65535.0;

    /// Clamp finite inputs to the adaptive range and quantize toward zero.
    ///
    /// # Panics
    /// Panics if the input is nonfinite.
    #[inline]
    pub fn from_f32(v: f32) -> Self {
        assert!(v.is_finite(), "Q16Lm input must be finite");
        let s = ((v - Self::RANGE_MIN) * Self::SCALE).clamp(0.0, 65535.0);
        Self(s as u16)
    }

    #[inline]
    pub fn to_f32(self) -> f32 {
        self.0 as f32 * Self::INV_SCALE + Self::RANGE_MIN
    }

    #[inline]
    pub fn raw(self) -> u16 {
        self.0
    }
}

// ============================================================================
// D3Q19 Lattice Constants
// ============================================================================

/// D3Q19 lattice velocities (cx, cy, cz) and weights.
pub mod d3q19 {
    /// Lattice velocities: (cx, cy, cz) for each of 19 directions.
    pub const C: [[i32; 3]; 19] = [
        [0, 0, 0],
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
        [1, 1, 0],
        [-1, -1, 0],
        [1, -1, 0],
        [-1, 1, 0],
        [1, 0, 1],
        [-1, 0, -1],
        [1, 0, -1],
        [-1, 0, 1],
        [0, 1, 1],
        [0, -1, -1],
        [0, 1, -1],
        [0, -1, 1],
    ];

    /// Lattice weights.
    pub const W: [f64; 19] = [
        1.0 / 3.0,
        1.0 / 18.0,
        1.0 / 18.0,
        1.0 / 18.0,
        1.0 / 18.0,
        1.0 / 18.0,
        1.0 / 18.0,
        1.0 / 36.0,
        1.0 / 36.0,
        1.0 / 36.0,
        1.0 / 36.0,
        1.0 / 36.0,
        1.0 / 36.0,
        1.0 / 36.0,
        1.0 / 36.0,
        1.0 / 36.0,
        1.0 / 36.0,
        1.0 / 36.0,
        1.0 / 36.0,
    ];

    /// Opposite direction index.
    pub const OPP: [usize; 19] = [
        0, 2, 1, 4, 3, 6, 5, 8, 7, 10, 9, 12, 11, 14, 13, 16, 15, 18, 17,
    ];
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q16_roundtrip() {
        for v in [0.0f32, 0.333333, 0.055556, 0.027778, -0.05, 0.45, 1.0] {
            let q = Q16_16::from_f32(v);
            let back = q.to_f32();
            assert!(
                (back - v).abs() < Q16_16::INV_SCALE * 1.5,
                "roundtrip failed: {} -> {} -> {}",
                v,
                q.raw(),
                back
            );
        }
    }

    #[test]
    fn q16_exact_sum() {
        // Independently quantized D3Q19 populations approximate rho at rest.
        let w = d3q19::W;
        let rho = 1.0f32;
        let mut sum = Q16_16::ZERO;
        for &wi in &w {
            sum += Q16_16::from_f32((wi * rho as f64) as f32);
        }
        // Integer sum should be close to rho (within quantization error)
        assert!(
            (sum.to_f32() - rho).abs() < 0.001,
            "sum = {}, expected {}",
            sum.to_f32(),
            rho
        );
    }

    #[test]
    fn q32_roundtrip() {
        for v in [0.0f64, 1.0 / 3.0, 1.0 / 18.0, 1.0 / 36.0] {
            let q = Q32_32::from_f64(v);
            let back = q.to_f64();
            assert!(
                (back - v).abs() < Q32_32::INV_SCALE * 1.5,
                "roundtrip: {} -> {}",
                v,
                back
            );
        }
    }

    #[test]
    fn q32_perfect_rho_conservation() {
        // Integer accumulation retains the quantized populations exactly.
        let w = d3q19::W;
        let rho = 1.0f64;
        let mut sum = Q32_32::ZERO;
        for &wi in &w {
            sum += Q32_32::from_f64(wi * rho);
        }
        let drift = (sum.to_f64() - rho).abs();
        assert!(drift < 1e-8, "Q32.32 rho drift: {}", drift);
    }

    #[test]
    fn q16lm_range() {
        let a = Q16Lm::from_f32(0.333333);
        let b = Q16Lm::from_f32(0.055556);
        assert!((a.to_f32() - 0.333333).abs() < 0.001);
        assert!((b.to_f32() - 0.055556).abs() < 0.001);

        // Boundary clamp
        let lo = Q16Lm::from_f32(-1.0);
        assert!(lo.to_f32() >= Q16Lm::RANGE_MIN);
        let hi = Q16Lm::from_f32(99.0);
        assert!(hi.to_f32() <= Q16Lm::RANGE_MAX + 0.001);
    }

    #[test]
    fn rejects_nonfinite_and_out_of_range_fixed_point_inputs() {
        for value in [
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            32768.0,
            -32769.0,
        ] {
            assert!(std::panic::catch_unwind(|| Q16_16::from_f32(value)).is_err());
        }
        assert_eq!(Q16_16::from_f32(-32768.0).raw(), i32::MIN);
        assert_eq!(Q16_16::from_f32(0.5 * Q16_16::INV_SCALE).raw(), 0);
        for value in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            2147483648.0,
            -2147483649.0,
        ] {
            assert!(std::panic::catch_unwind(|| Q32_32::from_f64(value)).is_err());
        }
        assert_eq!(Q32_32::from_f64(-2147483648.0).raw(), i64::MIN);
        assert_eq!(Q32_32::from_f64(0.5 * Q32_32::INV_SCALE).raw(), 0);
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(std::panic::catch_unwind(|| Q16Lm::from_f32(value)).is_err());
        }
    }

    #[test]
    fn floating_decode_is_not_a_lossless_raw_roundtrip() {
        let max16 = Q16_16::from_raw(i32::MAX);
        let min16 = Q16_16::from_raw(i32::MIN);
        assert_eq!(max16.to_f32(), 32768.0);
        assert!(std::panic::catch_unwind(|| Q16_16::from_f32(max16.to_f32())).is_err());
        assert_eq!(Q16_16::from_f32(min16.to_f32()), min16);
        assert_eq!(Q16_16::from_raw(max16.raw()), max16);

        let max32 = Q32_32::from_raw(i64::MAX);
        let min32 = Q32_32::from_raw(i64::MIN);
        assert_eq!(max32.to_f64(), 2147483648.0);
        assert_eq!(max32.to_f32(), 2147483648.0);
        assert!(std::panic::catch_unwind(|| Q32_32::from_f64(max32.to_f64())).is_err());
        assert!(std::panic::catch_unwind(|| Q32_32::from_f32(max32.to_f32())).is_err());
        assert_eq!(Q32_32::from_f64(min32.to_f64()), min32);
        assert_eq!(Q32_32::from_f32(min32.to_f32()), min32);
        assert_eq!(Q32_32::from_raw(max32.raw()), max32);

        // The neighboring admissible floating values remain accepted.
        let upper16 = 32768.0_f32.next_down();
        assert_eq!(Q16_16::from_f32(upper16).to_f32(), upper16);
        let upper32 = 2147483648.0_f64.next_down();
        assert_eq!(Q32_32::from_f64(upper32).to_f64(), upper32);
    }

    #[test]
    fn integer_operators_reject_overflow() {
        macro_rules! check {
            ($q:ident, $raw:ty) => {{
                let max = $q::from_raw(<$raw>::MAX);
                let min = $q::from_raw(<$raw>::MIN);
                let one = $q::from_raw(1);
                assert!(std::panic::catch_unwind(|| max + one).is_err());
                assert!(std::panic::catch_unwind(|| min - one).is_err());
                assert!(std::panic::catch_unwind(|| -min).is_err());
                assert!(std::panic::catch_unwind(|| {
                    let mut n = max;
                    n += one;
                    n
                })
                .is_err());
                assert!(std::panic::catch_unwind(|| {
                    let mut n = min;
                    n -= one;
                    n
                })
                .is_err());
                assert_eq!(((max - one) + one).raw(), <$raw>::MAX);
                assert_eq!(((min + one) - one).raw(), <$raw>::MIN);
            }};
        }
        check!(Q16_16, i32);
        check!(Q32_32, i64);
    }
}
