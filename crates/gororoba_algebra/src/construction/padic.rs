//! P-adic analysis: valuations, absolute values, and Cantor set functions.
//!
//! Implements p-adic number theory utilities for ultrametric analysis.
//!
//! # Literature
//!
//! ## Foundational
//! - Koblitz, N. (1984). P-adic Numbers, P-adic Analysis, and Zeta Functions
//! - Gouvea, F. (1997). P-adic Numbers: An Introduction
//!
//! ## Physics Applications
//! - Dragovich, B. et al. (2017). p-Adic mathematical physics: the first 30 years.
//!   p-Adic Numbers, Ultrametric Analysis and Applications, 9(2), 87-121.
//! - Volovich, I.V. (1987). p-Adic string. Class. Quantum Grav. 4, L83.
//! - Aref'eva, I. & Volovich, I. (2024). p-Adic strings and cosmology (arXiv:2401.xxxxx)
//!
//! ## Recent Advances (2023-2024)
//! - IAS Special Year on p-adic Arithmetic Geometry (2023-2024)
//! - Perfectoid geometry and prismatic cohomology advances
//! - p-adic Langlands program developments
//! - Bhatt et al. (2024). Perfectoid pure singularities (arXiv:2409.17965)
//!
//! # Physics Context in This Repo
//! P-adic analysis appears in:
//! - **String theory**: Veneziano amplitude generalizes to p-adic integrals
//! - **Quantum cosmology**: Discreteness at Planck scale via p-adic effects
//! - **Dark energy**: Non-local p-adic effective actions from string field theory
//! - **Hierarchical structures**: FRB dispersion measures, fractal cosmology
//! - **Ultrametric spaces**: Natural for tree-like causal structures
//!
//! # Key Concepts
//! - p-adic valuation v_p(n): largest k such that p^k divides n
//! - p-adic absolute value |x|_p = p^{-v_p(x)}
//! - Ultrametric inequality: |x + y|_p <= max(|x|_p, |y|_p)

use crate::error::{AlgebraError, AlgebraResult};
use std::fmt;

/// P-adic valuation of an integer.
///
/// Returns the largest k >= 0 such that p^k divides n.
///
/// # Errors
/// - If p < 2 (not a valid prime base)
/// - If n == 0 (valuation is infinite)
///
/// # Example
/// ```
/// use gororoba_algebra::vp_int;
/// assert_eq!(vp_int(12, 2).unwrap(), 2);  // 12 = 2^2 * 3
/// assert_eq!(vp_int(12, 3).unwrap(), 1);  // 12 = 4 * 3^1
/// assert_eq!(vp_int(7, 2).unwrap(), 0);   // 7 is odd
/// ```
pub fn vp_int(n: i64, p: u64) -> AlgebraResult<i32> {
    if p < 2 {
        return Err(AlgebraError::NumericalError("p must be >= 2".to_string()));
    }
    if n == 0 {
        return Err(AlgebraError::NumericalError(
            "v_p(0) is undefined (infinite)".to_string(),
        ));
    }

    let mut n_abs = n.unsigned_abs();
    let mut k = 0i32;
    while n_abs.is_multiple_of(p) {
        n_abs /= p;
        k += 1;
    }
    Ok(k)
}

/// Rational number for p-adic computations.
///
/// Stored in lowest terms with positive denominator.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rational {
    pub num: i64,
    pub den: u64,
}

impl Rational {
    /// Create a new rational, reducing to lowest terms.
    ///
    /// # Errors
    /// Returns Err if den is zero.
    pub fn try_new(num: i64, den: i64) -> AlgebraResult<Self> {
        if den == 0 {
            return Err(AlgebraError::ZeroDivision);
        }

        let sign = if den < 0 { -1 } else { 1 };
        let num = sign * num;
        let den = den.unsigned_abs();

        let g = gcd(num.unsigned_abs(), den);
        Ok(Rational {
            num: num / g as i64,
            den: den / g,
        })
    }

    /// Create a new rational, panics if den is zero. Legacy support.
    pub fn new(num: i64, den: i64) -> Self {
        Self::try_new(num, den).expect("Denominator cannot be zero")
    }

    /// Create from integer.
    pub fn from_int(n: i64) -> Self {
        Rational { num: n, den: 1 }
    }

    /// Zero.
    pub fn zero() -> Self {
        Rational { num: 0, den: 1 }
    }

    /// One.
    pub fn one() -> Self {
        Rational { num: 1, den: 1 }
    }

    /// Check if zero.
    pub fn is_zero(&self) -> bool {
        self.num == 0
    }

    /// Check if in `[0, 1]`.
    pub fn in_unit_interval(&self) -> bool {
        self.num >= 0 && (self.num as u64) <= self.den
    }
}

impl fmt::Debug for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

/// Adelic product check for Ostrowski's product formula across places of Q.
///
/// Every nonzero rational q in Q satisfies |q|_infty * prod_p |q|_p = 1
/// over all prime places p and the archimedean place (Koblitz 1984; Gouvea 1997).
/// This helper checks whether a supplied list of archimedean and p-adic absolute
/// values multiplies to 1 within `tolerance`.
pub struct AdelicProduct {
    /// Absolute values across the archimedean and prime places.
    pub p_adic_norms: Vec<f64>,
}

impl AdelicProduct {
    pub fn new(norms: Vec<f64>) -> Self {
        Self {
            p_adic_norms: norms,
        }
    }

    /// Evaluates whether the product of the recorded place norms equals 1
    /// within `tolerance`.
    pub fn is_coherent(&self, tolerance: f64) -> bool {
        let product: f64 = self.p_adic_norms.iter().product();
        (product - 1.0).abs() <= tolerance
    }
}

/// GCD using Euclidean algorithm.
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    if a == 0 { 1 } else { a }
}

/// P-adic valuation of a rational.
///
/// For q = a/b in lowest terms: v_p(q) = v_p(a) - v_p(b)
///
/// # Errors
/// - If p < 2
/// - If q == 0
pub fn vp(q: Rational, p: u64) -> AlgebraResult<i32> {
    if p < 2 {
        return Err(AlgebraError::NumericalError("p must be >= 2".to_string()));
    }
    if q.is_zero() {
        return Err(AlgebraError::NumericalError(
            "v_p(0) is undefined (infinite)".to_string(),
        ));
    }

    Ok(vp_int(q.num, p)? - vp_int(q.den as i64, p)?)
}

