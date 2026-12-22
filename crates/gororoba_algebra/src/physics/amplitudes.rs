//! Stripped single-minus gluon tree amplitudes in the half-collinear regime.
//!
//! Guevara, Lupsasca, Skinner, Strominger and Weil, arXiv:2602.12176. Each momentum is a
//! real two-vector `(omega, omega z)`, the vectors sum to 0, and
//! `[i j] = omega_i omega_j (z_i - z_j)` (equation 5). The amplitude is an integer, constant
//! on the chambers cut out by the brackets of partial sums; reversing the sign of the
//! bracket multiplies it by `(-1)^n`.
//!
//! `stripped_amplitude` evaluates the Berends-Giele recursion of the paper (equations 18
//! to 22) in exact integers. `evaluate_r1_closed_form` is its product formula (equation
//! 39), which holds in the region R1 with `omega_1 < 0` and every other `omega_a > 0`. The
//! tests compare the two with each other and with equations 29 to 31.

/// The product formula for the amplitude in the region R1.
///
/// The amplitude A_n is given by:
/// A_n = (1 / 2^(n-2)) * Product_{m=2}^{n-1} ( sg_{m, m+1} + sg_{1, 2...m} )
///
/// Each factor (sg + sg) is either -2, 0, or 2.
/// Divided by 2, it is -1, 0, 1.
/// The product is thus an integer (or 0).
/// The prefactor 1/2^(n-2) exactly cancels the 2^(n-2) from the terms.
///
/// Input:
/// - n: number of gluons
/// - adj_signs: slice of signs s_{m, m+1} for m=2..n-1. Length n-2.
/// - cumul_signs: slice of signs s_{1, 2..m} for m=2..n-1. Length n-2.
///
/// Returns the amplitude value (-1, 0, 1).
pub fn evaluate_r1_closed_form(n: usize, adj_signs: &[i8], cumul_signs: &[i8]) -> i8 {
    if n < 3 {
        return 0; // Amplitude defined for n >= 3 (though formula says m=2..n-1, so for n=3 loop runs m=2..2)
    }

    // Check lengths
    if adj_signs.len() != n - 2 || cumul_signs.len() != n - 2 {
        // Invalid input
        return 0;
    }

    let mut result = 1;

    for i in 0..(n - 2) {
        let s_adj = adj_signs[i];
        let s_cum = cumul_signs[i];

        let term = s_adj + s_cum;

        // Term is -2, 0, or 2.
        // Divide by 2: -1, 0, 1.
        let factor = term / 2;

        result *= factor;

        if result == 0 {
            return 0;
        }
    }

    result
}

/// Statistics for an amplitude chamber.
#[derive(Debug, Clone)]
pub struct ChamberStats {
    pub adj_signs: Vec<i8>,
    pub cumul_signs: Vec<i8>,
    pub amplitude: i8,
    pub imbalance: f64,
}

/// Enumerates every assignment of the 2(n-2) signs and returns its statistics.
///
/// The signs are treated as free. Momenta satisfy more relations: in R1 at least one `m`
/// has `cumul_signs[m] = adj_signs[m]`, so the 2^(n-2) assignments of imbalance 1 belong
/// to no momenta. The counts are counts of assignments and give no frequency of kinematic
/// chambers.
///
/// Proof: in R1 the adjacent sign is that of `s_m - s_(m+1)` for the slopes
/// `s_a = y_a / omega_a`, and the partial-sum sign is that of `L_m - R_m`, the mean slopes
/// (weights `omega_a`) of `2..m` and `m+1..n`. Let `s_k` be the largest slope. For `k = 2` or
/// `k = n` the two signs agree at that end. Otherwise opposite signs at `k-1` and `k` give
/// `R_k <= R_(k-1) < L_(k-1) <= L_k < R_k`.
pub fn enumerate_chambers(n: usize) -> Vec<ChamberStats> {
    if n < 3 {
        return Vec::new();
    }
    let num_pairs = n - 2;
    let total_chambers = 1 << (2 * num_pairs);

    let mut stats = Vec::with_capacity(total_chambers);

    for i in 0..total_chambers {
        let mut adj = Vec::with_capacity(num_pairs);
        let mut cum = Vec::with_capacity(num_pairs);

        for j in 0..num_pairs {
            // bits 2j and 2j+1
            let adj_bit = (i >> (2 * j)) & 1;
            let cum_bit = (i >> (2 * j + 1)) & 1;

            adj.push(if adj_bit == 1 { 1 } else { -1 });
            cum.push(if cum_bit == 1 { 1 } else { -1 });
        }

        let amplitude = evaluate_r1_closed_form(n, &adj, &cum);
        let imbalance = compute_sign_graph_imbalance(&adj, &cum);

        stats.push(ChamberStats {
            adj_signs: adj,
            cumul_signs: cum,
            amplitude,
            imbalance,
        });
    }

    stats
}

