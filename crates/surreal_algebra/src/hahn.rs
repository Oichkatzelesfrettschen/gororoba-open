// SPDX-License-Identifier: GPL-2.0-or-later
//! Truncated Hahn-series (Levi-Civita type) coefficients over Q.
//!
//! A [`HahnSeries`] is a finite sum of terms c_q t^q with rational
//! exponents q and rational coefficients c_q, together with an
//! optional truncation order N: terms with exponent >= N are dropped and
//! the series is known only modulo O(t^N). The truncation order is the
//! precision; `None` means the series is exact. These series are a finite
//! window onto the Hahn field Q((t^Q)), an ordered field with the t-adic
//! valuation v (lowest exponent; infinity for zero) whose value group Q is
//! non-Archimedean over Q.
//!
//! # Bounded domain
//!
//! [`Q`] is `Ratio<i128>`: arithmetic is exact while every numerator,
//! denominator and cross product numer * denom of an operation fits in
//! `i128`. An operation that leaves this domain panics with a message
//! naming the operation, in every build profile (see the "# Panics"
//! sections); it never wraps. Use cases beyond the bound need an
//! arbitrary-precision rational type.
//!
//! The scalar extension theorem (C-1504) makes A_n(K) a Cayley-Dickson
//! algebra for any commutative ring K, so [`hahn_cd_multiply`] applies the
//! sign table of [`crate::surreal_cd_multiply`] with Hahn coefficients. On the
//! coordinate valuation tv(x) = min_i v(x_i) and the leading residue
//! in(x) in Q^dim (the t^tv(x) coefficients), the product satisfies
//!
//! ```text
//! tv(xy) >= tv(x) + tv(y),   coefficient of t^(tv(x)+tv(y)) in xy = in(x) in(y)
//! ```
//!
//! so the valuation jump delta_v(x, y) = tv(xy) - tv(x) - tv(y) is
//! non-negative and is positive exactly when the residue product in(x)in(y)
//! vanishes in A_n(Q). Up to dimension 8 the residue algebra is a division
//! algebra over Q, so the jump is 0 on nonzero inputs; from dimension 16 the
//! zero divisors of the residue algebra (C-1520, C-1521) give a positive
//! jump, which is the executable form of the near-zero-divisor suppression
//! that the Archimedean dyadic proxy of [`crate::SurrealDyadic`] only models.
//!
//! Precision rule: for a, b with precisions N_a, N_b and valuations v_a, v_b
//! (the precision stands in for the valuation of a zero series), the product
//! has precision min(N_a + v_b, N_b + v_a), and an exact zero factor gives an
//! exact zero.
//!
//! Censoring rule: a vector's precision bound is the least precision over its
//! coordinates. [`coordinate_valuation`] reports [`Valuation::Finite`] only
//! when the lowest retained exponent lies below that bound. Otherwise every
//! retained term may be cancelled or outranked by a hidden term below the
//! bound, and the report is [`Valuation::AtLeast`] the bound; only an exact
//! zero (no terms, no precision) reports [`Valuation::Infinite`].
//!
//! References: Hahn, "Uber die nichtarchimedischen Groessensysteme" (1907);
//! Levi-Civita, "Sugli infiniti ed infinitesimi attuali quali elementi
//! analitici" (1892-93); Conway, "On Numbers and Games" (1976).

use std::collections::BTreeMap;
use std::ops::{Add, Mul, Neg, Sub};

use cd_kernel::cayley_dickson::cd_basis_mul_sign_iter;
use num_rational::Ratio;

/// Rational scalar used for exponents and coefficients, exact while
/// numerators, denominators and their cross products fit in `i128`.
pub type Q = Ratio<i128>;

fn overflow(op: &str) -> ! {
    panic!(
        "HahnSeries rational overflow in {op}: numerators, denominators and \
         cross products must fit in i128"
    )
}

/// Lowest-terms rational n/d from checked parts, or a named overflow panic.
fn from_parts(op: &str, n: Option<i128>, d: Option<i128>) -> Q {
    match (n, d) {
        (Some(n), Some(d)) if n != i128::MIN && d != i128::MIN => Q::new(n, d),
        _ => overflow(op),
    }
}

fn q_add(a: Q, b: Q) -> Q {
    let n = a.numer().checked_mul(*b.denom()).and_then(|x| {
        b.numer()
            .checked_mul(*a.denom())
            .and_then(|y| x.checked_add(y))
    });
    from_parts("add", n, a.denom().checked_mul(*b.denom()))
}

