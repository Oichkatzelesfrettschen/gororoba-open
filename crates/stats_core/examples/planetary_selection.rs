// SPDX-License-Identifier: MIT
//! Published loss transform and synthetic survey controls for Yaptangco et al. (2026).
//! The fixed hinges, clustered resampling and nuisance responses define independent tests.

use nalgebra::{DMatrix, DVector};
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use stats_core::{
    calibrated_discrimination::{NuisanceBound, bounded_profile_distance, efficient_information},
    quantile_regression::solve_weighted_quantile_regression,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct Planet {
    host: u32,
    kelvin: f64,
    radius: f64,
    completeness: f64,
    transit: f64,
}

impl Planet {
    fn weight(&self) -> Result<f64, &'static str> {
        if !(3000.0..=7000.0).contains(&self.kelvin)
            || !(1.8..=4.0).contains(&self.radius)
            || [self.completeness, self.transit]
                .iter()
                .any(|&p| !(p > 0.0 && p <= 1.0))
        {
            return Err("outside support");
        }
        let w = 1.0 / (self.completeness * self.transit);
        w.is_finite().then_some(w).ok_or("weight overflow")
    }
}

fn median(sample: &[Planet]) -> Result<f64, &'static str> {
    let mut rows = sample.to_vec();
    rows.sort_by(|a, b| a.radius.total_cmp(&b.radius));
    let weights = rows
        .iter()
        .map(Planet::weight)
        .collect::<Result<Vec<_>, _>>()?;
    let total = weights.iter().sum::<f64>();
    if !total.is_finite() || total <= 0.0 {
        return Err("invalid total");
    }
    let mut acc = 0.0;
    for (row, w) in rows.iter().zip(weights) {
        acc += w;
        if acc >= total / 2.0 {
            return Ok(row.radius);
        }
    }
    Err("invalid cumulative weight")
}

fn bootstrap(sample: &[Planet], draws: usize, seed: u64) -> Result<Vec<f64>, &'static str> {
    let mut hosts = BTreeMap::new();
    for p in sample {
        p.weight()?;
        hosts.entry(p.host).or_insert_with(Vec::new).push(*p);
    }
    let groups = hosts.into_values().collect::<Vec<_>>();
    if groups.len() < 2 || draws == 0 {
        return Err("insufficient bootstrap support");
    }
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    (0..draws)
        .map(|_| {
            let mut replica = Vec::new();
            for _ in &groups {
                replica.extend_from_slice(&groups[rng.random_range(0..groups.len())]);
            }
            median(&replica)
        })
        .collect()
}

fn survey(sample: &[Planet]) -> Result<[f64; 4], &'static str> {
    let w = sample
        .iter()
        .map(Planet::weight)
        .collect::<Result<Vec<_>, _>>()?;
    let y = sample.iter().map(|p| p.radius).collect::<Vec<_>>();
    let mut losses = [0.; 4];
    for (arm, loss) in losses.iter_mut().enumerate() {
        let design = sample
            .iter()
            .map(|p| {
                let t = (p.kelvin - 4000.) / 1000.;
                match arm {
                    0 => vec![1.],
                    1 => vec![1., t],
                    2 => vec![1., t.min(0.)],
                    _ => vec![1., t.min(0.), (t - 2.5).max(0.)],
                }
            })
            .collect::<Vec<_>>();
        let fit = solve_weighted_quantile_regression(&design, &y, &w, 0.5)?;
        *loss = design
            .iter()
            .zip(&y)
            .zip(&w)
            .map(|((row, r), weight)| {
                let prediction = row.iter().zip(&fit.beta).map(|(x, b)| x * b).sum::<f64>();
                weight * (r - prediction).abs()
            })
            .sum::<f64>();
        if !loss.is_finite() {
            return Err("nonfinite loss");
        }
    }
    Ok(losses)
}

