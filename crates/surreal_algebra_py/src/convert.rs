// SPDX-License-Identifier: GPL-2.0-or-later
//! Python-free conversion layer: exact rational parts, dimension checks and
//! the tagged form of a [`Valuation`].
//!
//! Every function here is plain Rust so that its tests link without a Python
//! runtime.

use std::fmt;

use surreal_algebra::{Q, Valuation};

/// Why a Python value or shape is not a valid input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvError {
    /// A rational with denominator zero.
    ZeroDenominator,
    /// A numerator or denominator equal to `i128::MIN`, whose negation
    /// leaves the `i128` domain.
    OutOfRange,
    /// A dimension that is not a power of two.
    DimNotPowerOfTwo(usize),
    /// A coordinate list whose length differs from the dimension.
    LengthMismatch { dim: usize, len: usize },
}

impl fmt::Display for ConvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDenominator => write!(f, "rational with denominator zero"),
            Self::OutOfRange => write!(f, "numerator or denominator equals the i128 minimum"),
            Self::DimNotPowerOfTwo(d) => write!(f, "dimension {d} is not a power of two"),
            Self::LengthMismatch { dim, len } => {
                write!(f, "coordinate list has length {len}, expected {dim}")
            }
        }
    }
}

/// Lowest-terms rational n/d.
pub fn ratio(n: i128, d: i128) -> Result<Q, ConvError> {
    if d == 0 {
        return Err(ConvError::ZeroDenominator);
    }
    if n == i128::MIN || d == i128::MIN {
        return Err(ConvError::OutOfRange);
    }
    Ok(Q::new(n, d))
}

/// Checks that `dim` is a power of two and both coordinate lists match it.
pub fn check_dim(dim: usize, xs_len: usize, ys_len: usize) -> Result<(), ConvError> {
    if !dim.is_power_of_two() {
        return Err(ConvError::DimNotPowerOfTwo(dim));
    }
    for len in [xs_len, ys_len] {
        if len != dim {
            return Err(ConvError::LengthMismatch { dim, len });
        }
    }
    Ok(())
}

/// Tag and optional rational of a valuation: `finite`, `at_least` or
/// `infinite`.
pub fn tag(v: &Valuation) -> (&'static str, Option<Q>) {
    match v {
        Valuation::Finite(q) => ("finite", Some(*q)),
        Valuation::AtLeast(q) => ("at_least", Some(*q)),
        Valuation::Infinite => ("infinite", None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use surreal_algebra::{HahnSeries, hahn_cd_multiply, valuation_jump};

    #[test]
    fn ratio_reduces_and_signs_the_denominator() {
        assert_eq!(ratio(2, -4), Ok(Q::new(-1, 2)));
        assert_eq!(ratio(0, 7), Ok(Q::from_integer(0)));
    }

    #[test]
    fn ratio_rejects_zero_denominator_and_minimum() {
        assert_eq!(ratio(1, 0), Err(ConvError::ZeroDenominator));
        assert_eq!(ratio(i128::MIN, 1), Err(ConvError::OutOfRange));
        assert_eq!(ratio(1, i128::MIN), Err(ConvError::OutOfRange));
    }

    #[test]
    fn check_dim_accepts_powers_of_two_with_matching_lengths() {
        assert_eq!(check_dim(16, 16, 16), Ok(()));
        assert_eq!(check_dim(12, 12, 12), Err(ConvError::DimNotPowerOfTwo(12)));
        assert_eq!(check_dim(0, 0, 0), Err(ConvError::DimNotPowerOfTwo(0)));
        assert_eq!(
            check_dim(16, 16, 15),
            Err(ConvError::LengthMismatch { dim: 16, len: 15 })
        );
    }

    #[test]
    fn tag_names_each_valuation_variant() {
        let h = Q::new(1, 2);
        assert_eq!(tag(&Valuation::Finite(h)), ("finite", Some(h)));
        assert_eq!(tag(&Valuation::AtLeast(h)), ("at_least", Some(h)));
        assert_eq!(tag(&Valuation::Infinite), ("infinite", None));
    }

    /// Coordinates of dimension `dim` from (index, coefficient, exponent).
    fn elem(dim: usize, terms: &[(usize, i128, Q)]) -> Vec<HahnSeries> {
        (0..dim)
            .map(|i| {
                HahnSeries::from_terms(
                    terms
                        .iter()
                        .filter(|t| t.0 == i)
                        .map(|t| (t.2, Q::from_integer(t.1))),
                    None,
                )
            })
            .collect()
    }

    /// The arc x = (e_1 + e_10) + t^(1/2) e_2, y = e_4 - e_15 at dimension 16:
    /// x0 y0 = 0 is a sedenion zero-divisor pair and e_2 y0 != 0, so the
    /// product is t^(1/2) e_2 y0 and the jump is exactly 1/2.
    #[test]
    fn sedenion_arc_jump_is_one_half() {
        let zero = Q::from_integer(0);
        let half = Q::new(1, 2);
        let x = elem(16, &[(1, 1, zero), (10, 1, zero), (2, 1, half)]);
        let y = elem(16, &[(4, 1, zero), (15, -1, zero)]);
        let x0 = elem(16, &[(1, 1, zero), (10, 1, zero)]);
        assert!(
            hahn_cd_multiply(16, &x0, &y)
                .iter()
                .all(HahnSeries::is_zero)
        );
        assert_eq!(valuation_jump(16, &x, &y), Valuation::Finite(half));
    }
}
