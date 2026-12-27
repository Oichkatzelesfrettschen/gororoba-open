// SPDX-License-Identifier: GPL-2.0-or-later
//! Compare predictions on disjoint MaNGA IDs. The phase diagnostic separately
//! refits an additive velocity offset on each curve and each null realization.

#[path = "physical_controls/sample.rs"]
mod sample;

use rand::prelude::*;
use rand_chacha::ChaCha20Rng;
use rand_distr::StandardNormal;
use sample::{MODES, Target, held_out, select};
use std::fs;

const PROFILES: [&str; 2] = ["nfw", "dc14"];
const NULL_DRAWS: usize = 199;
const CONTROLS: usize = 40;
const BOOTSTRAPS: usize = 999;

fn quantile(sorted: &[f64], p: f64) -> f64 {
    let pos = p * (sorted.len() - 1) as f64;
    let low = sorted[pos.floor() as usize];
    low + pos.fract() * (sorted[pos.ceil() as usize] - low)
}

fn weighted_mean(target: &Target, values: &[f64]) -> f64 {
    assert_eq!(target.points.len(), values.len());
    let sum = target
        .points
        .iter()
        .zip(values)
        .map(|(p, v)| p.weight * v)
        .sum::<f64>();
    sum / target.points.iter().map(|p| p.weight).sum::<f64>()
}

fn velocities(target: &Target, profile: usize) -> Vec<f64> {
    target.points.iter().map(|p| p.residual[profile]).collect()
}

fn train(targets: &[&Target]) -> ([f64; 2], f64) {
    let mut offsets = [0.0; 2];
    let mut scatter = Vec::new();
    for target in targets {
        for (profile, offset) in offsets.iter_mut().enumerate() {
            let values = velocities(target, profile);
            let local = weighted_mean(target, &values);
            *offset += local;
            let squares = values.iter().map(|v| (v - local).powi(2)).sum::<f64>();
            scatter.push((squares / values.len() as f64).sqrt());
        }
    }
    scatter.sort_by(f64::total_cmp);
    let scale = quantile(&scatter, 0.5);
    assert!(scale.is_finite() && scale > 0.0);
    (offsets.map(|x| x / targets.len() as f64), scale)
}

fn prediction_errors(target: &Target, offsets: [f64; 2]) -> [f64; 2] {
    std::array::from_fn(|profile| {
        let squared: Vec<_> = target
            .points
            .iter()
            .map(|p| (p.residual[profile] - offsets[profile]).powi(2))
            .collect();
        let error = weighted_mean(target, &squared).sqrt();
        assert!(error.is_finite());
        error
    })
}

fn bootstrap(differences: &[f64], rng: &mut ChaCha20Rng) -> [f64; 2] {
    let n = differences.len();
    let mut means: Vec<_> = (0..BOOTSTRAPS)
        .map(|_| {
            (0..n)
                .map(|_| differences[rng.random_range(0..n)])
                .sum::<f64>()
                / n as f64
        })
        .collect();
    means.sort_by(f64::total_cmp);
    [0.025, 0.975].map(|q| quantile(&means, q))
}

#[derive(Default)]
struct Phases {
    sums: [(f64, f64); MODES],
    count: usize,
}

impl Phases {
    fn add(&mut self, target: &Target, values: &[f64]) -> Result<(), String> {
        let offset = weighted_mean(target, values);
        let mut coefficients = [(0.0_f64, 0.0_f64); MODES];
        for (p, v) in target.points.iter().zip(values) {
            let value = p.weight * (v - offset);
            for ((a, b), (s, c)) in coefficients.iter_mut().zip(&p.basis) {
                *a += value * s;
                *b += value * c;
            }
        }
        for ((s, c), (a, b)) in self.sums.iter_mut().zip(coefficients) {
            let norm = a.hypot(b);
            if !norm.is_finite() || norm == 0.0 {
                return Err(format!("undefined phase for {}", target.plate));
            }
            *s += a / norm;
            *c += b / norm;
        }
        self.count += 1;
        Ok(())
    }

    fn lengths(&self) -> [f64; MODES] {
        assert!(self.count > 0);
        self.sums.map(|(s, c)| s.hypot(c) / self.count as f64)
    }

    fn maximum(&self) -> f64 {
        self.lengths().into_iter().fold(0.0, f64::max)
    }
}