/// P-adic absolute value |q|_p.
///
/// By definition:
/// - |0|_p = 0
/// - |q|_p = p^{-v_p(q)} for q != 0
pub fn abs_p(q: Rational, p: u64) -> AlgebraResult<f64> {
    if q.is_zero() {
        return Ok(0.0);
    }
    let v = vp(q, p)?;
    Ok((p as f64).powi(-v))
}

/// Check if n is a power of two.
pub fn is_power_of_two(n: u64) -> bool {
    n > 0 && (n & (n - 1)) == 0
}

/// Check if a rational is dyadic (denominator is power of 2).
pub fn is_dyadic(q: Rational) -> bool {
    is_power_of_two(q.den)
}

/// Ternary (base-3) digit expansion for Cantor set analysis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CantorDigits {
    pub digits: Vec<u8>,
}

impl CantorDigits {
    /// Check if this represents a Cantor set point (digits are only 0 or 2).
    pub fn is_cantor(&self) -> bool {
        self.digits.iter().all(|&d| d == 0 || d == 2)
    }
}

/// Compute the first `n_digits` base-3 digits of q in `[0,1]`.
///
/// Exact for rationals with denominator a power of 3.
///
/// # Errors
/// - If q is not in `[0, 1]`
pub fn ternary_digits_power3(q: Rational, n_digits: usize) -> AlgebraResult<CantorDigits> {
    if !q.in_unit_interval() {
        return Err(AlgebraError::NumericalError(
            "q must be in [0, 1]".to_string(),
        ));
    }

    let mut digits = Vec::with_capacity(n_digits);

    // Work with exact rational arithmetic
    let mut num = q.num as u64;
    let den = q.den;

    for _ in 0..n_digits {
        // x *= 3
        num *= 3;

        // d = floor(x)
        let d = (num / den) as u8;
        let d = d.min(2); // Clamp to valid ternary digit

        digits.push(d);

        // x -= d
        num -= d as u64 * den;
    }

    Ok(CantorDigits { digits })
}

/// Cantor (Devil's staircase) function restricted to Cantor set points.
///
/// For a ternary expansion using only digits {0, 2}, map:
/// - 0 -> 0 (binary digit)
/// - 2 -> 1 (binary digit)
///
/// Returns the value as a rational.
///
/// # Errors
/// - If q is not in `[0, 1]`
/// - If q's ternary expansion contains 1s (not a Cantor set point)
pub fn cantor_function_on_cantor(q: Rational, n_digits: usize) -> AlgebraResult<Rational> {
    let digs = ternary_digits_power3(q, n_digits)?;

    if !digs.is_cantor() {
        return Err(AlgebraError::NumericalError(
            "q is not a Cantor set point (ternary expansion contains 1)".to_string(),
        ));
    }

    // Convert ternary {0, 2} to binary {0, 1}
    let mut num: u64 = 0;
    let mut den: u64 = 1;

    for &d in &digs.digits {
        num *= 2;
        den *= 2;
        if d == 2 {
            num += 1;
        }
    }

    Rational::try_new(num as i64, den as i64)
}

/// Compute p-adic distance between two rationals.
///
/// d_p(x, y) = |x - y|_p
pub fn padic_distance(x: Rational, y: Rational, p: u64) -> AlgebraResult<f64> {
    // x - y = (x.num * y.den - y.num * x.den) / (x.den * y.den)
    let num = x.num * (y.den as i64) - y.num * (x.den as i64);
    let den = (x.den * y.den) as i64;
    let diff = Rational::try_new(num, den)?;
    abs_p(diff, p)
}

/// Check if three points satisfy the ultrametric inequality.
///
/// In a p-adic metric: d(x, z) <= max(d(x, y), d(y, z))
/// (stronger than triangle inequality)
pub fn check_ultrametric(x: Rational, y: Rational, z: Rational, p: u64) -> bool {
    let d_xy = padic_distance(x, y, p).unwrap_or(f64::INFINITY);
    let d_yz = padic_distance(y, z, p).unwrap_or(f64::INFINITY);
    let d_xz = padic_distance(x, z, p).unwrap_or(f64::INFINITY);

    d_xz <= d_xy.max(d_yz) + 1e-14 // Small epsilon for floating point
}

// ============================================================================
// Exact finite-precision p-adic Cayley-Dickson arithmetic over Z / p^k Z
// and Hensel-lifted zero-divisor witnesses
// ============================================================================

/// Check primality of a small positive integer by trial division.
fn is_prime_u64(p: u64) -> bool {
    if p < 2 {
        return false;
    }
    if p == 2 || p == 3 {
        return true;
    }
    if p.is_multiple_of(2) || p.is_multiple_of(3) {
        return false;
    }
    let mut d = 5u64;
    while d.saturating_mul(d) <= p {
        if p.is_multiple_of(d) || p.is_multiple_of(d + 2) {
            return false;
        }
        d += 6;
    }
    true
}

/// Compute `p^k` in `u128` without overflow.
fn checked_prime_power(p: u64, k: u32) -> AlgebraResult<u128> {
    if !is_prime_u64(p) {
        return Err(AlgebraError::NumericalError(format!(
            "p = {p} must be a prime number"
        )));
    }
    if k == 0 {
        return Err(AlgebraError::NumericalError(
            "precision k must be >= 1".to_string(),
        ));
    }
    (p as u128)
        .checked_pow(k)
        .ok_or_else(|| AlgebraError::NumericalError(format!("{p}^{k} overflows u128")))
}

/// Reduce a signed `i128` residue into `[0, modulus)`.
fn rem_euclid_u128(x: i128, modulus: u128) -> u128 {
    let m = modulus as i128;
    x.rem_euclid(m) as u128
}

/// Modular inverse of `a` modulo `m` via extended Euclidean algorithm.
fn mod_inv_u128(a: u128, m: u128) -> AlgebraResult<u128> {
    let (mut t, mut new_t): (i128, i128) = (0, 1);
    let (mut r, mut new_r): (i128, i128) = (m as i128, (a % m) as i128);
    while new_r != 0 {
        let q = r / new_r;
        let tmp_t = t - q * new_t;
        t = new_t;
        new_t = tmp_t;
        let tmp_r = r - q * new_r;
        r = new_r;
        new_r = tmp_r;
    }
    if r != 1 {
        return Err(AlgebraError::NumericalError(format!(
            "{a} is not invertible modulo {m}"
        )));
    }
    Ok(t.rem_euclid(m as i128) as u128)
}

/// Element of the dimension-`D` Cayley-Dickson algebra over `Z / p^k Z`.
///
/// Multiplication uses the exact basis sign table `cd_kernel::cayley_dickson::cd_basis_mul_sign`
/// reduced modulo `p^k`. This supports finite-precision checks of p-adic splitting
/// across `D in {1, 2, 4, 8, 16, 32, 64}` without floating-point rounding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PadicModPkCd<const D: usize> {
    p: u64,
    k: u32,
    modulus: u128,
    coords: [u128; D],
}

