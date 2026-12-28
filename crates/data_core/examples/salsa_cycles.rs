// SPDX-License-Identifier: MIT
//! Conditional tests of a switched receiver with independent thermal powers.
#[path = "salsa/filter.rs"]
mod filter;
use rand::{SeedableRng, rngs::StdRng};
use rand_distr::{Distribution, Gamma};
const T: f64 = 300.;
const M: usize = 30;
const NATIVE: usize = 8192;
const K: usize = 1_250_000 / NATIVE;

fn temperature(s: f64, r: f64) -> Option<f64> {
    let x = T * (s - r) / r;
    (s >= 0. && r > 0. && x.is_finite()).then_some(x)
}

#[derive(Default)]
struct Moments {
    n: usize,
    mean: f64,
    m2: f64,
}
impl Moments {
    fn add(&mut self, x: f64) {
        self.n += 1;
        let d = x - self.mean;
        self.mean += d / self.n as f64;
        self.m2 += d * (x - self.mean);
    }
    fn se(&self) -> f64 {
        (self.m2 / (self.n - 1) as f64 / self.n as f64).sqrt()
    }
}

fn ratios(seed: u64, trials: usize, channels: usize) -> bool {
    let k = (K * (NATIVE / channels)) as f64;
    let dist = Gamma::new(k, 1. / k).unwrap();
    let mut rng = StdRng::seed_from_u64(seed);
    let (mut first, mut pooled, mut residual) =
        (Moments::default(), Moments::default(), Moments::default());
    let m = M as f64;
    let slope = (m * k - 1.) / (m * (k - 1.));
    for _ in 0..trials {
        let (mut ts, mut tr, mut a) = (0., 0., 0.);
        for _ in 0..M {
            let (s, r) = (dist.sample(&mut rng), dist.sample(&mut rng));
            ts += s;
            tr += r;
            a += temperature(s, r).unwrap() / m;
        }
        let b = temperature(ts, tr).unwrap();
        first.add(a);
        pooled.add(b);
        residual.add(a - slope * b);
    }
    let mut within = true;
    for (name, value, target) in [
        ("ratio", &first, T / (k - 1.)),
        ("pool", &pooled, T / (m * k - 1.)),
        ("paired", &residual, T * (slope - 1.)),
    ] {
        within &= (value.mean - target).abs() < 5. * value.se();
        println!(
            "{name},{channels},{trials},{target:.9},{:.9},{:.9},{:.4}",
            value.mean,
            value.se(),
            (value.mean - target) / value.se()
        );
    }
    within && pooled.mean > 0. && first.mean > 20. * pooled.mean
}

fn replication(peak: f64, width: f64, difference: f64) -> bool {
    match (peak, width) {
        (30., 8.) | (120., 16.) => difference > 0.6,
        (_, 32.) => difference.abs() < 0.02,
        _ => true,
    }
}

fn injection(seed: u64, trials: usize, peak_k: f64, width: f64) -> f64 {
    // Each pass depends on at most 64+24+3 neighbors on either side.
    // The finite input support and integration window leave both margins intact.
    let (n, center) = (1024usize, 512usize);
    let line: Vec<_> = (0..n)
        .map(|i| {
            if i.abs_diff(center) <= 96 {
                peak_k / T
                    * (-4. * std::f64::consts::LN_2 * (i.abs_diff(center) as f64 / width).powi(2))
                        .exp()
            } else {
                0.
            }
        })
        .collect();
    let total: f64 = line.iter().sum();
    let dist = Gamma::new(K as f64, 1. / K as f64).unwrap();
    let mut rng = StdRng::seed_from_u64(seed);
    let mut before = Moments::default();
    let mut after = Moments::default();
    let mut difference = Moments::default();
    let response = |x: Vec<f64>, y: Vec<f64>| {
        filter::filter(y)
            .iter()
            .zip(filter::filter(x))
            .map(|(a, b)| a - b)
            .sum::<f64>()
            / total
    };
    for _ in 0..trials {
        let mut mean = vec![0.; n];
        let mut injected = vec![0.; n];
        let mut a = 0.;
        for _ in 0..M {
            let x: Vec<_> = (0..n).map(|_| dist.sample(&mut rng)).collect();
            let y: Vec<_> = x.iter().zip(&line).map(|(p, l)| p + l).collect();
            for i in 0..n {
                mean[i] += x[i] / M as f64;
                injected[i] += y[i] / M as f64;
            }
            a += response(x, y) / M as f64;
        }
        let b = response(mean, injected);
        before.add(a);
        after.add(b);
        difference.add(a - b);
    }
    println!(
        "{peak_k},{width},{trials},{:.7},{:.7},{:.7},{:.7},{:.7},{:.7}",
        before.mean,
        before.se(),
        after.mean,
        after.se(),
        difference.mean,
        difference.se()
    );
    difference.mean
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args
        .next()
        .ok_or("supply seed, ratio trials and groups")?
        .parse()?;
    let trials: usize = args.next().ok_or("missing ratio trials")?.parse()?;
    let groups: usize = args.next().ok_or("missing groups")?.parse()?;
    let check = match args.next().as_deref() {
        Some("--check") => true,
        None => false,
        _ => return Err("only --check follows the group count".into()),
    };
    if args.next().is_some() || trials < 2 || groups < 2 {
        return Err("expected a seed and two sample sizes of at least two".into());
    }
    println!("estimator,channels,trials,expected_K,mean_K,se_K,z");
    let mut pass = true;
    for channels in [512, 8192] {
        pass &= ratios(seed ^ channels as u64, trials, channels);
    }
    println!(
        "peak_K,width_bins,groups,cycle_first,cycle_se,average_first,average_se,paired_difference,paired_se"
    );
    for peak in [30., 120.] {
        for width in [8., 16., 32.] {
            let difference = injection(seed, groups, peak, width);
            pass &= replication(peak, width, difference);
        }
    }
    if check && !pass {
        return Err("sample fails the recorded receiver criteria".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replication_limits_are_strict() {
        assert!(!replication(30., 8., 0.6));
        assert!(replication(120., 16., 0.61));
        assert!(!replication(120., 32., -0.02));
        assert!(replication(30., 32., 0.019));
    }

    #[test]
    fn uncertainty_counts_independent_groups() {
        let mut m = Moments::default();
        for v in [1., 2., 3.] {
            m.add(v);
        }
        assert_eq!(m.mean, 2.);
        assert!((m.se() - (1_f64 / 3.).sqrt()).abs() < 1e-12);
    }

    #[test]
    fn matched_and_invalid_reference() {
        assert_eq!(temperature(2., 2.), Some(0.));
        assert_eq!(temperature(4., 2.), temperature(8., 4.));
        for r in [0., -1., f64::NAN, f64::INFINITY] {
            assert_eq!(temperature(1., r), None);
        }
        assert_eq!(filter::filter(vec![1.; 1024]), vec![1.; 1024]);
    }
}