// Generate residuals directly. The generating profile cancels before fitting
// the local offset, so these draws apply to both matched velocity models.
fn draw(target: &Target, scale: f64, length: f64, rng: &mut ChaCha20Rng) -> Vec<f64> {
    let mut state = 0.0;
    let mut previous = None;
    target
        .points
        .iter()
        .map(|point| {
            let rho = previous.map_or(0.0, |r: f64| ((r - point.radius) / length).exp());
            previous = Some(point.radius);
            let innovation: f64 = StandardNormal.sample(rng);
            let measurement: f64 = StandardNormal.sample(rng);
            state = rho * state + (1.0 - rho * rho).sqrt() * innovation;
            scale * state + point.sigma * measurement
        })
        .collect()
}

fn simulate(
    targets: &[&Target],
    scale: f64,
    length: f64,
    paired: bool,
    rng: &mut ChaCha20Rng,
) -> Result<(f64, Option<f64>), String> {
    let mut zero = Phases::default();
    let mut positive = Phases::default();
    for target in targets {
        let mut values = draw(target, scale, length, rng);
        zero.add(target, &values)?;
        if paired {
            for (value, p) in values.iter_mut().zip(&target.points) {
                *value += 3.0 * scale * p.basis[MODES - 1].1;
            }
            positive.add(target, &values)?;
        }
    }
    Ok((zero.maximum(), paired.then(|| positive.maximum())))
}

fn rank(null: &[f64], score: f64) -> f64 {
    let exceed = null.iter().filter(|&&v| v >= score).count();
    (1 + exceed) as f64 / (null.len() + 1) as f64
}

