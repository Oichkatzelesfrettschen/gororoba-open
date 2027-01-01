// SPDX-License-Identifier: MIT
//! Excess of nested trees over shuffled columns and over the blurred null, as CSV on standard output.
//!
//! Each case averages three random trees. Every level steps by a fixed ratio of the level above, and the leaves are
//! filled with points. A tree with a large first and a small second excess is a hierarchy that the blur does not see.

use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use rand_distr::StandardNormal;
use rayon::prelude::*;
use stats_core::ultrametric::copula::{CopulaNull, compare_with_null, reference_bandwidth};

const TRIPLES: usize = 1_000_000;
const DRAWS: usize = 20;
const TREES: u64 = 3;

#[derive(Clone, Copy)]
struct Case {
    n: usize,
    d: usize,
    branches: usize,
    depth: u32,
    ratio: f64,
}

fn tree(case: Case, rng: &mut ChaCha8Rng) -> Vec<f64> {
    let Case { n, d, .. } = case;
    let mut nodes = vec![vec![0.0; d]];
    let mut step = 1.0;
    for _ in 0..case.depth {
        nodes = nodes
            .iter()
            .flat_map(|node| std::iter::repeat_n(node, case.branches))
            .map(|node| {
                node.iter()
                    .map(|v| v + step * rng.sample::<f64, _>(StandardNormal))
                    .collect()
            })
            .collect();
        step *= case.ratio;
    }
    let mut cols = vec![0.0; n * d];
    for row in 0..n {
        let leaf = &nodes[rng.random_range(0..nodes.len())];
        for c in 0..d {
            cols[c * n + row] = leaf[c] + step * rng.sample::<f64, _>(StandardNormal);
        }
    }
    for col in cols.chunks_exact_mut(n) {
        let low = col.iter().copied().fold(f64::INFINITY, f64::min);
        let high = col.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        col.iter_mut().for_each(|v| *v = (*v - low) / (high - low));
    }
    cols
}

/// Excess over shuffled columns and over the blurred scores.
fn excess(case: Case, seed: u64) -> [f64; 2] {
    let Case { n, d, .. } = case;
    let cols = tree(case, &mut ChaCha8Rng::seed_from_u64((1 << 40) + seed));
    let blurred = CopulaNull::new(&cols, n, d, Some(0.25 * reference_bandwidth(n, d)));
    let over = |draw: &mut dyn FnMut(&mut ChaCha8Rng) -> Vec<f64>| {
        let c = compare_with_null(&cols, (n, d), TRIPLES, DRAWS, seed, draw);
        c.fraction - c.null_mean
    };
    [
        over(&mut |rng| {
            let mut out = cols.clone();
            out.chunks_exact_mut(n).for_each(|col| col.shuffle(rng));
            out
        }),
        over(&mut |rng| blurred.sample(rng)),
    ]
}

fn main() {
    let mut cases = Vec::new();
    for n in [4_000, 50_000] {
        for d in [2, 3] {
            for branches in [2, 3_usize] {
                for depth in [3, 4, 6, 8] {
                    if branches.pow(depth) <= n / 4 {
                        cases.extend([0.3, 0.5, 0.7].map(|ratio| Case {
                            n,
                            d,
                            branches,
                            depth,
                            ratio,
                        }));
                    }
                }
            }
        }
    }
    let rows: Vec<String> = cases
        .par_iter()
        .enumerate()
        .map(|(i, &case)| {
            let mut mean = [0.0; 2];
            for t in 0..TREES {
                let e = excess(case, 1_000 * i as u64 + t);
                mean.iter_mut()
                    .zip(e)
                    .for_each(|(m, e)| *m += e / TREES as f64);
            }
            format!(
                "{},{},{},{},{},{:.6},{:.6}",
                case.n, case.d, case.branches, case.depth, case.ratio, mean[0], mean[1]
            )
        })
        .collect();
    println!("n,columns,branches,depth,ratio,shuffled_excess,blurred_excess");
    rows.iter().for_each(|row| println!("{row}"));
}
