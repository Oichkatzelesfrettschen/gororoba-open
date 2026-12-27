// SPDX-License-Identifier: GPL-2.0-or-later
//! Resolve offset loss, linear dependence and raw Fourier readout on the
//! measured radii. Each injection uses its own unperturbed target as control.

#[path = "physical_controls/sample.rs"]
mod sample;

use sample::{MODES, Target, held_out, select};
use std::fs;

const WIDTH: usize = 2 * MODES;
const FINE: f64 = 1e-8;
const COARSE: f64 = 1e-3;
type Column = Vec<f64>;

fn dot(x: &[f64], y: &[f64]) -> f64 {
    assert_eq!(x.len(), y.len());
    x.iter().zip(y).map(|(a, b)| a * b).sum()
}

// Subtracting the two fitted residuals cancels the original data exactly.
// The offset fit subtracts the weighted mean of each injected column.
fn projected(target: &Target) -> [Column; WIDTH] {
    let pts = &target.points;
    assert!(
        pts.iter()
            .all(|p| p.radius > 0.0 && p.sigma > 0.0 && p.residual.iter().all(|v| v.is_finite())),
        "invalid support on {}",
        target.plate
    );
    let sum = pts.iter().map(|p| p.weight).sum::<f64>();
    std::array::from_fn(|j| {
        let column = pts
            .iter()
            .map(|p| {
                let (sin, cos) = p.basis[j / 2];
                if j.is_multiple_of(2) { sin } else { cos }
            })
            .collect::<Vec<_>>();
        let mean = pts
            .iter()
            .zip(&column)
            .map(|(p, v)| p.weight * v)
            .sum::<f64>()
            / sum;
        pts.iter()
            .zip(column)
            .map(|(p, v)| (p.weight / sum).sqrt() * (v - mean))
            .collect()
    })
}

// One-sided Jacobi rotations keep the small singular values on the original
// scale. Squaring the design matrix first loses the fine cutoff to roundoff.
fn orthogonal(mut columns: Vec<Column>) -> Vec<(f64, Column)> {
    let floor = columns.iter().map(|c| dot(c, c)).sum::<f64>() * 1e-28;
    for _ in 0..80 {
        let mut changed = false;
        for j in 1..columns.len() {
            let (before, rest) = columns.split_at_mut(j);
            let y = &mut rest[0];
            for x in before {
                let (a, b, g) = (dot(x, x), dot(y, y), dot(x, y));
                if a <= floor || b <= floor || g.abs() <= 1e-13 * (a * b).sqrt() {
                    continue;
                }
                let d = b - a;
                let t = 2.0 * g / (d + d.hypot(2.0 * g).copysign(d));
                let c = (1.0 + t * t).sqrt().recip();
                for (u, v) in x.iter_mut().zip(y.iter_mut()) {
                    (*u, *v) = (c * (*u - t * *v), c * (*v + t * *u));
                }
                changed = true;
            }
        }
        if !changed {
            let mut basis: Vec<_> = columns
                .into_iter()
                .map(|mut col| {
                    let value = dot(&col, &col).sqrt();
                    if value > 0.0 {
                        for v in &mut col {
                            *v /= value;
                        }
                    }
                    (value, col)
                })
                .collect();
            basis.sort_by(|a, b| b.0.total_cmp(&a.0));
            return basis;
        }
    }
    panic!("Jacobi sweeps did not converge");
}

fn unexplained(pair: &[Column], basis: &[(f64, Column)], cutoff: f64) -> f64 {
    let mut remaining = 0.0;
    let mut total = 0.0;
    for column in pair {
        let mut residual = column.clone();
        for (sigma, q) in basis {
            if *sigma > cutoff {
                let projection = dot(q, column);
                for (v, p) in residual.iter_mut().zip(q) {
                    *v -= projection * p;
                }
            }
        }
        remaining += dot(&residual, &residual);
        total += dot(column, column);
    }
    assert!(total.is_finite() && total > 0.0);
    remaining / total
}

fn winner(injection: &[f64], columns: &[Column; WIDTH]) -> Option<usize> {
    let scores: [f64; MODES] = std::array::from_fn(|k| {
        dot(injection, &columns[2 * k]).hypot(dot(injection, &columns[2 * k + 1]))
    });
    let peak = scores.into_iter().fold(0.0, f64::max);
    let mut tied = scores
        .iter()
        .enumerate()
        .filter(|(_, v)| peak - **v <= 1e-10 * peak);
    let best = tied.next()?.0;
    tied.next().is_none().then_some(best)
}