fn q_sub(a: Q, b: Q) -> Q {
    q_add(a, q_neg(b))
}

fn q_neg(a: Q) -> Q {
    from_parts("neg", a.numer().checked_neg(), Some(*a.denom()))
}

fn q_mul(a: Q, b: Q) -> Q {
    from_parts(
        "mul",
        a.numer().checked_mul(*b.numer()),
        a.denom().checked_mul(*b.denom()),
    )
}

/// Sum of two optional orders, where `None` is infinity.
fn add_opt(a: Option<Q>, b: Option<Q>) -> Option<Q> {
    Some(q_add(a?, b?))
}

/// Minimum of two optional orders, where `None` is infinity.
fn min_opt(a: Option<Q>, b: Option<Q>) -> Option<Q> {
    match (a, b) {
        (None, x) | (x, None) => x,
        (Some(x), Some(y)) => Some(x.min(y)),
    }
}

/// A valuation known only as far as the truncation allows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Valuation {
    /// The exact valuation: a retained term lies below every precision bound.
    Finite(Q),
    /// Every retained term is at or above the precision bound, so the true
    /// valuation of any completion is at least this value.
    AtLeast(Q),
    /// An exact zero: no terms and no truncation.
    Infinite,
}

impl Valuation {
    /// True when the true value is certainly >= `bound`.
    pub fn at_least(&self, bound: &Q) -> bool {
        match self {
            Self::Finite(v) => v >= bound,
            Self::AtLeast(b) => b >= bound,
            Self::Infinite => true,
        }
    }

    /// True when the true value is certainly > `bound`.
    pub fn exceeds(&self, bound: &Q) -> bool {
        match self {
            Self::Finite(v) => v > bound,
            Self::AtLeast(b) => b > bound,
            Self::Infinite => true,
        }
    }
}

/// Truncated Hahn series: finitely many terms c_q t^q modulo O(t^precision).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HahnSeries {
    /// Nonzero coefficients keyed by exponent, all below `precision`.
    terms: BTreeMap<Q, Q>,
    /// Truncation order N; `None` marks an exact series.
    precision: Option<Q>,
}

impl HahnSeries {
    /// The exact zero series.
    pub fn zero() -> Self {
        Self {
            terms: BTreeMap::new(),
            precision: None,
        }
    }

    /// Builds a series from (exponent, coefficient) pairs; equal exponents
    /// add, zero coefficients vanish, and terms at or above `precision` drop.
    ///
    /// # Panics
    ///
    /// Panics when adding equal-exponent coefficients leaves the `i128` domain.
    pub fn from_terms<I>(pairs: I, precision: Option<Q>) -> Self
    where
        I: IntoIterator<Item = (Q, Q)>,
    {
        let mut terms: BTreeMap<Q, Q> = BTreeMap::new();
        for (exp, coeff) in pairs {
            if precision.is_some_and(|n| exp >= n) {
                continue;
            }
            let slot = terms.entry(exp).or_insert_with(|| Q::from_integer(0));
            *slot = q_add(*slot, coeff);
        }
        terms.retain(|_, c| *c != Q::from_integer(0));
        Self { terms, precision }
    }

    /// The exact monomial coeff * t^exp.
    pub fn monomial(coeff: Q, exp: Q) -> Self {
        Self::from_terms([(exp, coeff)], None)
    }

    /// Returns the series known only modulo O(t^precision) at the lower of
    /// its current and the given order.
    pub fn truncated(&self, precision: Q) -> Self {
        let n = min_opt(self.precision, Some(precision));
        Self::from_terms(self.terms.iter().map(|(e, c)| (*e, *c)), n)
    }

    /// Truncation order N, or `None` for an exact series.
    pub fn precision(&self) -> Option<Q> {
        self.precision
    }