/// Compute sign graph imbalance index.
///
/// Measures the inconsistency in the sign assignment.
/// For the amplitude to be non-zero, all factors must be non-zero.
/// This implies s_adj == s_cum for all m.
/// If they differ, the factor is 0.
///
/// Imbalance = fraction of zero factors.
pub fn compute_sign_graph_imbalance(adj_signs: &[i8], cumul_signs: &[i8]) -> f64 {
    let len = adj_signs.len().min(cumul_signs.len());
    if len == 0 {
        return 0.0;
    }

    let mut zero_count = 0;
    for i in 0..len {
        if adj_signs[i] + cumul_signs[i] == 0 {
            zero_count += 1;
        }
    }

    zero_count as f64 / len as f64
}

/// Largest number of momenta accepted; the recursion visits 2^(n-2) partitions or more.
pub const MAX_GLUONS: usize = 24;

/// Largest component accepted: 24 of them sum below 2^31, so a bracket stays below 2^63.
pub const MAX_COMPONENT: i64 = 1 << 26;

fn check_bounds(momenta: &[[i64; 2]]) {
    assert!(
        momenta.len() <= MAX_GLUONS,
        "more than {MAX_GLUONS} momenta"
    );
    assert!(
        momenta
            .iter()
            .flatten()
            .all(|c| c.unsigned_abs() <= MAX_COMPONENT.unsigned_abs()),
        "momentum component above {MAX_COMPONENT}"
    );
}

/// `[a b]` for two momenta `(omega, omega z)`: `omega_a omega_b (z_a - z_b)`.
fn bracket(a: [i64; 2], b: [i64; 2]) -> i64 {
    a[1] * b[0] - a[0] * b[1]
}