#[derive(Default)]
struct Mode {
    retained: Vec<f64>,
    weakest: Vec<f64>,
    unique: Vec<f64>,
    best_copy: Vec<f64>,
    captured: [Vec<f64>; MODES],
    winners: [usize; MODES],
    ambiguous: usize,
    identifiable: [usize; 2],
    projected_wrong: usize,
}

#[derive(Default)]
struct Survey {
    ranks: [Vec<f64>; 2],
    conditions: [Vec<f64>; 2],
    modes: [Mode; MODES],
}

impl Survey {
    fn add(&mut self, columns: &[Column; WIDTH]) {
        let full = orthogonal(columns.to_vec());
        let max = full[0].0;
        assert!(max > 0.0 && max.is_finite());
        for (i, cutoff) in [FINE, COARSE].into_iter().enumerate() {
            let rank = full.iter().filter(|(s, _)| *s > max * cutoff).count();
            assert!(rank < columns[0].len());
            self.ranks[i].push(rank as f64);
            self.conditions[i].push(max / full[rank - 1].0);
        }
        let pairs: Vec<_> = columns
            .chunks_exact(2)
            .map(|p| orthogonal(p.to_vec()))
            .collect();
        for (j, mode) in self.modes.iter_mut().enumerate() {
            let source = &columns[2 * j..2 * j + 2];
            let others = columns
                .iter()
                .enumerate()
                .filter(|(k, _)| k / 2 != j)
                .map(|(_, col)| col.clone())
                .collect();
            mode.retained.push(source.iter().map(|v| dot(v, v)).sum());
            mode.weakest.push(pairs[j][1].0.powi(2));
            mode.unique
                .push(unexplained(source, &orthogonal(others), max * FINE));
            let mut best = 0.0_f64;
            for (k, basis) in pairs.iter().enumerate() {
                let captured = 1.0 - unexplained(source, basis, max * FINE);
                mode.captured[k].push(captured);
                if j != k {
                    best = best.max(captured);
                }
            }
            mode.best_copy.push(best);
            for injected in source {
                // Compare equal-dimensional fits using their own orthonormal bases.
                let mut loss: Vec<_> = pairs
                    .iter()
                    .enumerate()
                    .map(|(k, basis)| {
                        (
                            unexplained(std::slice::from_ref(injected), basis, max * FINE),
                            k,
                        )
                    })
                    .collect();
                loss.sort_by(|a, b| a.0.total_cmp(&b.0));
                let gap = loss[1].0 - loss[0].0;
                if loss[0].1 != j {
                    mode.projected_wrong += usize::from(gap > 1e-10);
                } else {
                    for (n, eps) in mode.identifiable.iter_mut().zip([1e-10, 1e-3]) {
                        *n += usize::from(gap > eps);
                    }
                }
                if let Some(k) = winner(injected, columns) {
                    mode.winners[k] += 1;
                } else {
                    mode.ambiguous += 1;
                }
            }
        }
    }
}

fn median(values: &mut [f64]) -> f64 {
    assert!(!values.is_empty() && values.iter().all(|v| v.is_finite()));
    values.sort_by(f64::total_cmp);
    (values[(values.len() - 1) / 2] + values[values.len() / 2]) / 2.0
}