    /// True when no term lies below the precision.
    pub fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }

    /// Coefficient of t^exp (zero when absent or at or above the precision).
    pub fn coeff(&self, exp: Q) -> Q {
        self.terms.get(&exp).copied().unwrap_or(Q::from_integer(0))
    }

    /// Terms in increasing exponent order.
    pub fn terms(&self) -> impl Iterator<Item = (Q, Q)> + '_ {
        self.terms.iter().map(|(e, c)| (*e, *c))
    }

    /// Lowest retained exponent, or `None` when no term is retained. A
    /// truncated series with no retained term has valuation at least its
    /// precision; see [`coordinate_valuation`] for the censored report.
    pub fn valuation(&self) -> Option<Q> {
        self.terms.keys().next().copied()
    }

    /// Coefficient of the lowest-exponent term, or `None` for zero.
    pub fn leading_coeff(&self) -> Option<Q> {
        self.terms.values().next().copied()
    }

    /// Valuation of a nonzero series, the precision of a zero one.
    fn order_bound(&self) -> Option<Q> {
        self.valuation().or(self.precision)
    }
}

impl Add for &HahnSeries {
    type Output = HahnSeries;
    /// # Panics
    ///
    /// Panics when a coefficient sum leaves the `i128` domain.
    fn add(self, rhs: &HahnSeries) -> HahnSeries {
        let n = min_opt(self.precision, rhs.precision);
        HahnSeries::from_terms(self.terms().chain(rhs.terms()), n)
    }
}

impl Neg for &HahnSeries {
    type Output = HahnSeries;
    /// # Panics
    ///
    /// Panics when a coefficient numerator is `i128::MIN`.
    fn neg(self) -> HahnSeries {
        HahnSeries {
            terms: self.terms.iter().map(|(e, c)| (*e, q_neg(*c))).collect(),
            precision: self.precision,
        }
    }
}

impl Sub for &HahnSeries {
    type Output = HahnSeries;
    /// # Panics
    ///
    /// Panics when a coefficient difference leaves the `i128` domain.
    fn sub(self, rhs: &HahnSeries) -> HahnSeries {
        self + &(-rhs)
    }
}

impl Mul for &HahnSeries {
    type Output = HahnSeries;
    /// # Panics
    ///
    /// Panics when an exponent sum, coefficient product or precision sum
    /// leaves the `i128` domain.
    fn mul(self, rhs: &HahnSeries) -> HahnSeries {
        let n = min_opt(
            add_opt(self.precision, rhs.order_bound()),
            add_opt(rhs.precision, self.order_bound()),
        );
        let pairs = self.terms().flat_map(|(e1, c1)| {
            rhs.terms()
                .map(move |(e2, c2)| (q_add(e1, e2), q_mul(c1, c2)))
        });
        HahnSeries::from_terms(pairs, n)
    }
}

/// Multiplies two Hahn-coefficient Cayley-Dickson elements of dimension
/// `dim` (a power of two) with the sign table of `surreal_cd_multiply`.
///
/// # Panics
///
/// Panics when `dim` is not a power of two, when either slice length differs
/// from `dim`, or when a coefficient or exponent operation leaves the
/// `i128` domain.
pub fn hahn_cd_multiply(dim: usize, a: &[HahnSeries], b: &[HahnSeries]) -> Vec<HahnSeries> {
    assert!(dim.is_power_of_two());
    assert_eq!(a.len(), dim);
    assert_eq!(b.len(), dim);
    let mut result = vec![HahnSeries::zero(); dim];
    for (p, ap) in a.iter().enumerate() {
        if ap.is_zero() && ap.precision.is_none() {
            continue;
        }
        for (q, bq) in b.iter().enumerate() {
            if bq.is_zero() && bq.precision.is_none() {
                continue;
            }
            let prod = ap * bq;
            let target = p ^ q;
            result[target] = if cd_basis_mul_sign_iter(dim, p, q) == 1 {
                &result[target] + &prod
            } else {
                &result[target] - &prod
            };
        }
    }
    result
}

/// Coordinate valuation tv(x) = min_i v(x_i), censored by the least
/// coordinate precision.
///
/// Returns [`Valuation::Finite`] when the lowest retained exponent lies below
/// every coordinate precision, [`Valuation::AtLeast`] the least precision when
/// it does not, and [`Valuation::Infinite`] for an exact zero vector.
pub fn coordinate_valuation(x: &[HahnSeries]) -> Valuation {
    let bound = x.iter().filter_map(HahnSeries::precision).min();
    let lead = x.iter().filter_map(HahnSeries::valuation).min();
    match (lead, bound) {
        (Some(l), None) => Valuation::Finite(l),
        (Some(l), Some(b)) if l < b => Valuation::Finite(l),
        (_, Some(b)) => Valuation::AtLeast(b),
        (None, None) => Valuation::Infinite,
    }
}