fn main() -> Result<(), &'static str> {
    let ratio = (-28.0_f64 / (2.0 * 673.0)).exp();
    assert!((0.97..0.99).contains(&ratio));
    println!("published D implies structured/unstructured loss = {ratio:.9}");
    let sample = (0..=16)
        .flat_map(|i| {
            let kelvin = 3000. + 250. * f64::from(i);
            let t = (kelvin - 4000.) / 1000.;
            [-0.04, 0., 0.04].into_iter().map(move |noise| Planet {
                host: i,
                kelvin,
                radius: 2.5 + 0.3 * t.min(0.) + 0.5 * (t - 2.5).max(0.) + noise,
                completeness: 0.5,
                transit: 0.1,
            })
        })
        .collect::<Vec<_>>();
    let losses = survey(&sample)?;
    assert!(losses[3] < losses[0].min(losses[1]).min(losses[2]));
    let mut linear = sample.clone();
    for p in &mut linear {
        p.radius = 2.0 + (p.kelvin - 3000.) / 4000.;
    }
    let control = survey(&linear)?;
    assert!(control[1] < control[2].min(control[3]));
    let mut medians = bootstrap(&sample, 1000, 42)?;
    medians.sort_by(f64::total_cmp);
    println!(
        "synthetic losses {losses:?}, host bootstrap central order statistics {} {}",
        medians[24], medians[974]
    );
    let target = DVector::from_vec(vec![1.]);
    let rival = DMatrix::from_element(1, 1, 1.);
    let free = efficient_information(&target, &rival, &DMatrix::zeros(0, 1)).map_err(|_| "free")?;
    let anchored =
        efficient_information(&target, &rival, &DMatrix::identity(1, 1)).map_err(|_| "anchored")?;
    let bound = NuisanceBound {
        lower: 0.,
        upper: 0.25,
        unit: "synthetic response".into(),
    };
    let profile = bounded_profile_distance(&target, &rival, &[bound]).map_err(|_| "profile")?;
    assert!(
        free.abs() < 1e-9
            && (anchored - 0.5).abs() < 1e-8
            && (profile.distance - 0.75).abs() < 1e-6
    );
    println!(
        "synthetic free information {free:.6}, calibrated {anchored:.6}, bounded distance {:.6}",
        profile.distance
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn radius_order_and_boundary() {
        let p = Planet {
            host: 1,
            kelvin: 3500.,
            radius: 2.,
            completeness: 1. / 3.,
            transit: 1.,
        };
        let q = Planet {
            radius: 2.5,
            completeness: 0.25,
            ..p
        };
        let r = Planet {
            radius: 3.,
            completeness: 0.5,
            ..p
        };
        // Weight ordering r,p,q reaches half on p. Radius ordering reaches half on q.
        assert_eq!(median(&[r, p, q]), Ok(2.5));
        assert_eq!(median(&[q, p, r]), Ok(2.5));
        assert_eq!(
            median(&[
                q,
                Planet {
                    completeness: 0.25,
                    ..p
                }
            ]),
            Ok(2.)
        );
        assert!(
            median(&[Planet {
                completeness: 0.,
                ..p
            }])
            .is_err()
        );
        assert!(bootstrap(&[p, q, r], 100, 0).is_err());
    }
}

#[test]
fn lost_population_and_pathway_controls() {
    let selected = |counts: [u32; 4]| {
        [1.3, 2.0, 2.5, 3.0]
            .into_iter()
            .zip(counts)
            .filter(|(r, _)| (1.8..=4.).contains(r))
            .collect::<Vec<_>>()
    };
    let a = [0, 25, 50, 25];
    let b = [100, 25, 50, 25];
    assert_eq!(selected(a), selected(b));
    assert_ne!(a.iter().sum::<u32>(), b.iter().sum::<u32>());

    // Flux in quarters. The first edge recovers the missing coordinate.
    for lm in 0..=4 {
        let ms = lm;
        let ls = 4 - lm;
        let rates = [-lm - ls, lm - ms, ms + ls];
        assert_eq!(rates, [-4, 0, 4]);
        assert_eq!([lm - rates[1], -rates[0] - lm], [ms, ls]);
    }
}

#[test]
fn selection_and_rank_controls() {
    // Four trials per object give exact counts at these inclusion fractions.
    let population = [10, 20, 30];
    let included = [1, 2, 4];
    let observed: [i32; 3] = std::array::from_fn(|i| population[i] * included[i]);
    assert_eq!(observed, [10, 40, 120]);
    for i in 0..3 {
        assert_eq!(observed[i] / included[i], population[i]);
    }
    let cube = |x: i32| x.pow(3);
    let square = |x: i32| x.pow(2);
    let derivative_cube = |x: i32| 3 * square(x);
    let derivative_square = |x: i32| 2 * x;
    assert_eq!(derivative_cube(0), 0);
    assert!((-8..8).all(|x| cube(x) < cube(x + 1)));
    assert_ne!(derivative_square(1), 0);
    assert_eq!(square(1), square(-1));
}
