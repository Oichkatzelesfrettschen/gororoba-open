//! Dyadic surreal numbers: exact arithmetic for surreal coefficients.
//!
//! A dyadic rational is k/2^n for integer k and non-negative integer n.
//! All surreal numbers born on day <= N are dyadic rationals.
//! This representation gives exact arithmetic (no floating-point error)
//! and is closed under addition, subtraction, and multiplication.
//!
//! # Representation
//!
//! We store (numerator: i128, shift: u32) where the value is
//! numerator / 2^shift.  The shift is always non-negative.
//! We normalize by removing trailing factors of 2 from the numerator
//! and decrementing the shift accordingly.
//!
//! # Birthday
//!
//! The "birthday" of a surreal number is the earliest day on which it
//! can be constructed.  For dyadic rationals:
//! - 0 has birthday 0
//! - +/-1 have birthday 1
//! - +/-1/2, +/-2 have birthday 2
//! - In general, k/2^n has birthday max(|k|, n) approximately
//!
//! Every dyadic rational is finite, so this type spans only the Archimedean
//! class of 1: it carries no non-Archimedean valuation (C-1521).
//!
//! # Bounded domain
//!
//! The numerator is an `i128` and the shift a `u32`. Arithmetic is exact while
//! every aligned numerator, sum, difference, product and negation fits in
//! `i128` and every product shift fits in `u32`. An operation that leaves this
//! domain panics with a message naming the operation, in every build profile
//! (see the "# Panics" sections); it never wraps. Aligning a nonzero numerator
//! across a shift difference of 128 or more always leaves the domain.

fn overflow(op: &str) -> ! {
    panic!(
        "SurrealDyadic overflow in {op}: numerators must fit in i128 and \
         shifts in u32"
    )
}

/// `x * 2^diff` exactly, or a named overflow panic. `checked_shl` rejects
/// only a shift amount of 128 or more, so the shift is undone with an
/// arithmetic right shift to detect high bits lost below that amount.
fn shl_exact(op: &str, x: i128, diff: u32) -> i128 {
    if x == 0 {
        return 0;
    }
    if diff >= i128::BITS {
        overflow(op);
    }
    let y = x << diff;
    if y >> diff != x {
        overflow(op);
    }
    y
}

/// A dyadic rational number: exact representation as numerator / 2^shift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SurrealDyadic {
    /// Numerator (can be negative).
    pub num: i128,
    /// Shift: the value is num / 2^shift.
    pub shift: u32,
}

impl SurrealDyadic {
    /// Create a new dyadic rational, normalized.
    pub fn new(num: i128, shift: u32) -> Self {
        let mut s = Self { num, shift };
        s.normalize();
        s
    }

    /// Create from an integer (shift = 0).
    pub fn from_int(n: i64) -> Self {
        Self {
            num: n as i128,
            shift: 0,
        }
    }

    /// The surreal number 0.
    pub fn zero() -> Self {
        Self { num: 0, shift: 0 }
    }

    /// The surreal number 1.
    pub fn one() -> Self {
        Self { num: 1, shift: 0 }
    }

    /// Check if this is zero.
    pub fn is_zero(&self) -> bool {
        self.num == 0
    }

    /// Convert to f64 (lossy for large values). The power of two is applied
    /// in steps of at most 2^-1000, each a normal f64, so a value inside the
    /// f64 range keeps its magnitude whatever the shift; a value below the
    /// smallest subnormal gives 0.
    pub fn to_f64(&self) -> f64 {
        let mut value = self.num as f64;
        let mut shift = self.shift;
        while shift > 0 && value != 0.0 {
            let step = shift.min(1000);
            value *= (-f64::from(step)).exp2();
            shift -= step;
        }
        value
    }

    /// Normalize: remove trailing factors of 2 from numerator.
    fn normalize(&mut self) {
        if self.num == 0 {
            self.shift = 0;
            return;
        }
        while self.num % 2 == 0 && self.shift > 0 {
            self.num /= 2;
            self.shift -= 1;
        }
    }

    /// Align two dyadic rationals to the same shift (for addition).
    fn align(op: &str, a: &Self, b: &Self) -> (i128, i128, u32) {
        if a.shift >= b.shift {
            let diff = a.shift - b.shift;
            (a.num, shl_exact(op, b.num, diff), a.shift)
        } else {
            let diff = b.shift - a.shift;
            (shl_exact(op, a.num, diff), b.num, b.shift)
        }
    }

    /// Approximate birthday: max(bit_length(|num|), shift).
    pub fn birthday(&self) -> u32 {
        let bit_len = if self.num == 0 {
            0
        } else {
            128 - self.num.unsigned_abs().leading_zeros()
        };
        bit_len.max(self.shift)
    }
}

/// # Panics
///
/// Panics with "SurrealDyadic overflow in add" when the aligned numerators or
/// their sum leave `i128`.
impl std::ops::Add for SurrealDyadic {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        let (a, b, shift) = Self::align("add", &self, &rhs);
        Self::new(a.checked_add(b).unwrap_or_else(|| overflow("add")), shift)
    }
}

/// # Panics
///
/// Panics with "SurrealDyadic overflow in sub" when the aligned numerators or
/// their difference leave `i128`.
impl std::ops::Sub for SurrealDyadic {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        let (a, b, shift) = Self::align("sub", &self, &rhs);
        Self::new(a.checked_sub(b).unwrap_or_else(|| overflow("sub")), shift)
    }
}

