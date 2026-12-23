// SPDX-License-Identifier: GPL-2.0-or-later
//! Congruences and the product formula of the j-function coefficients, in exact integers.
//!
//! `J(q) = j(q) - 744 = q^-1 + sum c(n) q^n` comes from `E4^3 / Delta`. For `n = p^a m`
//! with `a >= 1` and `p` prime to `m`, `c(n)` is divisible by `p` to the power
//!
//! ```text
//! 3a + 8 (p = 2),  2a + 3 (p = 3),  a + 1 (p = 5),  a (p = 7),  a (p = 11).
//! ```
//!
//! For `p = 2` and odd `m` Kolberg's congruence (stated in 1962, equation 1.6) fixes the next bits,
//!
//! ```text
//! c(2^a m) = -2^(3a + 8) 3^(a - 1) sigma_7(m)  mod 2^(3a + 13).
//! ```
//!
//! and for odd `n` his equations 1.10 to 1.12 fix the lowest bits,
//!
//! ```text
//! c(n) = 20 sigma_7(n) mod 2^7 (n = 1 mod 8),  sigma_1(n) / 2 mod 2^3 (n = 3 mod 8),
//! c(n) = -12 sigma_7(n) mod 2^8 (n = 5 mod 8).
//! ```
//!
//! Every even `n` therefore has `2^11 | c(n)`. Divisibility of `c(n)` by a Cayley-Dickson
//! dimension `2^k` is a property of the modular function, which these congruences decide for
//! even `n` up to `k = 16`: it gives no evidence for a map between the tower and the
//! Monster.
//!
//! # References
//!
//! - Lehner (1949), "Divisibility properties of the Fourier coefficients of the modular
//!   invariant j(tau)" and "Further congruence properties of the Fourier coefficients of
//!   the modular invariant j(tau)", Amer. J. Math. 71
//! - Kolberg (1962), "Congruences for the coefficients of the modular invariant j(tau)",
//!   Math. Scand. 10; the congruences modulo powers of 2 are proved in his "Congruences for
//!   the coefficients of the modular invariant j(tau) modulo powers of 2", Univ. Bergen
//!   Arb. naturv. r. 1961
//! - Atkin (1967), "Proof of a conjecture of Ramanujan", Glasgow Math. J. 8 (p = 11)
//! - Borcherds (1992), "Monstrous moonshine and monstrous Lie superalgebras", Invent.
//!   Math. 109

use num_bigint::BigInt;

/// `sigma_e(k)`, the sum of the `e`-th powers of the divisors of `k`.
fn divisor_power_sum(k: usize, e: u32) -> BigInt {
    (1..=k)
        .filter(|d| k.is_multiple_of(*d))
        .map(|d| BigInt::from(d).pow(e))
        .sum()
}

/// `c(0), c(1), ..., c(n)` of `J = j - 744`, with `c(0) = 0`.
pub fn j_coefficients(n: usize) -> Vec<BigInt> {
    let len = n + 2;
    let mut e4 = vec![BigInt::from(1)];
    e4.extend((1..len).map(|k| divisor_power_sum(k, 3) * 240));
    // prod (1 - q^k)^-24 satisfies k a(k) = 24 sum_{i=1..k} sigma_1(i) a(k - i).
    let sigma: Vec<BigInt> = (0..len).map(|k| divisor_power_sum(k, 1)).collect();
    let mut inverse = vec![BigInt::from(1)];
    for k in 1..len {
        let sum: BigInt = (1..=k).map(|i| &sigma[i] * &inverse[k - i]).sum();
        inverse.push(sum * 24 / k);
    }
    let square = multiply(&e4, &e4);
    let mut j = multiply(&multiply(&square, &e4), &inverse);
    j.remove(0);
    j[0] -= 744;
    j
}

/// Product of two power series of equal length, truncated to that length.
fn multiply(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    (0..a.len())
        .map(|k| (0..=k).map(|i| &a[i] * &b[k - i]).sum())
        .collect()
}

/// The exponent `e` with `p^e | c(n)` given by the congruences of the module text; 0 when
/// `p` does not divide `n` or lies outside {2, 3, 5, 7, 11}.
pub fn congruence_exponent(p: u32, n: usize) -> u32 {
    let mut a = 0;
    let mut m = n;
    while p > 1 && m > 0 && m.is_multiple_of(p as usize) {
        m /= p as usize;
        a += 1;
    }
    match (a, p) {
        (0, _) => 0,
        (_, 2) => 3 * a + 8,
        (_, 3) => 2 * a + 3,
        (_, 5) => a + 1,
        (_, 7 | 11) => a,
        _ => 0,
    }
}