fn main() -> Result<(), String> {
    if std::env::args_os().len() != 1 {
        return Err("run physical_controls without arguments from the repository root".into());
    }
    let selection = fs::read_to_string("data/external/manga/dapall_selection.csv")
        .map_err(|e| e.to_string())?;
    let curves = fs::read_to_string("data/external/manga/rotcurves/manga_rotcurves_all.csv")
        .map_err(|e| e.to_string())?;
    let sample = select(&selection, &curves)?;
    let (test, training): (Vec<_>, Vec<_>) = sample.iter().partition(|(id, _)| held_out(id));
    if test.len() < 2 || training.len() < 2 {
        return Err("insufficient disjoint training and test targets".into());
    }
    let (offsets, scale) = train(&training.iter().map(|(_, t)| *t).collect::<Vec<_>>());
    let targets: Vec<_> = test.iter().map(|(_, t)| *t).collect();
    let n = test.len() as f64;
    let mut rng = ChaCha20Rng::seed_from_u64(434);
    let mut report = vec![
        "group,key,metric,value".to_owned(),
        format!("sample,training,ids,{}", training.len()),
        format!("sample,test,ids,{}", test.len()),
        format!(
            "sample,test,radii,{}",
            targets.iter().map(|t| t.points.len()).sum::<usize>()
        ),
        format!("sample,training,process_scale_km_s,{scale}"),
    ];
    let mut observed = [Phases::default(), Phases::default()];
    let mut totals = [0.0; 2];
    let mut differences = Vec::new();
    for (id, target) in test {
        let errors = prediction_errors(target, offsets);
        differences.push(errors[1] - errors[0]);
        for (j, name) in PROFILES.iter().enumerate() {
            totals[j] += errors[j];
            observed[j].add(target, &velocities(target, j))?;
            report.push(format!("target,{id},{name}_wrms_km_s,{}", errors[j]));
        }
    }
    let [lo, hi] = bootstrap(&differences, &mut rng);
    let mean = differences.iter().sum::<f64>() / n;
    report.push(format!("transfer,paired,mean_delta_km_s,{mean}"));
    report.push(format!("transfer,paired,bootstrap_025_km_s,{lo}"));
    report.push(format!("transfer,paired,bootstrap_975_km_s,{hi}"));
    report.push(format!(
        "transfer,paired,dc14_lower_count,{}",
        differences.iter().filter(|&&v| v < 0.0).count()
    ));
    for (j, name) in PROFILES.iter().enumerate() {
        report.push(format!(
            "transfer,{name},training_offset_km_s,{}",
            offsets[j]
        ));
        report.push(format!(
            "transfer,{name},mean_test_wrms_km_s,{}",
            totals[j] / n
        ));
        for (index, value) in observed[j].lengths().iter().enumerate() {
            report.push(format!("phase,{name},mode_{},{value}", index + 1));
        }
        report.push(format!("phase,{name},maximum,{}", observed[j].maximum()));
    }
    for length in [1.0, 3.0, 10.0] {
        let mut null = Vec::new();
        for _ in 0..NULL_DRAWS {
            null.push(simulate(&targets, scale, length, false, &mut rng)?.0);
        }
        null.sort_by(f64::total_cmp);
        let mut zero_count = 0;
        let mut positive_count = 0;
        for _ in 0..CONTROLS {
            let (zero, positive) = simulate(&targets, scale, length, true, &mut rng)?;
            zero_count += usize::from(rank(&null, zero) <= 0.05);
            positive_count +=
                usize::from(rank(&null, positive.ok_or("missing paired control")?) <= 0.05);
        }
        report.push(format!("noise,{length}kpc,draws,{NULL_DRAWS}"));
        report.push(format!(
            "noise,{length}kpc,maximum_95,{}",
            quantile(&null, 0.95)
        ));
        for (j, name) in PROFILES.iter().enumerate() {
            report.push(format!(
                "noise,{length}kpc,{name}_tail_rank,{}",
                rank(&null, observed[j].maximum())
            ));
        }
        report.push(format!("noise,{length}kpc,pairs,{CONTROLS}"));
        report.push(format!("noise,{length}kpc,zero_rejections,{zero_count}"));
        report.push(format!(
            "noise,{length}kpc,positive_rejections,{positive_count}"
        ));
    }
    println!("{}", report.join("\n"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Target {
        let points = (1..=12)
            .map(|i| {
                let r = f64::from(i);
                sample::Point {
                    radius: r,
                    sigma: 1.0,
                    weight: 1.0,
                    residual: [r, 2.0 * r],
                    basis: std::array::from_fn(|j| (0.2 * (j + 1) as f64 * r).sin_cos()),
                }
            })
            .collect();
        Target {
            plate: "1-1".into(),
            points,
        }
    }

    #[test]
    fn only_phase_refits_the_target_offset() {
        let training = fixture();
        let (offsets, _) = train(&[&training]);
        let mut test = fixture();
        let original = prediction_errors(&test, offsets);
        let mut phases = Phases::default();
        phases.add(&test, &velocities(&test, 0)).unwrap();
        for point in &mut test.points {
            point.residual[0] += 100.0;
        }
        let shifted = prediction_errors(&test, offsets);
        assert!(shifted[0] > 100.0 && original[0] < 4.0);
        assert_eq!(shifted[1], original[1]);
        phases.add(&test, &velocities(&test, 0)).unwrap();
        assert!(phases.lengths().iter().all(|r| (r - 1.0).abs() < 1e-12));
        assert!(phases.add(&test, &[0.0; 12]).is_err());
    }

    #[test]
    fn noise_tracks_separation_and_includes_measurement_scatter() {
        let mut target = fixture();
        target.points.truncate(3);
        target.points[2].radius = 20.0;
        let mut rng = ChaCha20Rng::seed_from_u64(30);
        let mut moments = [0.0; 3];
        for _ in 0..20_000 {
            let values = draw(&target, 2.0, 3.0, &mut rng);
            for (moment, v) in moments.iter_mut().zip(&values) {
                *moment += values[0] * v / 20_000.0;
            }
        }
        let expected = [
            5.0,
            4.0 * (-1.0_f64 / 3.0).exp(),
            4.0 * (-19.0_f64 / 3.0).exp(),
        ];
        for (actual, goal) in moments.into_iter().zip(expected) {
            assert!((actual - goal).abs() < 0.25);
        }
    }

    #[test]
    fn null_rank_counts_ties_and_paired_draw_reuses_noise() {
        assert_eq!(rank(&[0.1, 0.2, 0.3], 0.3), 0.5);
        assert_eq!(rank(&[0.1, 0.2, 0.3], 0.4), 0.25);
        let target = fixture();
        let sample = [&target; 256];
        let mut rng = ChaCha20Rng::seed_from_u64(27);
        let zero = simulate(&sample, 2.0, 3.0, false, &mut rng.clone()).unwrap();
        let pair = simulate(&sample, 2.0, 3.0, true, &mut rng).unwrap();
        assert_eq!(zero.0, pair.0);
        assert!(zero.1.is_none());
        assert!(pair.0 < 0.3 && pair.1.unwrap() > 0.8);
        assert_eq!(bootstrap(&[1.0; 5], &mut rng), [1.0; 2]);
    }
}