fn main() -> Result<(), String> {
    if std::env::args_os().len() != 1 {
        return Err("run radial_transfer without arguments from the repository root".into());
    }
    let metadata = fs::read_to_string("data/external/manga/dapall_selection.csv")
        .map_err(|e| e.to_string())?;
    let curves = fs::read_to_string("data/external/manga/rotcurves/manga_rotcurves_all.csv")
        .map_err(|e| e.to_string())?;
    let mut survey = Survey::default();
    for (id, target) in select(&metadata, &curves)? {
        if held_out(&id) {
            survey.add(&projected(&target));
        }
    }
    let n = survey.ranks[0].len();
    if n < 2 {
        return Err("insufficient test IDs".into());
    }
    println!("metric,source_mode,readout_mode,value");
    println!("targets,NA,NA,{n}");
    for (i, label) in ["1e-8", "1e-3"].into_iter().enumerate() {
        println!("median_rank_{label},NA,NA,{}", median(&mut survey.ranks[i]));
        println!(
            "median_retained_condition_{label},NA,NA,{}",
            median(&mut survey.conditions[i])
        );
        let full = survey.ranks[i]
            .iter()
            .filter(|&&v| v == WIDTH as f64)
            .count();
        println!("full_rank_count_{label},NA,NA,{full}");
    }
    for (j, mode) in survey.modes.iter_mut().enumerate() {
        let src = j + 1;
        println!("median_retained,{src},NA,{}", median(&mut mode.retained));
        println!("median_weakest,{src},NA,{}", median(&mut mode.weakest));
        println!("median_unique,{src},NA,{}", median(&mut mode.unique));
        println!(
            "median_best_competitor,{src},NA,{}",
            median(&mut mode.best_copy)
        );
        println!("ambiguous_count,{src},NA,{}", mode.ambiguous);
        println!("projection_wrong_1e-10,{src},NA,{}", mode.projected_wrong);
        for (cutoff, count) in ["1e-10", "1e-3"].into_iter().zip(mode.identifiable) {
            println!("projection_correct_{cutoff},{src},NA,{count}");
        }
        let wrong = 2 * n - mode.ambiguous - mode.winners[j];
        println!("wrong_fraction,{src},NA,{}", wrong as f64 / (2 * n) as f64);
        for (k, values) in mode.captured.iter_mut().enumerate() {
            let dst = k + 1;
            println!("median_captured,{src},{dst},{}", median(values));
            println!("winner_count,{src},{dst},{}", mode.winners[k]);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sample::Point;
    use std::f64::consts::TAU;

    fn period(n: usize) -> Target {
        let points = (1..=n)
            .map(|i| Point {
                radius: i as f64,
                sigma: 1.0,
                weight: 1.0,
                residual: [i as f64, -7.0],
                basis: std::array::from_fn(|j| {
                    (TAU * (j + 1) as f64 * i as f64 / n as f64).sin_cos()
                }),
            })
            .collect();
        Target {
            plate: "1-1".into(),
            points,
        }
    }

    #[test]
    fn uniform_period_separates_all_modes() {
        let mut result = Survey::default();
        result.add(&projected(&period(32)));
        assert_eq!(result.ranks[0], [14.0]);
        assert!((result.conditions[0][0] - 1.0).abs() < 1e-12);
        for (j, mode) in result.modes.iter().enumerate() {
            assert_eq!(mode.winners[j], 2);
            assert_eq!(mode.identifiable, [2, 2]);
            assert!((mode.retained[0] - 1.0).abs() < 1e-12);
            assert!((mode.weakest[0] - 0.5).abs() < 1e-12);
            assert!((mode.unique[0] - 1.0).abs() < 1e-12);
            assert!(mode.best_copy[0] < 1e-12);
        }
    }

    #[test]
    fn replicated_mode_is_ambiguous_despite_surviving_offset() {
        let mut target = period(32);
        for p in &mut target.points {
            p.basis[1] = p.basis[0];
        }
        let mut result = Survey::default();
        result.add(&projected(&target));
        assert_eq!(result.ranks[0], [12.0]);
        for mode in &result.modes[..2] {
            assert_eq!(mode.ambiguous, 2);
            assert_eq!(mode.identifiable, [0, 0]);
            assert!(mode.retained[0] > 0.99);
            assert!(mode.unique[0] < 1e-20);
            assert!(mode.best_copy[0] > 1.0 - 1e-12);
        }
    }

    #[test]
    fn short_support_can_select_the_wrong_mode() {
        let mut target = period(256);
        target.points.truncate(8);
        target.points[0].weight = 4.0;
        target.points[0].sigma = 0.5;
        let columns = projected(&target);
        for col in &columns {
            assert!((2.0 * col[0] + col[1..].iter().sum::<f64>()).abs() < 1e-12);
        }
        let mut result = Survey::default();
        result.add(&columns);
        assert!(result.ranks[0][0] <= 7.0);
        assert!(result.ranks[1][0] < result.ranks[0][0]);
        assert_eq!(winner(&columns[0], &columns), Some(MODES - 1));
        assert!(result.modes[0].retained[0] < result.modes[6].retained[0]);
    }
}