/// # Panics
///
/// Panics with "SurrealDyadic overflow in mul" when the product numerator
/// leaves `i128` or the summed shift leaves `u32`.
impl std::ops::Mul for SurrealDyadic {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        let num = self
            .num
            .checked_mul(rhs.num)
            .unwrap_or_else(|| overflow("mul"));
        let shift = self
            .shift
            .checked_add(rhs.shift)
            .unwrap_or_else(|| overflow("mul"));
        Self::new(num, shift)
    }
}

/// # Panics
///
/// Panics with "SurrealDyadic overflow in neg" on the numerator `i128::MIN`.
impl std::ops::Neg for SurrealDyadic {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            num: self.num.checked_neg().unwrap_or_else(|| overflow("neg")),
            shift: self.shift,
        }
    }
}

impl std::fmt::Display for SurrealDyadic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.shift == 0 {
            write!(f, "{}", self.num)
        } else if self.shift < u128::BITS {
            write!(f, "{}/{}", self.num, 1_u128 << self.shift)
        } else {
            write!(f, "{}/2^{}", self.num, self.shift)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_arithmetic() {
        let one = SurrealDyadic::one();
        let two = one + one;
        assert_eq!(two, SurrealDyadic::from_int(2));

        let half = SurrealDyadic::new(1, 1);
        assert_eq!(half + half, one);
        assert_eq!(half.to_f64(), 0.5);

        let quarter = half * half;
        assert_eq!(quarter, SurrealDyadic::new(1, 2));
        assert_eq!(quarter.to_f64(), 0.25);
    }

    #[test]
    fn test_birthday() {
        assert_eq!(SurrealDyadic::zero().birthday(), 0);
        assert_eq!(SurrealDyadic::one().birthday(), 1);
        assert_eq!(SurrealDyadic::from_int(-1).birthday(), 1);
        assert_eq!(SurrealDyadic::new(1, 1).birthday(), 1); // 1/2
        assert_eq!(SurrealDyadic::from_int(2).birthday(), 2);
        assert_eq!(SurrealDyadic::new(1, 2).birthday(), 2); // 1/4
    }

    #[test]
    fn test_normalization() {
        let a = SurrealDyadic::new(4, 2); // 4/4 = 1
        assert_eq!(a, SurrealDyadic::one());

        let b = SurrealDyadic::new(6, 1); // 6/2 = 3
        assert_eq!(b, SurrealDyadic::from_int(3));
    }

    #[test]
    fn arithmetic_at_the_domain_edge_stays_exact() {
        let max = SurrealDyadic::from_int(i64::MAX);
        let sq = max * max;
        assert_eq!(sq.num, i128::from(i64::MAX) * i128::from(i64::MAX));
        let tiny = SurrealDyadic::new(1, 127);
        assert_eq!(tiny + SurrealDyadic::zero(), tiny);
        assert_eq!(
            SurrealDyadic::zero() + SurrealDyadic::new(1, 4000),
            SurrealDyadic::new(1, 4000)
        );
        assert_eq!(SurrealDyadic::new(1, 4000).to_string(), "1/2^4000");
        assert_eq!(
            SurrealDyadic::new(-3, 200).to_f64(),
            -3.0 * (-200.0_f64).exp2()
        );
        let near = SurrealDyadic::new(1, 126) + SurrealDyadic::one();
        assert_eq!(near.num, (1_i128 << 126) + 1);
    }

    #[test]
    fn to_f64_keeps_values_whose_shift_exceeds_the_exponent_range() {
        // (2^126 + 1) / 2^1100 rounds to 2^-974, a normal f64.
        let v = SurrealDyadic::new((1_i128 << 126) + 1, 1100);
        assert_eq!(v.to_f64(), (-974.0_f64).exp2());
        assert_eq!(SurrealDyadic::new(1, 1074).to_f64(), f64::from_bits(1));
        assert_eq!(SurrealDyadic::new(-1, 1074).to_f64(), -f64::from_bits(1));
        assert_eq!(SurrealDyadic::new(1, 1076).to_f64(), 0.0);
    }

    #[test]
    #[should_panic(expected = "SurrealDyadic overflow in add")]
    fn alignment_across_128_bits_panics() {
        let _ = SurrealDyadic::one() + SurrealDyadic::new(1, 128);
    }

    #[test]
    #[should_panic(expected = "SurrealDyadic overflow in add")]
    fn alignment_losing_high_bits_panics() {
        // 2^100 aligned to shift 40 needs 141 bits, below the 128-bit
        // shift amount that checked_shl alone would reject.
        let big = SurrealDyadic::new(1_i128 << 100, 0);
        let _ = big + SurrealDyadic::new(1, 40);
    }

    #[test]
    #[should_panic(expected = "SurrealDyadic overflow in add")]
    fn sum_overflow_panics() {
        let big = SurrealDyadic::new(i128::MAX, 0);
        let _ = big + big;
    }

    #[test]
    #[should_panic(expected = "SurrealDyadic overflow in sub")]
    fn difference_overflow_panics() {
        let _ = SurrealDyadic::new(i128::MIN + 1, 0) - SurrealDyadic::new(2, 0);
    }

    #[test]
    #[should_panic(expected = "SurrealDyadic overflow in mul")]
    fn product_overflow_panics() {
        let big = SurrealDyadic::new((1_i128 << 64) | 1, 0);
        let _ = big * big;
    }

    #[test]
    #[should_panic(expected = "SurrealDyadic overflow in mul")]
    fn product_shift_overflow_panics() {
        let a = SurrealDyadic::new(1, u32::MAX);
        let _ = a * SurrealDyadic::new(1, 1);
    }

    #[test]
    #[should_panic(expected = "SurrealDyadic overflow in neg")]
    fn negation_of_min_panics() {
        let _ = -SurrealDyadic::new(i128::MIN, 0);
    }
}