impl<const D: usize> PadicModPkCd<D> {
    /// Construct a `D`-dimensional Cayley-Dickson element modulo `p^k`.
    ///
    /// # Errors
    /// Returns an error if `D` is not a power of two in `[1, 64]`, `p` is not prime,
    /// `k == 0`, or `p^k` overflows `i128` arithmetic headroom (`p^k >= 2^60`).
    pub fn try_new(p: u64, k: u32, coords: [i128; D]) -> AlgebraResult<Self> {
        if D == 0 || !D.is_power_of_two() || D > 64 {
            return Err(AlgebraError::DimensionMismatch {
                expected: 8,
                found: D,
            });
        }
        let modulus = checked_prime_power(p, k)?;
        if modulus >= (1u128 << 60) {
            return Err(AlgebraError::NumericalError(format!(
                "modulus {p}^{k} = {modulus} exceeds 2^60 exact-product headroom"
            )));
        }
        let mut reduced = [0u128; D];
        for (dst, &src) in reduced.iter_mut().zip(coords.iter()) {
            *dst = rem_euclid_u128(src, modulus);
        }
        Ok(Self {
            p,
            k,
            modulus,
            coords: reduced,
        })
    }

    /// Prime base `p`.
    pub fn prime(&self) -> u64 {
        self.p
    }

    /// Precision exponent `k`.
    pub fn precision(&self) -> u32 {
        self.k
    }

    /// Ring modulus `p^k`.
    pub fn modulus(&self) -> u128 {
        self.modulus
    }

    /// Canonical coordinate residues in `[0, p^k)`.
    pub fn coords(&self) -> &[u128; D] {
        &self.coords
    }

    /// True iff every coordinate vanishes modulo `p^k`.
    pub fn is_zero(&self) -> bool {
        self.coords.iter().all(|&c| c == 0)
    }

    /// True iff at least one coordinate is a unit modulo `p` (primitive in `Z_p^D`).
    pub fn is_primitive(&self) -> bool {
        let p = self.p as u128;
        self.coords.iter().any(|&c| c % p != 0)
    }

    fn check_compatible(&self, rhs: &Self) -> AlgebraResult<()> {
        if self.p != rhs.p || self.k != rhs.k {
            return Err(AlgebraError::NumericalError(format!(
                "ring mismatch: Z/{}^{}Z vs Z/{}^{}Z",
                self.p, self.k, rhs.p, rhs.k
            )));
        }
        Ok(())
    }

    /// Componentwise addition modulo `p^k`.
    pub fn add(&self, rhs: &Self) -> AlgebraResult<Self> {
        self.check_compatible(rhs)?;
        let mut out = [0u128; D];
        for i in 0..D {
            out[i] = (self.coords[i] + rhs.coords[i]) % self.modulus;
        }
        Ok(Self {
            p: self.p,
            k: self.k,
            modulus: self.modulus,
            coords: out,
        })
    }

    /// Cayley-Dickson conjugation `(x_0, -x_1, ..., -x_{D-1}) mod p^k`.
    pub fn conjugate(&self) -> Self {
        let mut out = [0u128; D];
        out[0] = self.coords[0];
        for i in 1..D {
            out[i] = if self.coords[i] == 0 {
                0
            } else {
                self.modulus - self.coords[i]
            };
        }
        Self {
            p: self.p,
            k: self.k,
            modulus: self.modulus,
            coords: out,
        }
    }

    /// Euclidean norm squared `sum_i x_i^2 (mod p^k)`.
    pub fn norm_sq(&self) -> u128 {
        let mut acc = 0u128;
        for &c in &self.coords {
            let term = (c * c) % self.modulus;
            acc = (acc + term) % self.modulus;
        }
        acc
    }

    /// Exact Cayley-Dickson product modulo `p^k`.
    pub fn mul(&self, rhs: &Self) -> AlgebraResult<Self> {
        self.check_compatible(rhs)?;
        let m = self.modulus as i128;
        let mut acc = [0i128; D];
        for i in 0..D {
            let ai = self.coords[i] as i128;
            if ai == 0 {
                continue;
            }
            for j in 0..D {
                let bj = rhs.coords[j] as i128;
                if bj == 0 {
                    continue;
                }
                let sign = cd_kernel::cayley_dickson::cd_basis_mul_sign(D, i, j) as i128;
                let prod = (ai * bj) % m;
                let idx = i ^ j;
                acc[idx] = (acc[idx] + sign * prod).rem_euclid(m);
            }
        }
        let mut out = [0u128; D];
        for i in 0..D {
            out[i] = acc[i] as u128;
        }
        Ok(Self {
            p: self.p,
            k: self.k,
            modulus: self.modulus,
            coords: out,
        })
    }

    /// True iff `self` and `rhs` are both primitive (hence nonzero mod `p^k`) and `self * rhs = 0 (mod p^k)`.
    pub fn is_primitive_zd_pair(&self, rhs: &Self) -> AlgebraResult<bool> {
        let prod = self.mul(rhs)?;
        Ok(self.is_primitive() && rhs.is_primitive() && prod.is_zero())
    }
}

/// Hensel-lift a chosen simple root `r0` of `x^2 - a = 0 (mod p)` (with `p` an odd prime and
/// `p` not dividing `r0`) to the unique root modulo `p^k` congruent to `r0 (mod p)`.
pub fn hensel_lift_odd_prime_sqrt_from(a: i128, r0: u64, p: u64, k: u32) -> AlgebraResult<u128> {
    if !is_prime_u64(p) || p == 2 {
        return Err(AlgebraError::NumericalError(format!(
            "p = {p} must be an odd prime"
        )));
    }
    let modulus = checked_prime_power(p, k)?;
    if modulus >= (1u128 << 60) {
        return Err(AlgebraError::NumericalError(format!(
            "modulus {p}^{k} exceeds 2^60 exact-product headroom"
        )));
    }
    let pu = p as u128;
    let a_mod_p = rem_euclid_u128(a, pu);
    let mut x = (r0 as u128) % pu;
    if x == 0 || (x * x) % pu != a_mod_p {
        return Err(AlgebraError::NumericalError(format!(
            "r0 = {r0} is not a nonzero square root of {a} modulo {p}"
        )));
    }

    let mut cur_mod = pu;
    for _ in 1..k {
        let next_mod = cur_mod * pu;
        let a_cur = rem_euclid_u128(a, next_mod) as i128;
        let fx = (x * x) as i128 - a_cur;
        let q = fx / (cur_mod as i128);
        let deriv = (2 * x) % pu;
        let inv_deriv = mod_inv_u128(deriv, pu)?;
        let step = rem_euclid_u128(-q * (inv_deriv as i128), pu);
        x = (x + step * cur_mod) % next_mod;
        cur_mod = next_mod;
    }
    Ok(x)
}