fn add(a: [i64; 2], b: [i64; 2]) -> [i64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

/// The vertex `V` and its conjugate for a list of block momenta: the products over the
/// cuts `k` of `sg[k, k+1]`, kept where the sign of the bracket of the two partial sums is
/// opposite (`V`) or equal (conjugate) to it. `None` on a wall, where a bracket vanishes.
fn vertices(blocks: &[[i64; 2]]) -> Option<(i64, i64)> {
    let mut right = blocks.iter().skip(1).copied().fold([0, 0], add);
    let mut left = blocks[0];
    let (mut v, mut conjugate) = (1, 1);
    for pair in blocks.windows(2) {
        let adjacent = bracket(pair[0], pair[1]).signum();
        let partial = bracket(left, right).signum();
        if adjacent == 0 || partial == 0 {
            return None;
        }
        if adjacent == partial {
            v = 0;
            conjugate *= adjacent;
        } else {
            v *= adjacent;
            conjugate = 0;
        }
        left = add(left, pair[1]);
        right = [right[0] - pair[1][0], right[1] - pair[1][1]];
    }
    Some((v, conjugate))
}

/// The sum over the ordered partitions of `momenta` into at least `parts` consecutive
/// blocks of `vertex(blocks)` times the preamplitudes of the blocks.
fn partition_sum(momenta: &[[i64; 2]], parts: u32, vertex: fn((i64, i64)) -> i64) -> Option<i64> {
    let cuts = momenta.len() - 1;
    let mut total = 0;
    for mask in 0u32..1 << cuts {
        if mask.count_ones() + 1 < parts {
            continue;
        }
        let mut blocks = Vec::new();
        let mut weight = 1;
        let mut start = 0;
        for end in 1..=momenta.len() {
            if end == momenta.len() || mask >> (end - 1) & 1 == 1 {
                let block = &momenta[start..end];
                weight *= preamplitude(block)?;
                blocks.push(block.iter().copied().fold([0, 0], add));
                start = end;
            }
        }
        if weight != 0 {
            total += weight * vertex(vertices(&blocks)?);
        }
    }
    Some(total)
}

fn preamplitude(momenta: &[[i64; 2]]) -> Option<i64> {
    match momenta.len() {
        1 => Some(1),
        2 => Some(0),
        _ => partition_sum(momenta, 3, |(v, _)| v).map(|sum| -sum),
    }
}

/// The stripped amplitude of the momenta `1, ..., n`, with the minus helicity on the first,
/// by the recursion of arXiv:2602.12176, equations 18 to 22.
///
/// `None` when fewer than three momenta are given, when they do not sum to 0, or when a
/// bracket that the recursion reads vanishes. A partition whose weight is already 0 reads
/// none of its own brackets, so some walls give `Some`. The value is the same on both sides
/// of such a wall: by induction on the block length each factor that is read is constant near
/// the point, so the weight stays 0.
///
/// # Panics
///
/// For more than `MAX_GLUONS` momenta or a component above `MAX_COMPONENT` in absolute
/// value. Within the bounds every bracket fits `i64`; the sum over partitions, with every
/// sign aligned, stays below 2^32.
pub fn stripped_amplitude(momenta: &[[i64; 2]]) -> Option<i64> {
    check_bounds(momenta);
    if momenta.len() < 3 || momenta.iter().copied().fold([0, 0], add) != [0, 0] {
        return None;
    }
    partition_sum(&momenta[1..], 1, |(v, conjugate)| v - conjugate).map(|sum| -sum)
}

/// The signs `sg[m, m+1]` and `sg[1, 2 + ... + m]` for `m = 2..n-1`, the arguments of
/// `evaluate_r1_closed_form`. `None` for fewer than three momenta, for a nonzero sum or on
/// a wall. The caller decides whether the momenta lie in R1.
///
/// # Panics
///
/// Under the bounds of `stripped_amplitude`.
pub fn region_one_signs(momenta: &[[i64; 2]]) -> Option<(Vec<i8>, Vec<i8>)> {
    check_bounds(momenta);
    if momenta.len() < 3 || momenta.iter().copied().fold([0, 0], add) != [0, 0] {
        return None;
    }
    let mut partial = [0, 0];
    let mut signs = (Vec::new(), Vec::new());
    for pair in momenta[1..].windows(2) {
        partial = add(partial, pair[0]);
        let adjacent = bracket(pair[0], pair[1]).signum() as i8;
        let cumulative = bracket(momenta[0], partial).signum() as i8;
        if adjacent == 0 || cumulative == 0 {
            return None;
        }
        signs.0.push(adjacent);
        signs.1.push(cumulative);
    }
    Some(signs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::prelude::*;
    use rand_chacha::ChaCha8Rng;
    use std::collections::BTreeSet;

    const SAMPLES: usize = 400;

    /// `n` momenta that sum to 0; in the region R1 when `region_one` is set.
    fn sample(rng: &mut ChaCha8Rng, n: usize, region_one: bool) -> Vec<[i64; 2]> {
        let low = if region_one { 1 } else { -60 };
        let rest: Vec<[i64; 2]> = (1..n)
            .map(|_| [rng.random_range(low..=60), rng.random_range(-60..=60)])
            .collect();
        let total = rest.iter().copied().fold([0, 0], add);
        let mut momenta = vec![[-total[0], -total[1]]];
        momenta.extend(rest);
        momenta
    }

    /// The sign of `omega_a omega_b (z_a - z_b)`, written apart from `bracket`.
    fn sg(a: [i64; 2], b: [i64; 2]) -> i64 {
        (i128::from(a[1]) * i128::from(b[0]) - i128::from(a[0]) * i128::from(b[1])).signum() as i64
    }

    /// Two gluons of unit frequency with `z_1 = 1 > z_2 = 0` have `sg_12 = 1`, so the
    /// three-point amplitude is 1 (equation 29).
    #[test]
    fn test_bracket_orientation() {
        assert_eq!(stripped_amplitude(&[[1, 1], [1, 0], [-2, -1]]), Some(1));
    }

    #[test]
    fn test_walls_and_invalid_lists_give_none() {
        let wall = [[1, 0], [2, 0], [1, 1], [-4, -1]];
        let open_sum = [[1, 0], [0, 1], [1, 1]];
        for p in [&wall[..], &open_sum[..], &wall[..2], &[]] {
            assert_eq!(stripped_amplitude(p), None, "{p:?}");
            assert_eq!(region_one_signs(p), None, "{p:?}");
        }
    }

    /// Equation 31, the eight terms of the five-point amplitude, for arbitrary momenta.
    #[test]
    fn test_recursion_gives_the_five_point_amplitude() {
        let mut rng = ChaCha8Rng::seed_from_u64(8);
        let mut values = BTreeSet::new();
        for _ in 0..10 * SAMPLES {
            let p = sample(&mut rng, 5, false);
            let Some(a) = stripped_amplitude(&p) else {
                continue;
            };
            let s = |i: usize, j: usize| sg(p[i - 1], p[j - 1]);
            let sum = |i: usize, j: usize| add(p[i - 1], p[j - 1]);
            let (s1_23, s2_34) = (sg(p[0], sum(2, 3)), sg(p[1], sum(3, 4)));
            let (s12_3, s23_4) = (sg(sum(1, 2), p[2]), sg(sum(2, 3), p[3]));
            let s12_34 = sg(sum(1, 2), sum(3, 4));
            if s1_23 * s2_34 * s12_3 * s23_4 * s12_34 == 0 {
                continue;
            }
            let four_times = s(5, 1) * s(3, 4) * s2_34 + s(5, 1) * s(2, 3) * s23_4
                - s(5, 1) * s2_34 * s23_4
                + s(4, 5) * s(2, 3) * s1_23
                + s(4, 5) * s(1, 2) * s12_3
                - s(4, 5) * s1_23 * s12_3
                + s(5, 1) * s(4, 5) * s12_34
                + s(1, 2) * s(3, 4) * s12_34;
            assert_eq!(4 * a, four_times, "{p:?}");
            values.insert(a);
        }
        assert_eq!(values, BTreeSet::from([-2, -1, 0, 1, 2]));
    }

    #[test]
    fn test_recursion_gives_the_three_and_four_point_amplitudes() {
        let mut rng = ChaCha8Rng::seed_from_u64(1);
        let mut seen = 0;
        for _ in 0..SAMPLES {
            let p = sample(&mut rng, 3, false);
            if let Some(a) = stripped_amplitude(&p) {
                assert_eq!(a, sg(p[0], p[1]));
                seen += 1;
            }
            let p = sample(&mut rng, 4, false);
            if let Some(a) = stripped_amplitude(&p) {
                let twice = sg(p[1], p[2]) * sg(p[3], p[0]) + sg(p[0], p[1]) * sg(p[2], p[3]);
                assert_eq!(2 * a, twice);
                seen += 1;
            }
        }
        assert!(seen > SAMPLES);
    }

    #[test]
    fn test_recursion_is_cyclic_and_has_reflection_parity() {
        let mut rng = ChaCha8Rng::seed_from_u64(2);
        for n in 3..=7 {
            let mut nonzero = 0;
            for _ in 0..SAMPLES {
                let mut p = sample(&mut rng, n, false);
                let Some(a) = stripped_amplitude(&p) else {
                    continue;
                };
                nonzero += usize::from(a != 0);
                p.rotate_left(1);
                if let Some(b) = stripped_amplitude(&p) {
                    assert_eq!(a, b, "n = {n}");
                }
                p.reverse();
                if let Some(b) = stripped_amplitude(&p) {
                    assert_eq!(a, if n % 2 == 0 { b } else { -b }, "n = {n}");
                }
            }
            assert!(nonzero > 0, "n = {n}");
        }
    }

    /// The sum over the positions of one gluon in the cyclic order of the others vanishes.
    #[test]
    fn test_recursion_satisfies_u1_decoupling() {
        let mut rng = ChaCha8Rng::seed_from_u64(3);
        for n in 3..=6 {
            let mut checked = 0;
            for _ in 0..SAMPLES {
                let p = sample(&mut rng, n, false);
                // Moving 2 through the fixed order 1, 3, ..., n.
                let terms: Option<Vec<i64>> = (1..n)
                    .map(|place| {
                        let mut q = p.clone();
                        let moved = q.remove(1);
                        q.insert(place, moved);
                        stripped_amplitude(&q)
                    })
                    .collect();
                if let Some(terms) = terms {
                    assert_eq!(terms.iter().sum::<i64>(), 0, "n = {n}");
                    checked += 1;
                }
            }
            assert!(checked > SAMPLES / 2, "n = {n}");
        }
    }

    #[test]
    fn test_product_formula_equals_the_recursion_in_region_one() {
        let mut rng = ChaCha8Rng::seed_from_u64(4);
        for n in 3..=8 {
            let mut values = BTreeSet::new();
            for _ in 0..SAMPLES {
                let p = sample(&mut rng, n, true);
                if let (Some(a), Some((adj, cumul))) =
                    (stripped_amplitude(&p), region_one_signs(&p))
                {
                    assert_eq!(a, i64::from(evaluate_r1_closed_form(n, &adj, &cumul)));
                    values.insert(a);
                }
            }
            assert!(values.contains(&1) && values.contains(&-1), "n = {n}");
        }
    }

    #[test]
    fn test_largest_momenta_stay_in_range() {
        let c = MAX_COMPONENT;
        let p = [
            [c, c - 1],
            [c - 1, -c],
            [-c, c - 2],
            [3 - c, 5 - c],
            [-2, -2],
        ];
        assert!(stripped_amplitude(&p).is_some());
    }

    #[test]
    #[should_panic(expected = "momentum component above")]
    fn test_component_above_the_bound_panics() {
        stripped_amplitude(&[[i64::MAX, 0], [0, i64::MAX], [-i64::MAX, -i64::MAX]]);
    }

    #[test]
    fn test_product_formula_fails_outside_region_one() {
        let mut rng = ChaCha8Rng::seed_from_u64(5);
        let disagreements = (0..SAMPLES)
            .filter(|_| {
                let p = sample(&mut rng, 5, false);
                match (stripped_amplitude(&p), region_one_signs(&p)) {
                    (Some(a), Some((adj, cumul))) => {
                        a != i64::from(evaluate_r1_closed_form(5, &adj, &cumul))
                    }
                    _ => false,
                }
            })
            .count();
        assert!(disagreements > 0);
    }

    /// Momenta reach fewer sign assignments than `enumerate_chambers` lists, and none of
    /// imbalance 1.
    #[test]
    fn test_region_one_momenta_never_reach_imbalance_one() {
        let mut rng = ChaCha8Rng::seed_from_u64(6);
        for n in 3..=6 {
            let mut reached = BTreeSet::new();
            for _ in 0..20 * SAMPLES {
                if let Some(signs) = region_one_signs(&sample(&mut rng, n, true)) {
                    assert!(compute_sign_graph_imbalance(&signs.0, &signs.1) < 1.0);
                    reached.insert(signs);
                }
            }
            assert!(reached.len() < enumerate_chambers(n).len());
            if n == 3 {
                assert_eq!(reached.len(), 2);
            }
        }
    }
}