/// Leading residue in(x): the t^tv(x) coefficient of each coordinate.
///
/// Returns `None` unless [`coordinate_valuation`] is finite, since a
/// censored or zero vector has no determined leading coefficients.
pub fn leading_residue(x: &[HahnSeries]) -> Option<Vec<Q>> {
    match coordinate_valuation(x) {
        Valuation::Finite(v) => Some(x.iter().map(|c| c.coeff(v)).collect()),
        _ => None,
    }
}

/// Valuation jump delta_v(x, y) = tv(xy) - tv(x) - tv(y).
///
/// The jump of a true completion is >= 0. An exact zero factor gives
/// [`Valuation::Infinite`]; a factor whose own valuation is censored gives
/// `AtLeast(0)`; a censored product gives `AtLeast` of its bound minus
/// tv(x) + tv(y).
///
/// # Panics
///
/// Panics when an exponent operation leaves the `i128` domain.
pub fn valuation_jump(dim: usize, x: &[HahnSeries], y: &[HahnSeries]) -> Valuation {
    let (tx, ty) = match (coordinate_valuation(x), coordinate_valuation(y)) {
        (Valuation::Infinite, _) | (_, Valuation::Infinite) => return Valuation::Infinite,
        (Valuation::Finite(a), Valuation::Finite(b)) => (a, b),
        _ => return Valuation::AtLeast(Q::from_integer(0)),
    };
    let shift = q_add(tx, ty);
    match coordinate_valuation(&hahn_cd_multiply(dim, x, y)) {
        Valuation::Finite(v) => Valuation::Finite(q_sub(v, shift)),
        Valuation::AtLeast(b) => Valuation::AtLeast(q_sub(b, shift)),
        Valuation::Infinite => Valuation::Infinite,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(n: i128, d: i128) -> Q {
        Q::new(n, d)
    }

    fn zero_q() -> Q {
        Q::from_integer(0)
    }

    /// Element of dimension dim from (index, coefficient, exponent) terms,
    /// every coordinate carrying the given precision.
    fn elem(dim: usize, terms: &[(usize, i128, Q)], prec: Option<Q>) -> Vec<HahnSeries> {
        (0..dim)
            .map(|i| {
                HahnSeries::from_terms(
                    terms
                        .iter()
                        .filter(|t| t.0 == i)
                        .map(|t| (t.2, Q::from_integer(t.1))),
                    prec,
                )
            })
            .collect()
    }

    /// Cayley-Dickson product over Q written without the Hahn type.
    fn q_cd(dim: usize, a: &[Q], b: &[Q]) -> Vec<Q> {
        let mut r = vec![zero_q(); dim];
        for (p, ap) in a.iter().enumerate() {
            for (qi, bq) in b.iter().enumerate() {
                let c = *ap * *bq;
                if cd_basis_mul_sign_iter(dim, p, qi) == 1 {
                    r[p ^ qi] += c;
                } else {
                    r[p ^ qi] -= c;
                }
            }
        }
        r
    }

    fn basis_pair(dim: usize, i: usize, j: usize, s: i128) -> Vec<Q> {
        let mut v = vec![zero_q(); dim];
        v[i] += Q::from_integer(1);
        v[j] += Q::from_integer(s);
        v
    }

    fn all_zero(v: &[Q]) -> bool {
        v.iter().all(|c| *c == zero_q())
    }

    /// Deterministic linear congruential generator.
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self, m: u64) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (self.0 >> 33) % m
        }
        fn exp(&mut self) -> Q {
            q(self.next(9) as i128 - 4, 2)
        }
        fn coeff(&mut self) -> i128 {
            let c = self.next(6) as i128 - 3;
            if c == 0 { 4 } else { c }
        }
        fn element(&mut self, dim: usize, prec: Option<Q>) -> Vec<HahnSeries> {
            loop {
                let mut terms = Vec::new();
                for i in 0..dim {
                    if self.next(2) == 0 {
                        for _ in 0..1 + self.next(3) {
                            terms.push((i, self.coeff(), self.exp()));
                        }
                    }
                }
                let x = elem(dim, &terms, prec);
                if matches!(coordinate_valuation(&x), Valuation::Finite(_)) {
                    return x;
                }
            }
        }
    }

    fn residue_product(dim: usize, x: &[HahnSeries], y: &[HahnSeries]) -> Vec<Q> {
        q_cd(
            dim,
            &leading_residue(x).expect("finite residue"),
            &leading_residue(y).expect("finite residue"),
        )
    }

    #[test]
    fn series_ring_laws_and_precision() {
        let t = HahnSeries::monomial(q(1, 1), q(1, 2));
        let a = HahnSeries::from_terms([(q(0, 1), q(1, 1)), (q(1, 2), q(2, 1))], None);
        let sq = &t * &t;
        assert_eq!(sq.valuation(), Some(q(1, 1)));
        assert_eq!(&a - &a, HahnSeries::zero());
        assert_eq!((&a * &t).valuation(), Some(q(1, 2)));
        let b = a.truncated(q(1, 1));
        assert_eq!(b.precision(), Some(q(1, 1)));
        assert_eq!(b.coeff(q(1, 2)), q(2, 1));
        // O(t^1) * (1 + 2 t^(1/2)) = O(t^1); O(t^1) * t^(1/2) = O(t^(3/2)).
        assert_eq!((&b * &a).precision(), Some(q(1, 1)));
        assert_eq!((&b * &t).precision(), Some(q(3, 2)));
        assert!((&b * &HahnSeries::zero()).precision().is_none());
        let c = b.truncated(q(1, 4));
        assert_eq!(c.coeff(q(1, 2)), zero_q());
        assert_eq!(c.leading_coeff(), Some(q(1, 1)));
    }

    #[test]
    fn jump_vanishes_on_division_algebras() {
        let mut rng = Lcg(0x5eed);
        for n in 1..=3_u32 {
            let dim = 1_usize << n;
            for _ in 0..200 {
                let x = rng.element(dim, Some(q(40, 1)));
                let y = rng.element(dim, Some(q(40, 1)));
                assert_eq!(
                    valuation_jump(dim, &x, &y),
                    Valuation::Finite(zero_q()),
                    "dim {dim}"
                );
            }
        }
    }

    /// Basis pairs (e_i + s e_j)(e_k + s' e_l) with zero product.
    fn zd_pairs(dim: usize) -> Vec<(Vec<Q>, Vec<Q>)> {
        let mut out = Vec::new();
        for i in 1..dim {
            for j in i + 1..dim {
                for s in [1, -1] {
                    let x = basis_pair(dim, i, j, s);
                    for k in 1..dim {
                        for l in k + 1..dim {
                            for s2 in [1, -1] {
                                let y = basis_pair(dim, k, l, s2);
                                if all_zero(&q_cd(dim, &x, &y)) {
                                    out.push((x.clone(), y));
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    }

    fn lift(rng: &mut Lcg, dim: usize, base: &[Q]) -> Vec<HahnSeries> {
        let mut terms: Vec<(usize, i128, Q)> = Vec::new();
        for (i, c) in base.iter().enumerate() {
            if *c != zero_q() {
                terms.push((i, *c.numer(), q(0, 1)));
            }
        }
        for i in 0..dim {
            if rng.next(3) == 0 {
                terms.push((i, rng.coeff(), q(1 + rng.next(4) as i128, 2)));
            }
        }
        elem(dim, &terms, Some(q(40, 1)))
    }

    #[test]
    fn jump_positive_exactly_on_residue_zero_divisors() {
        for (n, anchor) in [(4_u32, (1, 10, 4, 15)), (5, (1, 18, 4, 23))] {
            let dim = 1_usize << n;
            let pairs = zd_pairs(dim);
            let (i, j, k, l) = anchor;
            assert!(
                pairs.iter().any(|(x, y)| {
                    *x == basis_pair(dim, i, j, 1) && *y == basis_pair(dim, k, l, -1)
                }),
                "anchor pair missing at dim {dim}"
            );
            let mut rng = Lcg(0xd1ce + u64::from(n));
            let (mut zero_cases, mut unit_cases) = (0, 0);
            // Lifts of residue zero divisors: positive jump.
            for (x0, y0) in pairs.iter().step_by(97).take(60) {
                let x = lift(&mut rng, dim, x0);
                let y = lift(&mut rng, dim, y0);
                assert!(all_zero(&residue_product(dim, &x, &y)));
                let d = valuation_jump(dim, &x, &y);
                assert!(d.exceeds(&zero_q()), "dim {dim}: {d:?}");
                zero_cases += 1;
            }
            // Random two-term residues: the equivalence in both directions.
            for _ in 0..1500 {
                let x0 = basis_pair(dim, 1 + rng.next(dim as u64 - 1) as usize, 0, 1);
                let y0 = basis_pair(dim, 1 + rng.next(dim as u64 - 1) as usize, 0, 1);
                let x0 = if rng.next(2) == 0 {
                    x0
                } else {
                    basis_pair(
                        dim,
                        1 + rng.next(dim as u64 - 1) as usize,
                        1 + rng.next(dim as u64 - 1) as usize,
                        1 - 2 * rng.next(2) as i128,
                    )
                };
                let x = lift(&mut rng, dim, &x0);
                let y = lift(&mut rng, dim, &y0);
                let d = valuation_jump(dim, &x, &y);
                assert!(d.at_least(&zero_q()));
                let positive = d.exceeds(&zero_q());
                let residue_zero = all_zero(&residue_product(dim, &x, &y));
                assert_eq!(positive, residue_zero, "dim {dim}");
                if residue_zero {
                    zero_cases += 1;
                } else {
                    unit_cases += 1;
                }
            }
            assert!(zero_cases > 0 && unit_cases > 0);
        }
    }

    #[test]
    fn near_zero_divisor_suppression() {
        let dim = 16;
        let x0 = basis_pair(dim, 1, 10, 1);
        let y0 = basis_pair(dim, 4, 15, -1);
        let u = basis_pair(dim, 2, 0, 0); // e_2
        let v = basis_pair(dim, 3, 0, 0); // e_3
        let xu = q_cd(dim, &u, &y0);
        let xv = q_cd(dim, &x0, &v);
        let uv = q_cd(dim, &u, &v);
        assert!(!all_zero(&xu) && !all_zero(&xv));
        let series = |base: &[Q], e: Q| -> Vec<HahnSeries> {
            base.iter()
                .map(|c| HahnSeries::from_terms([(e, *c)], None))
                .collect()
        };
        let add_series = |l: Vec<HahnSeries>, r: Vec<HahnSeries>| -> Vec<HahnSeries> {
            l.iter().zip(r.iter()).map(|(a, b)| a + b).collect()
        };
        for (a, b) in [(q(1, 2), q(3, 2)), (q(3, 2), q(1, 2)), (q(1, 1), q(1, 1))] {
            let x = add_series(series(&x0, q(0, 1)), series(&u, a));
            let y = add_series(series(&y0, q(0, 1)), series(&v, b));
            let direct = {
                let p1 = series(&xu, a);
                let p2 = series(&xv, b);
                let p3 = series(&uv, a + b);
                add_series(add_series(p1, p2), p3)
            };
            let prod = hahn_cd_multiply(dim, &x, &y);
            assert_eq!(prod, direct);
            let m = a.min(b);
            let lead: Vec<Q> = if a < b {
                xu.clone()
            } else if b < a {
                xv.clone()
            } else {
                xu.iter().zip(xv.iter()).map(|(p, r)| *p + *r).collect()
            };
            let Valuation::Finite(tv) = coordinate_valuation(&prod) else {
                panic!("nonzero exact product has a finite valuation");
            };
            if all_zero(&lead) {
                assert!(tv > m);
            } else {
                assert_eq!(tv, m);
                assert_eq!(leading_residue(&prod), Some(lead));
            }
            assert_eq!(valuation_jump(dim, &x, &y), Valuation::Finite(tv));
        }
    }

    #[test]
    fn exact_zero_pair_survives() {
        let dim = 16;
        let x = elem(dim, &[(1, 1, q(0, 1)), (10, 1, q(0, 1))], None);
        let y = elem(dim, &[(4, 1, q(0, 1)), (15, -1, q(0, 1))], None);
        let p = hahn_cd_multiply(dim, &x, &y);
        assert!(p.iter().all(|c| c.is_zero() && c.precision().is_none()));
        assert_eq!(valuation_jump(dim, &x, &y), Valuation::Infinite);
        assert_eq!(coordinate_valuation(&p), Valuation::Infinite);
        assert_eq!(leading_residue(&p), None);
    }

    #[test]
    fn arc_through_pathion_zero_divisor() {
        let dim = 32;
        let x0 = basis_pair(dim, 1, 18, 1);
        let y0 = basis_pair(dim, 4, 23, -1);
        assert!(all_zero(&q_cd(dim, &x0, &y0)));
        // x1 in the left annihilator of y0, y1 in the right annihilator of x0,
        // chosen so that x1 y1 != 0.
        let mut found = None;
        let cands: Vec<Vec<Q>> = (1..dim)
            .flat_map(|i| {
                std::iter::once(basis_pair(dim, i, 0, 0)).chain(
                    (i + 1..dim)
                        .flat_map(move |j| [basis_pair(dim, i, j, 1), basis_pair(dim, i, j, -1)]),
                )
            })
            .collect();
        'outer: for x1 in cands.iter().filter(|c| all_zero(&q_cd(dim, c, &y0))) {
            for y1 in cands.iter().filter(|c| all_zero(&q_cd(dim, &x0, c))) {
                if !all_zero(&q_cd(dim, x1, y1)) {
                    found = Some((x1.clone(), y1.clone()));
                    break 'outer;
                }
            }
        }
        let (x1, y1) = found.expect("kernel pair with x1 y1 != 0");
        let lin = |a: &[Q], e: Q, b: &[Q]| -> Vec<HahnSeries> {
            a.iter()
                .zip(b.iter())
                .map(|(c0, c1)| HahnSeries::from_terms([(q(0, 1), *c0), (e, *c1)], None))
                .collect()
        };
        let x = lin(&x0, q(1, 1), &x1);
        let y = lin(&y0, q(1, 1), &y1);
        let expected = q_cd(dim, &x1, &y1);
        let prod = hahn_cd_multiply(dim, &x, &y);
        for (c, e) in prod.iter().zip(expected.iter()) {
            assert_eq!(c.coeff(q(0, 1)), zero_q());
            assert_eq!(c.coeff(q(1, 1)), zero_q());
            assert_eq!(c.coeff(q(2, 1)), *e);
            assert_eq!(c.terms().count(), usize::from(*e != zero_q()));
        }
        assert_eq!(valuation_jump(dim, &x, &y), Valuation::Finite(q(2, 1)));

        // Truncated at order 2 the t^2 term is censored: the jump is only
        // known to be at least 2. At order 3 the term is retained.
        let cut = |v: &[HahnSeries], n: i128| -> Vec<HahnSeries> {
            v.iter().map(|c| c.truncated(q(n, 1))).collect()
        };
        let (x2, y2) = (cut(&x, 2), cut(&y, 2));
        assert_eq!(valuation_jump(dim, &x2, &y2), Valuation::AtLeast(q(2, 1)));
        assert_eq!(leading_residue(&hahn_cd_multiply(dim, &x2, &y2)), None);
        let (x3, y3) = (cut(&x, 3), cut(&y, 3));
        assert_eq!(valuation_jump(dim, &x3, &y3), Valuation::Finite(q(2, 1)));
    }

    #[test]
    fn censored_vector_valuation_uses_every_coordinate_precision() {
        let hidden = HahnSeries::from_terms([], Some(q(5, 1)));
        let known = HahnSeries::monomial(q(1, 1), q(10, 1));
        let v = [known.clone(), hidden];
        assert_eq!(coordinate_valuation(&v), Valuation::AtLeast(q(5, 1)));
        assert_eq!(leading_residue(&v), None);
        assert!(!coordinate_valuation(&v).exceeds(&q(5, 1)));
        assert!(coordinate_valuation(&v).at_least(&q(5, 1)));
        let w = [known, HahnSeries::from_terms([], Some(q(11, 1)))];
        assert_eq!(coordinate_valuation(&w), Valuation::Finite(q(10, 1)));
        assert_eq!(leading_residue(&w), Some(vec![q(1, 1), zero_q()]));
    }

    #[test]
    #[should_panic(expected = "HahnSeries rational overflow in mul")]
    fn overflow_panics_with_named_operation() {
        let big = HahnSeries::monomial(Q::from_integer(i128::MAX / 2 + 1), q(0, 1));
        let _ = &big * &big;
    }

    #[test]
    #[should_panic(expected = "HahnSeries rational overflow in add")]
    fn overflow_in_sum_panics() {
        let big = Q::from_integer(i128::MAX);
        let _ = HahnSeries::from_terms([(q(0, 1), big), (q(0, 1), big)], None);
    }
}