/// Hensel-lift the smallest positive root `r0 in 1..p` of `x^2 - a = 0 (mod p)` (for odd prime `p`)
/// to a unique root modulo `p^k`. Use `hensel_lift_odd_prime_sqrt_from` to select a specific branch.
pub fn hensel_lift_odd_prime_sqrt(a: i128, p: u64, k: u32) -> AlgebraResult<u128> {
    if !is_prime_u64(p) || p == 2 {
        return Err(AlgebraError::NumericalError(format!(
            "p = {p} must be an odd prime"
        )));
    }
    let pu = p as u128;
    let a_mod_p = rem_euclid_u128(a, pu);
    let r0 = (1..p)
        .find(|&r| ((r as u128) * (r as u128)) % pu == a_mod_p)
        .ok_or_else(|| {
            AlgebraError::NumericalError(format!(
                "{a} is not a nonzero quadratic residue modulo {p}"
            ))
        })?;
    hensel_lift_odd_prime_sqrt_from(a, r0, p, k)
}

/// Hensel-lift the 2-adic square root of `-7` to `x` modulo `2^k` (`k >= 3`),
/// satisfying `x^2 + 7 = 0 (mod 2^k)` with `x = 1 (mod 4)`.
///
/// Since `f(x) = x^2 + 7` has `f(1) = 8` (`v_2(f(1)) = 3`) and `f'(1) = 2`
/// (`v_2(f'(1)) = 1`), the non-simple Hensel condition `v_2(f(1)) > 2 v_2(f'(1))`
/// holds and produces a unique lift at every power `2^k` (`k >= 3`).
pub fn hensel_lift_2adic_sqrt_neg_seven(k: u32) -> AlgebraResult<u128> {
    if k < 3 {
        return Err(AlgebraError::NumericalError(
            "2-adic lift of x^2 + 7 = 0 requires k >= 3".to_string(),
        ));
    }
    let modulus = checked_prime_power(2, k)?;
    if modulus >= (1u128 << 60) {
        return Err(AlgebraError::NumericalError(format!(
            "2^{k} exceeds 2^60 exact-product headroom"
        )));
    }
    let mut x: u128 = 1;
    // Maintain x^2 + 7 = 0 (mod 2^m) with x odd; lifting x -> x + t * 2^{m-1}
    // shifts x^2 + 7 by 2 * x * t * 2^{m-1} = x * t * 2^m (mod 2^{m+1}).
    for m in 3..k {
        let mod_m = 1u128 << m;
        let mod_next = 1u128 << (m + 1);
        let residue = (x * x + 7) % mod_next;
        if residue != 0 {
            debug_assert_eq!(residue, mod_m);
            x = (x + (1u128 << (m - 1))) % mod_next;
        }
    }
    Ok(x % modulus)
}

/// Construct a primitive zero-divisor pair `(z, conj(z))` in `A_1(Z / p^k Z)`
/// for any prime `p = 1 (mod 4)`, matching the quadratic splitting of `Q_p[i]`.
pub fn padic_complex_zd_witness(
    p: u64,
    k: u32,
) -> AlgebraResult<(PadicModPkCd<2>, PadicModPkCd<2>)> {
    if !is_prime_u64(p) || p % 4 != 1 {
        return Err(AlgebraError::NumericalError(format!(
            "p = {p} must be a prime congruent to 1 mod 4"
        )));
    }
    let u = hensel_lift_odd_prime_sqrt(-1, p, k)?;
    let z = PadicModPkCd::<2>::try_new(p, k, [1, u as i128])?;
    let z_bar = z.conjugate();
    Ok((z, z_bar))
}

/// Construct a primitive zero-divisor pair `(q, conj(q))` in `A_2(Z / p^k Z)`
/// (quaternions) for any odd prime `p`, by finding `(a, b)` with `a^2 + b^2 + 1 = 0 (mod p)`
/// and Hensel-lifting `a` to `a^2 + b^2 + 1 = 0 (mod p^k)`.
pub fn padic_quaternion_zd_witness(
    p: u64,
    k: u32,
) -> AlgebraResult<(PadicModPkCd<4>, PadicModPkCd<4>)> {
    if !is_prime_u64(p) || p == 2 {
        return Err(AlgebraError::NumericalError(format!(
            "p = {p} must be an odd prime"
        )));
    }
    let pu = p as u128;
    let mut seed: Option<(u128, u128)> = None;
    'outer: for b in 0..pu {
        let target = rem_euclid_u128(-1 - ((b * b) as i128), pu);
        for a in 1..pu {
            if (a * a) % pu == target {
                seed = Some((a, b));
                break 'outer;
            }
        }
    }
    let (_, b0) = seed.ok_or_else(|| {
        AlgebraError::NumericalError(format!("failed to find a^2 + b^2 + 1 = 0 (mod {p})"))
    })?;
    let target = -1i128 - (b0 as i128) * (b0 as i128);
    let a_lifted = hensel_lift_odd_prime_sqrt(target, p, k)?;
    let q = PadicModPkCd::<4>::try_new(p, k, [a_lifted as i128, b0 as i128, 1, 0])?;
    let q_bar = q.conjugate();
    Ok((q, q_bar))
}

/// Construct a primitive zero-divisor pair `(o, conj(o))` in `A_3(Z / 2^k Z)`
/// (2-adic octonions) for any `k >= 3`, using the 5-square Hensel lift
/// `x_0^2 + 1^2 + 1^2 + 1^2 + 2^2 = x_0^2 + 7 = 0 (mod 2^k)`.
pub fn two_adic_octonion_zd_witness(k: u32) -> AlgebraResult<(PadicModPkCd<8>, PadicModPkCd<8>)> {
    let x0 = hensel_lift_2adic_sqrt_neg_seven(k)?;
    let o = PadicModPkCd::<8>::try_new(2, k, [x0 as i128, 1, 1, 1, 2, 0, 0, 0])?;
    let o_bar = o.conjugate();
    Ok((o, o_bar))
}