/// The first `(a, b)` with `a, b <= degree` at which the coefficients of `p^a q^b` differ in
///
/// ```text
/// prod_{m, n >= 1} (1 - p^m q^n)^c(mn) = 1 - sum_{a, b >= 1} c(a + b - 1) p^a q^b.
/// ```
///
/// This is the denominator identity of the monster Lie algebra,
/// `p^-1 prod_{m >= 1, n} (1 - p^m q^n)^c(mn) = J(p) - J(q)`, divided by its factor
/// `m = 1, n = -1`. `c` holds `c(0)` to `c(degree^2)`. The check reads `c(mn)` for
/// `m, n <= degree` and `c(k)` for `k < 2 * degree`; `c(0) = 0` is taken for granted, and a
/// change of any other entry stays unseen.
///
/// # Panics
///
/// When `c` is shorter than `degree^2 + 1`.
pub fn product_formula_defect(c: &[BigInt], degree: usize) -> Option<(usize, usize)> {
    assert!(
        c.len() > degree * degree,
        "coefficients to {}",
        degree * degree
    );
    let zero = BigInt::from(0);
    let mut product = vec![vec![zero.clone(); degree + 1]; degree + 1];
    product[0][0] = BigInt::from(1);
    for m in 1..=degree {
        for n in 1..=degree {
            let mut next = product.clone();
            let mut binomial = BigInt::from(1);
            for k in 1..=degree / m.max(n) {
                binomial = binomial * (k - 1 - &c[m * n]) / k;
                for a in k * m..=degree {
                    for b in k * n..=degree {
                        next[a][b] += &binomial * &product[a - k * m][b - k * n];
                    }
                }
            }
            product = next;
        }
    }
    for (a, row) in product.iter().enumerate() {
        for (b, value) in row.iter().enumerate() {
            let right = match (a, b) {
                (0, 0) => BigInt::from(1),
                (0, _) | (_, 0) => zero.clone(),
                _ => -&c[a + b - 1],
            };
            if *value != right {
                return Some((a, b));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::moonshine::{J_COEFFICIENTS, J_COEFFICIENTS_VALID, MONSTER_REP_DIMENSIONS};

    const TERMS: usize = 512;

    fn divides(p: u32, e: u32, c: &BigInt) -> bool {
        c % BigInt::from(p).pow(e) == BigInt::from(0)
    }

    #[test]
    fn test_series_matches_the_tabulated_coefficients() {
        let c = j_coefficients(14);
        assert_eq!(c[0], BigInt::from(0));
        for (n, &value) in J_COEFFICIENTS[..J_COEFFICIENTS_VALID].iter().enumerate() {
            assert_eq!(c[n + 1], BigInt::from(value));
        }
        assert!(c[13] <= BigInt::from(u64::MAX) && c[14] > BigInt::from(u64::MAX));
    }

    #[test]
    fn test_congruences_hold_to_512_and_are_sharp_at_prime_powers() {
        let c = j_coefficients(TERMS);
        for p in [2, 3, 5, 7, 11] {
            for (n, value) in c.iter().enumerate().skip(1) {
                assert!(
                    divides(p, congruence_exponent(p, n), value),
                    "p = {p}, n = {n}"
                );
            }
            let mut n = p as usize;
            while n <= TERMS {
                let next = congruence_exponent(p, n) + 1;
                assert!(!divides(p, next, &c[n]), "p = {p}, n = {n}");
                n *= p as usize;
            }
        }
    }

    /// `sigma_7(3) = 4 * 547` gives `c(6)` the valuation 13, and `sigma_7(1) = 1` gives
    /// `c(2^a)` the valuation `3a + 8`.
    #[test]
    fn test_kolberg_congruence_holds_to_512() {
        let c = j_coefficients(TERMS);
        for (n, value) in c.iter().enumerate().skip(2).step_by(2) {
            let a = n.trailing_zeros();
            let m = n >> a;
            let sigma = divisor_power_sum(m, 7);
            let term = (sigma * BigInt::from(3).pow(a - 1)) << (3 * a + 8);
            assert!(divides(2, 3 * a + 13, &(value + term)), "n = {n}");
        }
    }

    /// `v2(c(2^a m)) = 3a + 8 + v2(sigma_7(m))` for odd `m`: the congruence above implies it
    /// for `v2(sigma_7(m)) < 5`. Beyond that, first at `n = 42`, it is an observation.
    #[test]
    fn test_valuation_at_even_indices_to_512() {
        let c = j_coefficients(TERMS);
        for (n, value) in c.iter().enumerate().skip(2).step_by(2) {
            let a = n.trailing_zeros();
            let exponent =
                3 * u64::from(a) + 8 + divisor_power_sum(n >> a, 7).trailing_zeros().unwrap_or(0);
            assert_eq!(value.trailing_zeros(), Some(exponent), "n = {n}");
        }
    }

    #[test]
    fn test_kolberg_congruences_for_odd_indices_hold_to_512() {
        let c = j_coefficients(TERMS);
        for (n, value) in c.iter().enumerate() {
            let sigma = divisor_power_sum(n, 7);
            let holds = match n % 8 {
                1 => divides(2, 7, &(value - sigma * 20)),
                3 => divides(2, 4, &(value * 2 - divisor_power_sum(n, 1))),
                5 => divides(2, 8, &(value + sigma * 12)),
                _ => true,
            };
            assert!(holds, "n = {n}");
        }
    }

    /// The congruence depends on the index: read one place further, it fails for each prime.
    #[test]
    fn test_shifted_index_breaks_each_congruence() {
        let c = j_coefficients(TERMS);
        for p in [2, 3, 5, 7, 11] {
            assert!(
                (1..TERMS).any(|n| !divides(p, congruence_exponent(p, n), &c[n + 1])),
                "p = {p}"
            );
        }
    }

    #[test]
    fn test_tower_dimensions_to_2048_divide_every_even_coefficient() {
        let c = j_coefficients(TERMS);
        for n in (2..=TERMS).step_by(2) {
            assert!(divides(2, 11, &c[n]), "n = {n}");
        }
        assert!(divides(2, 2, &c[1]) && !divides(2, 3, &c[1]));
    }

    #[test]
    fn test_product_formula_to_degree_12() {
        let mut c = j_coefficients(144);
        assert_eq!(product_formula_defect(&c, 12), None);
        for n in [1, 12, 132, 144] {
            c[n] -= 1;
            assert!(product_formula_defect(&c, 12).is_some(), "c({n})");
            c[n] += 1;
        }
    }

    /// Modulo 2, `E4 = 1` and `Delta = sum q^((2k + 1)^2)`, so `J` has exponents -1 mod 8.
    #[test]
    fn test_odd_coefficients_have_index_seven_modulo_eight() {
        let c = j_coefficients(TERMS);
        for (n, value) in c.iter().enumerate().skip(1) {
            assert!(n % 8 == 7 || divides(2, 1, value), "n = {n}");
        }
        assert!(!divides(2, 1, &c[7]));
    }

    /// Weight 2 of the moonshine module: 300 = dim Sym^2 of the 24-dimensional space, half
    /// of the 196560 minimal vectors of the Leech lattice, and 24 * 2^12 twisted states.
    #[test]
    fn test_weight_two_dimension_splits_into_untwisted_and_twisted_parts() {
        let leech_min = gororoba_algebra::construction::leech_lattice::theta_series_coefficient(4)
            .expect("Leech lattice minimal shell count for norm 4");
        assert_eq!(leech_min, 196_560);
        let untwisted: u64 = 24 * 25 / 2 + leech_min / 2;
        let twisted: u64 = 24 << 12;
        assert_eq!((untwisted, twisted), (98_580, 98_304));
        assert_eq!(untwisted + twisted, J_COEFFICIENTS[0]);
        assert_eq!(untwisted + twisted, 1 + MONSTER_REP_DIMENSIONS[1]);
    }

    /// Cross-check the Borcherds Monster Lie algebra root multiplicities `c(m * n)` on `II_{1,1}`
    /// against the exact `j_coefficients` series, the Leech theta-series table, and the live
    /// octonionic Wilson Leech minimal-shell computation (`196,560`).
    #[test]
    fn test_borcherds_root_system_ties_j_series_and_leech_griess_dimension() {
        use gororoba_algebra::{
            construction::octonion_integers::wilson_octonionic_leech_minimal_shell,
            lie::kac_moody::{BorcherdsMonsterRootSystem, BorcherdsRoot},
        };

        let c_big = j_coefficients(12);
        let c_u128: Vec<u128> = c_big
            .iter()
            .map(|v| v.try_into().expect("c(n) fits in u128 for n <= 12"))
            .collect();
        let monster = BorcherdsMonsterRootSystem::from_j_coefficients(c_u128);

        assert_eq!(
            monster.root_multiplicity(BorcherdsRoot::real_simple_root()),
            Some(1)
        );
        let wilson_shell = wilson_octonionic_leech_minimal_shell(1).total() as u128;
        let theta_shell = gororoba_algebra::construction::leech_lattice::theta_series_coefficient(4)
            .expect("Leech lattice minimal shell count for norm 4")
            as u128;
        assert_eq!(wilson_shell, 196_560);
        assert_eq!(wilson_shell, theta_shell);
        let griess_dim = 24 * 25 / 2 + wilson_shell / 2 + (24u128 << 12);
        assert_eq!(
            monster.root_multiplicity(BorcherdsRoot::new(1, 1)),
            Some(griess_dim)
        );
        assert_eq!(
            monster.root_multiplicity(BorcherdsRoot::new(2, 3)),
            monster.root_multiplicity(BorcherdsRoot::new(1, 6))
        );
    }
}