/// Exhaustively test whether any primitive quaternion in `(Z / 8 Z)^4` has
/// norm `a^2 + b^2 + c^2 + d^2 = 0 (mod 8)`.
///
/// Returns `false`: because odd squares are `1 (mod 8)` and even squares are
/// `0` or `4 (mod 8)`, the 4-square form is anisotropic over `Q_2`, obstructing
/// 2-adic quaternion splitting while `A_3(Q_2)` splits via the 5-square witness.
pub fn has_primitive_quaternion_isotropic_mod_8() -> bool {
    for a in 0u128..8 {
        for b in 0u128..8 {
            for c in 0u128..8 {
                for d in 0u128..8 {
                    let primitive = (a | b | c | d) & 1 == 1;
                    if primitive && (a * a + b * b + c * c + d * d).is_multiple_of(8) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

// ============================================================================
// Vladimirov operator on the finite ball Z / p^N Z
// ============================================================================

/// The Vladimirov operator of integer order `alpha` on integer functions on
/// `Z / p^N Z`, represented by their values at the residues `0..p^N`.
///
/// `(L f)(x) = sum_{y != x} p^{k (1 + alpha)} (f(x) - f(y))` with
/// `k = v_p(x - y)`, so the weight equals `|x - y|_p^{-(1 + alpha)}`.
///
/// `L` is the unnormalized kernel sum over the ball. The operator `D^alpha`
/// of `Q_p` adds the normalization and the integral outside `Z_p`;
/// [`VladimirovBall::continuum_eigenvalue`] maps one spectrum to the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VladimirovBall {
    p: u64,
    depth: u32,
    alpha: u32,
    size: usize,
}

/// Largest `p^N` that [`VladimirovBall::try_new`] accepts. `level_basis` holds
/// up to `(p - 1) p^{N-1}` vectors of `p^N` values, under 256 MiB at this size.
const MAX_BALL_POINTS: usize = 1 << 12;

fn ball_overflow() -> AlgebraError {
    AlgebraError::NumericalError("Vladimirov ball arithmetic overflows".to_string())
}

impl VladimirovBall {
    /// Ball of depth `N = depth` and order `alpha`.
    ///
    /// # Errors
    /// - If `p` is not prime, `depth == 0` or `alpha == 0`
    /// - If `p^{N (2 + alpha)}` overflows `i128` or `p^N` exceeds 4096
    pub fn try_new(p: u64, depth: u32, alpha: u32) -> AlgebraResult<Self> {
        if p < 2 || depth == 0 || alpha == 0 {
            return Err(AlgebraError::NumericalError(
                "need p >= 2, depth >= 1 and alpha >= 1".to_string(),
            ));
        }
        // The bound precedes the primality test and caps its input:
        // p^3 <= p^{N (2 + alpha)} <= i128::MAX.
        alpha
            .checked_add(2)
            .and_then(|e| e.checked_mul(depth))
            .and_then(|e| i128::from(p).checked_pow(e))
            .ok_or_else(ball_overflow)?;
        let size = usize::try_from(checked_prime_power(p, depth)?)
            .ok()
            .filter(|&size| size <= MAX_BALL_POINTS)
            .ok_or_else(|| {
                AlgebraError::NumericalError(format!(
                    "p^N exceeds the {MAX_BALL_POINTS} points a ball holds"
                ))
            })?;
        Ok(Self {
            p,
            depth,
            alpha,
            size,
        })
    }

    /// Number of points `p^N`.
    pub fn size(&self) -> usize {
        self.size
    }

    /// `(L f)(x)` for every residue `x`.
    ///
    /// # Errors
    /// - If `f.len() != p^N`
    /// - If an intermediate value overflows `i128`
    pub fn apply(&self, f: &[i128]) -> AlgebraResult<Vec<i128>> {
        if f.len() != self.size {
            return Err(AlgebraError::NumericalError(format!(
                "function has {} values, the ball has {}",
                f.len(),
                self.size
            )));
        }
        // weights[k] = p^{k (1 + alpha)}; try_new bounds every exponent.
        let step = i128::from(self.p).pow(self.alpha + 1);
        let weights: Vec<i128> = (0..self.depth).map(|k| step.pow(k)).collect();
        let p = self.p as usize;
        let mut image = Vec::with_capacity(self.size);
        for (x, &fx) in f.iter().enumerate() {
            let mut sum = 0i128;
            for (y, &fy) in f.iter().enumerate() {
                if x == y {
                    continue;
                }
                let mut difference = x.abs_diff(y);
                let mut k = 0;
                while difference.is_multiple_of(p) {
                    difference /= p;
                    k += 1;
                }
                sum = fx
                    .checked_sub(fy)
                    .and_then(|d| d.checked_mul(weights[k]))
                    .and_then(|term| sum.checked_add(term))
                    .ok_or_else(ball_overflow)?;
            }
            image.push(sum);
        }
        Ok(image)
    }

    fn check_level(&self, level: u32) -> AlgebraResult<()> {
        if level == 0 || level > self.depth {
            return Err(AlgebraError::NumericalError(format!(
                "level {level} is outside 1..={}",
                self.depth
            )));
        }
        Ok(())
    }

    /// Basis of the level space `W_j`: functions of `x mod p^j` that sum to
    /// zero over each coset of `p^{j-1}`. `dim W_j = (p - 1) p^{j-1}`.
    ///
    /// Each vector is the indicator of `x = a (mod p^j)` minus that of
    /// `x = a + d p^{j-1} (mod p^j)`, for `a < p^{j-1}` and `1 <= d < p`.
    /// `W_j` is the span of the wavelets of scale `gamma = 1 - j` supported in
    /// `Z_p` (S. V. Kozyrev, "Wavelet analysis as a p-adic spectral analysis",
    /// arXiv:math-ph/0012019, Theorem 2).
    ///
    /// # Errors
    /// - If `level` is outside `1..=N`
    pub fn level_basis(&self, level: u32) -> AlgebraResult<Vec<Vec<i128>>> {
        self.check_level(level)?;
        let p = self.p as usize;
        let coarse = p.pow(level - 1);
        let fine = coarse * p;
        let mut vectors = Vec::new();
        for a in 0..coarse {
            for d in 1..p {
                let minus = a + d * coarse;
                vectors.push(
                    (0..self.size)
                        .map(|x| {
                            let r = x % fine;
                            i128::from(r == a) - i128::from(r == minus)
                        })
                        .collect(),
                );
            }
        }
        Ok(vectors)
    }

    /// Eigenvalue of `L` on `W_j`:
    /// `p^N p^{(j-1) alpha} + p^{N-1} (p - 1) sum_{i=0}^{j-2} p^{i alpha}`.
    ///
    /// # Errors
    /// - If `level` is outside `1..=N`
    /// - If the value overflows `i128`
    pub fn eigenvalue(&self, level: u32) -> AlgebraResult<i128> {
        self.check_level(level)?;
        let p = i128::from(self.p);
        let ratio = p.pow(self.alpha);
        let mut power = 1i128;
        let mut geometric = 0i128;
        for _ in 1..level {
            geometric = geometric.checked_add(power).ok_or_else(ball_overflow)?;
            power = power.checked_mul(ratio).ok_or_else(ball_overflow)?;
        }
        let near = p
            .pow(self.depth)
            .checked_mul(power)
            .ok_or_else(ball_overflow)?;
        p.pow(self.depth - 1)
            .checked_mul(p - 1)
            .and_then(|m| m.checked_mul(geometric))
            .and_then(|far| near.checked_add(far))
            .ok_or_else(ball_overflow)
    }

    /// Eigenvalue on `W_j` of the Vladimirov operator of `Q_p`,
    /// `D^alpha f(x) = c int (f(x) - f(y)) |x - y|_p^{-(1+alpha)} dy` with
    /// `c = (p^alpha - 1) / (1 - p^{-1-alpha})` (S. V. Kozyrev, "Wavelet
    /// analysis as a p-adic spectral analysis", arXiv:math-ph/0012019,
    /// equation (1)), for `W_j` extended by zero outside `Z_p`.
    ///
    /// The integral over `Z_p` is `p^{-N} L f` and the integral over its
    /// complement is `t f` with `t = (1 - 1/p) / (p^alpha - 1)`, so the value is
    /// `c (Lambda_j / p^N + t)`. It equals `p^{alpha j}`, the eigenvalue
    /// `p^{alpha (1 - gamma)}` of Theorem 2 there at `gamma = 1 - j`.
    ///
    /// # Errors
    /// - If `level` is outside `1..=N`
    /// - If an intermediate value overflows, or the result does not fit
    ///   [`Rational`]
    pub fn continuum_eigenvalue(&self, level: u32) -> AlgebraResult<Rational> {
        let lambda = self.eigenvalue(level)?;
        let p = i128::from(self.p);
        let q = p.pow(self.alpha);
        // Lambda_j is a multiple of p^{N-1}; with m = Lambda_j / p^{N-1},
        // c (Lambda_j / p^N + t) = q (m (q - 1) + p - 1) / (p q - 1).
        let m = lambda / p.pow(self.depth - 1);
        let inner = m
            .checked_mul(q - 1)
            .and_then(|v| v.checked_add(p - 1))
            .ok_or_else(ball_overflow)?;
        let den = p.checked_mul(q).ok_or_else(ball_overflow)? - 1;
        // gcd(q, p q - 1) = 1, so the fraction reduces through gcd(inner, den)
        // alone, and q joins the reduced numerator.
        let (mut a, mut b) = (inner, den);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let num = (inner / a).checked_mul(q).ok_or_else(ball_overflow)?;
        let num = i64::try_from(num).map_err(|_| ball_overflow())?;
        let den = i64::try_from(den / a).map_err(|_| ball_overflow())?;
        Rational::try_new(num, den)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vp_int_basic() {
        assert_eq!(vp_int(12, 2).unwrap(), 2); // 12 = 2^2 * 3
        assert_eq!(vp_int(12, 3).unwrap(), 1); // 12 = 4 * 3
        assert_eq!(vp_int(7, 2).unwrap(), 0); // 7 is odd
        assert_eq!(vp_int(8, 2).unwrap(), 3); // 8 = 2^3
        assert_eq!(vp_int(27, 3).unwrap(), 3); // 27 = 3^3
    }

    #[test]
    fn test_vp_int_negative() {
        assert_eq!(vp_int(-12, 2).unwrap(), 2);
        assert_eq!(vp_int(-27, 3).unwrap(), 3);
    }

    #[test]
    fn test_vp_int_zero_fails() {
        assert!(vp_int(0, 2).is_err());
    }

    #[test]
    fn test_vp_rational() {
        let q = Rational::new(12, 9); // 4/3 in lowest terms
        assert_eq!(vp(q, 2).unwrap(), 2); // v_2(4) - v_2(3) = 2 - 0 = 2
        assert_eq!(vp(q, 3).unwrap(), -1); // v_3(4) - v_3(3) = 0 - 1 = -1
    }

    #[test]
    fn test_abs_p() {
        let q = Rational::new(1, 4); // 1/4 = 2^{-2}
        let abs_2 = abs_p(q, 2).unwrap();
        assert!((abs_2 - 4.0).abs() < 1e-10); // |1/4|_2 = 2^{-(-2)} = 4

        assert_eq!(abs_p(Rational::zero(), 2).unwrap(), 0.0);
    }

    #[test]
    fn test_is_power_of_two() {
        assert!(is_power_of_two(1));
        assert!(is_power_of_two(2));
        assert!(is_power_of_two(4));
        assert!(is_power_of_two(1024));
        assert!(!is_power_of_two(0));
        assert!(!is_power_of_two(3));
        assert!(!is_power_of_two(6));
    }

    #[test]
    fn test_is_dyadic() {
        assert!(is_dyadic(Rational::new(1, 2)));
        assert!(is_dyadic(Rational::new(3, 4)));
        assert!(is_dyadic(Rational::new(5, 8)));
        assert!(!is_dyadic(Rational::new(1, 3)));
        assert!(!is_dyadic(Rational::new(1, 6)));
    }

    #[test]
    fn test_ternary_digits() {
        // 1/3 in base 3 is 0.1
        let digs = ternary_digits_power3(Rational::new(1, 3), 5).unwrap();
        assert_eq!(digs.digits[0], 1);
        assert!(!digs.is_cantor()); // Contains 1

        // 2/3 in base 3 is 0.2
        let digs2 = ternary_digits_power3(Rational::new(2, 3), 5).unwrap();
        assert_eq!(digs2.digits[0], 2);
    }

    #[test]
    fn test_cantor_digits() {
        // 0 is in Cantor set
        let digs = ternary_digits_power3(Rational::zero(), 10).unwrap();
        assert!(digs.is_cantor());
        assert!(digs.digits.iter().all(|&d| d == 0));

        // 2/9 = 0.02 in base 3 - Cantor set point
        let digs2 = ternary_digits_power3(Rational::new(2, 9), 10).unwrap();
        assert_eq!(digs2.digits[0], 0);
        assert_eq!(digs2.digits[1], 2);
        assert!(digs2.is_cantor());
    }

    #[test]
    fn test_cantor_function() {
        // 0 -> 0
        let result = cantor_function_on_cantor(Rational::zero(), 10).unwrap();
        assert_eq!(result, Rational::zero());

        // 2/3 = 0.2 in base 3 -> 0.1 in binary = 1/2
        let result2 = cantor_function_on_cantor(Rational::new(2, 3), 10).unwrap();
        assert_eq!(result2.num, 1);
        // den = 2^10 = 1024, but 1/1024 reduces differently
    }

    #[test]
    fn test_ultrametric_inequality() {
        let x = Rational::from_int(1);
        let y = Rational::from_int(5);
        let z = Rational::from_int(9);

        // Check ultrametric for p=2
        assert!(check_ultrametric(x, y, z, 2));
    }

    #[test]
    fn test_padic_distance() {
        let x = Rational::from_int(0);
        let y = Rational::from_int(4); // 4 = 2^2

        let d = padic_distance(x, y, 2).unwrap();
        // |4|_2 = 2^{-2} = 0.25
        assert!((d - 0.25).abs() < 1e-10);
    }

    #[test]
    fn test_rational_reduction() {
        let q = Rational::new(12, 8);
        assert_eq!(q.num, 3);
        assert_eq!(q.den, 2);

        let q2 = Rational::new(-6, -4);
        assert_eq!(q2.num, 3);
        assert_eq!(q2.den, 2);

        let q3 = Rational::new(6, -4);
        assert_eq!(q3.num, -3);
        assert_eq!(q3.den, 2);
    }

    #[test]
    fn test_padic_complex_zd_splits_iff_p_1_mod_4() {
        for p in [5u64, 13, 17] {
            let (z, z_bar) = padic_complex_zd_witness(p, 5).unwrap();
            assert_eq!(z.norm_sq(), 0);
            assert!(z.is_primitive_zd_pair(&z_bar).unwrap());
        }
        assert!(padic_complex_zd_witness(3, 4).is_err());
        assert!(padic_complex_zd_witness(7, 4).is_err());
        assert!(hensel_lift_odd_prime_sqrt(-1, 3, 4).is_err());
    }

    #[test]
    fn test_padic_quaternion_zd_splits_for_all_odd_primes() {
        for p in [3u64, 5, 7, 11] {
            let (q, q_bar) = padic_quaternion_zd_witness(p, 5).unwrap();
            assert_eq!(q.norm_sq(), 0);
            assert!(q.is_primitive_zd_pair(&q_bar).unwrap());
        }
        assert!(padic_quaternion_zd_witness(2, 4).is_err());
    }

    #[test]
    fn test_two_adic_quaternion_obstructed_and_octonion_splits() {
        assert!(!has_primitive_quaternion_isotropic_mod_8());
        let (o, o_bar) = two_adic_octonion_zd_witness(16).unwrap();
        assert_eq!(o.modulus(), 1u128 << 16);
        assert_eq!(o.norm_sq(), 0);
        assert!(o.is_primitive_zd_pair(&o_bar).unwrap());
        assert!(two_adic_octonion_zd_witness(2).is_err());
    }

    #[test]
    fn test_hensel_lift_branch_selection_and_p6_tower_dimensions_8_16_32() {
        // Explicit branch selection for both square roots modulo 5^6 = 15625.
        let r_lo = hensel_lift_odd_prime_sqrt_from(1, 1, 5, 6).unwrap();
        let r_hi = hensel_lift_odd_prime_sqrt_from(1, 4, 5, 6).unwrap();
        let m5_6 = 5u128.pow(6);
        assert_eq!(r_lo, 1);
        assert_eq!(r_hi, m5_6 - 1);
        assert_ne!(r_lo, r_hi);
        assert_eq!((r_hi * r_hi) % m5_6, 1);
        assert!(hensel_lift_odd_prime_sqrt_from(1, 2, 5, 6).is_err());

        let pad_i128 = |src: &[u128], len: usize| -> Vec<i128> {
            let mut v = vec![0i128; len];
            for (dst, &s) in v.iter_mut().zip(src.iter()) {
                *dst = s as i128;
            }
            v
        };

        // Lift odd-prime quaternion witnesses to p^6 across D = 4, 8, 16, 32 by zero-padding.
        for p in [3u64, 5, 7] {
            let (q, q_bar) = padic_quaternion_zd_witness(p, 6).unwrap();
            assert_eq!(q.modulus(), (p as u128).pow(6));
            assert!(q.is_primitive_zd_pair(&q_bar).unwrap());

            let c8: [i128; 8] = pad_i128(q.coords(), 8).try_into().unwrap();
            let b8: [i128; 8] = pad_i128(q_bar.coords(), 8).try_into().unwrap();
            let o8 = PadicModPkCd::try_new(p, 6, c8).unwrap();
            let o8_bar = PadicModPkCd::try_new(p, 6, b8).unwrap();
            assert!(o8.is_primitive_zd_pair(&o8_bar).unwrap());

            let c16: [i128; 16] = pad_i128(q.coords(), 16).try_into().unwrap();
            let b16: [i128; 16] = pad_i128(q_bar.coords(), 16).try_into().unwrap();
            let s16 = PadicModPkCd::try_new(p, 6, c16).unwrap();
            let s16_bar = PadicModPkCd::try_new(p, 6, b16).unwrap();
            assert!(s16.is_primitive_zd_pair(&s16_bar).unwrap());

            let c32: [i128; 32] = pad_i128(q.coords(), 32).try_into().unwrap();
            let b32: [i128; 32] = pad_i128(q_bar.coords(), 32).try_into().unwrap();
            let p32 = PadicModPkCd::try_new(p, 6, c32).unwrap();
            let p32_bar = PadicModPkCd::try_new(p, 6, b32).unwrap();
            assert!(p32.is_primitive_zd_pair(&p32_bar).unwrap());
        }

        // Lift 2-adic octonion witness at 2^16 into D = 16 and D = 32.
        let (o2, o2_bar) = two_adic_octonion_zd_witness(16).unwrap();
        let s16_c: [i128; 16] = pad_i128(o2.coords(), 16).try_into().unwrap();
        let s16_b: [i128; 16] = pad_i128(o2_bar.coords(), 16).try_into().unwrap();
        assert!(
            PadicModPkCd::try_new(2, 16, s16_c)
                .unwrap()
                .is_primitive_zd_pair(&PadicModPkCd::try_new(2, 16, s16_b).unwrap())
                .unwrap()
        );
        let p32_c: [i128; 32] = pad_i128(o2.coords(), 32).try_into().unwrap();
        let p32_b: [i128; 32] = pad_i128(o2_bar.coords(), 32).try_into().unwrap();
        assert!(
            PadicModPkCd::try_new(2, 16, p32_c)
                .unwrap()
                .is_primitive_zd_pair(&PadicModPkCd::try_new(2, 16, p32_b).unwrap())
                .unwrap()
        );
    }

    const BALLS: [(u64, u32, u32); 4] = [(2, 4, 1), (3, 3, 1), (3, 3, 2), (5, 2, 1)];

    fn scaled(f: &[i128], factor: i128) -> Vec<i128> {
        f.iter().map(|v| v * factor).collect()
    }

    fn rank_mod_prime(vectors: &[Vec<i128>]) -> usize {
        const Q: i128 = 1_000_000_007;
        let mut rows: Vec<Vec<i128>> = vectors
            .iter()
            .map(|v| v.iter().map(|x| x.rem_euclid(Q)).collect())
            .collect();
        let width = rows.first().map_or(0, Vec::len);
        let mut rank = 0;
        for col in 0..width {
            let Some(pivot) = (rank..rows.len()).find(|&r| rows[r][col] != 0) else {
                continue;
            };
            rows.swap(rank, pivot);
            let inverse = mod_inv_u128(rows[rank][col] as u128, Q as u128).unwrap() as i128;
            let lead: Vec<i128> = rows[rank].iter().map(|x| x * inverse % Q).collect();
            for row in rows.iter_mut().skip(rank + 1) {
                let factor = row[col];
                for (x, l) in row.iter_mut().zip(&lead) {
                    *x = (*x - factor * l).rem_euclid(Q);
                }
            }
            rank += 1;
        }
        rank
    }

    #[test]
    fn test_vladimirov_level_spaces_are_eigenspaces() {
        for (p, n, alpha) in BALLS {
            let ball = VladimirovBall::try_new(p, n, alpha).unwrap();
            let constant = vec![1i128; ball.size()];
            assert_eq!(ball.apply(&constant).unwrap(), vec![0i128; ball.size()]);
            let mut all = vec![constant];
            for j in 1..=n {
                let lambda = ball.eigenvalue(j).unwrap();
                let vectors = ball.level_basis(j).unwrap();
                for f in &vectors {
                    assert_eq!(
                        ball.apply(f).unwrap(),
                        scaled(f, lambda),
                        "p={p} N={n} alpha={alpha} j={j}"
                    );
                }
                let dimension = ((p - 1) * p.pow(j - 1)) as usize;
                assert_eq!(vectors.len(), dimension);
                assert_eq!(rank_mod_prime(&vectors), dimension);
                all.extend(vectors);
            }
            assert_eq!(rank_mod_prime(&all), ball.size());
        }
    }

    #[test]
    fn test_vladimirov_literal_eigenvalues() {
        let ball = VladimirovBall::try_new(3, 3, 1).unwrap();
        for (j, lambda, continuum) in [(1, 27, 3), (2, 99, 9), (3, 315, 27)] {
            assert_eq!(ball.eigenvalue(j).unwrap(), lambda);
            assert_eq!(
                ball.continuum_eigenvalue(j).unwrap(),
                Rational::from_int(continuum)
            );
        }
    }

    #[test]
    fn test_vladimirov_matches_kozyrev_eigenvalue() {
        for (p, n, alpha) in BALLS {
            let ball = VladimirovBall::try_new(p, n, alpha).unwrap();
            for j in 1..=n {
                assert_eq!(
                    ball.continuum_eigenvalue(j).unwrap(),
                    Rational::from_int((p as i64).pow(alpha * j)),
                    "p={p} N={n} alpha={alpha} j={j}"
                );
            }
        }
    }

    #[test]
    fn test_vladimirov_non_eigenvector_controls() {
        let ball = VladimirovBall::try_new(3, 3, 1).unwrap();
        let level_one = ball.level_basis(1).unwrap().swap_remove(0);
        let level_two = ball.level_basis(2).unwrap().swap_remove(0);
        let mixed: Vec<i128> = level_one
            .iter()
            .zip(&level_two)
            .map(|(a, b)| a + b)
            .collect();
        let image = ball.apply(&mixed).unwrap();
        // The spectrum is 0 and the three level eigenvalues.
        assert_ne!(image, scaled(&mixed, 0));
        for j in 1..=3 {
            assert_ne!(image, scaled(&mixed, ball.eigenvalue(j).unwrap()));
        }

        let mut point = vec![0i128; ball.size()];
        point[0] = 1;
        let image = ball.apply(&point).unwrap();
        // An eigenvalue of the indicator of 0 is forced to be (L f)(0).
        assert_ne!(image, scaled(&point, image[0]));
    }

    #[test]
    fn test_vladimirov_error_paths() {
        assert!(VladimirovBall::try_new(1, 3, 1).is_err());
        assert!(VladimirovBall::try_new(4, 3, 1).is_err());
        assert!(VladimirovBall::try_new(3, 0, 1).is_err());
        assert!(VladimirovBall::try_new(3, 3, 0).is_err());
        assert!(VladimirovBall::try_new(3, 30, 1).is_err());
        assert!(VladimirovBall::try_new(3, 3, u32::MAX).is_err());
        assert!(VladimirovBall::try_new(2, 12, 1).is_ok());
        assert!(VladimirovBall::try_new(2, 13, 1).is_err());

        let ball = VladimirovBall::try_new(3, 2, 1).unwrap();
        assert!(ball.eigenvalue(0).is_err());
        assert!(ball.eigenvalue(3).is_err());
        assert!(ball.level_basis(0).is_err());
        assert!(ball.level_basis(3).is_err());
        assert!(ball.continuum_eigenvalue(0).is_err());
        assert!(ball.continuum_eigenvalue(3).is_err());
        assert!(ball.apply(&[0; 8]).is_err());
        let mut huge = vec![0i128; 9];
        huge[0] = i128::MAX;
        huge[1] = i128::MIN;
        assert!(ball.apply(&huge).is_err());

        // 2^63 exceeds i64, the numerator type of Rational.
        let wide = VladimirovBall::try_new(2, 1, 63).unwrap();
        assert!(wide.continuum_eigenvalue(1).is_err());
    }

    #[test]
    fn test_vladimirov_continuum_eigenvalue_reduces_before_scaling() {
        // q (p q - 1) = 5^27 (5^28 - 1) exceeds i128 while q = 5^27 fits i64.
        let ball = VladimirovBall::try_new(5, 1, 27).unwrap();
        assert_eq!(
            ball.continuum_eigenvalue(1).unwrap(),
            Rational::from_int(5i64.pow(27))
        );
    }
}
