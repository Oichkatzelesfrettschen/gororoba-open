// SPDX-License-Identifier: MIT
//! Conditional catalog comparison. See the frozen transit contrasts protocol.

use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use stats_core::quantile_regression::solve_weighted_quantile_regression;
use std::collections::{BTreeMap, BTreeSet};

type Id = u64;
type Row = csv::StringRecord;
fn read(file: &str, header: &str) -> Vec<Row> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(!header.is_empty())
        .from_path(file)
        .unwrap();
    if !header.is_empty() {
        assert!(reader.headers().unwrap().iter().eq(header.split(',')));
    }
    reader.records().map(Result::unwrap).collect()
}
fn number(x: &str) -> Option<f64> {
    x.parse::<f64>().ok().filter(|v| v.is_finite())
}
fn id(x: &str, prefix: &str) -> Option<Id> {
    x.strip_prefix(prefix)?.parse().ok().filter(|v| *v > 0)
}

struct Grid([[f64; 3]; 24]);
impl Grid {
    fn load(rows: Vec<Row>) -> Self {
        assert_eq!(rows.len(), 72);
        let mut g = Self([[0.; 3]; 24]);
        for (i, r) in rows.iter().enumerate() {
            assert_eq!(number(&r[0]), Some((i / 3 + 2) as f64 / 20.));
            assert_eq!(r[1].parse::<usize>().unwrap(), [5, 50, 95][i % 3]);
            assert_eq!(&r[4], "erg s^-1");
            assert!((0.0..0.01).contains(&number(&r[3]).unwrap()));
            let e = number(&r[2]).unwrap() / 1e46;
            assert!(e > 0.);
            g.0[i / 3][i % 3] = e;
        }
        g
    }
    fn energy(&self, m: f64, k: usize) -> f64 {
        assert!((0.1..=1.25).contains(&m));
        let t = m * 20. - 2.;
        let i = (t.floor() as usize).min(22);
        self.0[i][k] + (t - i as f64) * (self.0[i + 1][k] - self.0[i][k])
    }
}

struct Sample {
    tic: Id,
    y: f64,
    w: f64,
    x: Vec<Vec<f64>>,
}
fn compare(label: &str, data: &[Sample], names: &[&str], target: usize) -> Vec<(f64, f64)> {
    let mut intervals = Vec::new();
    let mut shares = BTreeMap::new();
    for p in data {
        assert!(
            p.w.is_finite() && p.w > 0. && p.y.is_finite(),
            "invalid observation"
        );
        *shares.entry(p.tic).or_insert(0.) += p.w;
    }
    let total = shares.values().sum::<f64>();
    assert!(total.is_finite() && total > 0.);
    println!(
        "largest host share={:.6}",
        shares.values().copied().fold(0., f64::max) / total
    );
    let train: Vec<_> = data.iter().filter(|p| !p.tic.is_multiple_of(5)).collect();
    let mut held = BTreeMap::<Id, Vec<f64>>::new();
    let ys: Vec<_> = train.iter().map(|p| p.y).collect();
    let weights: Vec<_> = train.iter().map(|p| p.w).collect();
    for j in 0..names.len() {
        let design: Vec<_> = train.iter().map(|p| p.x[j].clone()).collect();
        let cols = design.first().expect("empty training set").len();
        let matrix = nalgebra::DMatrix::from_fn(design.len(), cols, |i, k| design[i][k]);
        assert_eq!(matrix.rank(1e-10), cols, "dependent predictors");
        let fit = solve_weighted_quantile_regression(&design, &ys, &weights, 0.5).unwrap();
        for p in data.iter().filter(|p| p.tic.is_multiple_of(5)) {
            assert_eq!(fit.beta.len(), p.x[j].len());
            let pred: f64 = fit.beta.iter().zip(&p.x[j]).map(|(b, x)| b * x).sum();
            assert!(pred.is_finite());
            let h = held
                .entry(p.tic)
                .or_insert_with(|| vec![0.; names.len() + 1]);
            h[j] += p.w * (pred - p.y).abs();
            if j == 0 {
                h[names.len()] += p.w;
            }
        }
    }
    let hosts: Vec<_> = held.into_values().collect();
    assert!(hosts.len() >= 2);
    println!(
        "{label} rows={} held={} held_hosts={}",
        data.len(),
        data.len() - train.len(),
        hosts.len()
    );
    let sum = |j: usize| hosts.iter().map(|h| h[j]).sum::<f64>();
    for (j, name) in names.iter().enumerate() {
        let mut rng = ChaCha8Rng::seed_from_u64(355);
        let mut delta = Vec::new();
        for _ in 0..1000 {
            let (mut d, mut w) = (0., 0.);
            for _ in &hosts {
                let h = &hosts[rng.random_range(0..hosts.len())];
                d += h[target] - h[j];
                w += h[names.len()];
            }
            assert!((d / w).is_finite());
            delta.push(d / w);
        }
        delta.sort_by(f64::total_cmp);
        intervals.push((delta[24], delta[974]));
        println!(
            "{name} loss={:.6} target-minus-model=[{:.6},{:.6}]",
            sum(j) / sum(names.len()),
            delta[24],
            delta[974]
        );
    }
    intervals
}
fn check_labels(tics: impl Iterator<Item = Id>, sources: &BTreeMap<Id, BTreeSet<Id>>) {
    let mut owner = BTreeMap::new();
    for tic in tics {
        if let Some(ids) = sources.get(&tic) {
            assert_eq!(ids.len(), 1, "conflicting DR3 identities");
            for g in ids {
                assert_eq!(*owner.entry(*g).or_insert(tic), tic, "shared DR3 identity");
            }
        }
    }
}
fn matches_period(p: f64, r: &Row) -> bool {
    number(&r[3]).is_some_and(|q| (q / p - 1.).abs() <= 0.001)
}
fn main() {
    let toi = read(
        "toi.csv",
        "tid,toi,tfopwg_disp,st_tmag,st_teff,st_rad,pl_orbper,pl_rade,toi_created,rowupdate",
    );
    let ps = read(
        "ps.csv",
        "pl_name,tic_id,gaia_dr3_id,pl_orbper,pl_rade,st_mass,st_masserr1,st_masserr2,st_age,st_met,pl_bmasse,pl_bmassprov,pl_insol",
    );
    let grid = Grid::load(read("dose.csv", ""));
    let mut by_tic = BTreeMap::<Id, Vec<&Row>>::new();
    let mut aliases = BTreeMap::<Id, BTreeSet<Id>>::new();
    let mut sources = BTreeMap::<Id, BTreeSet<Id>>::new();
    for r in &ps {
        if let Some(tic) = id(&r[1], "TIC ") {
            by_tic.entry(tic).or_default().push(r);
            if let Some(g) = id(&r[2], "Gaia DR3 ") {
                aliases.entry(g).or_default().insert(tic);
                sources.entry(tic).or_default().insert(g);
            }
        }
    }
    let mut periods = BTreeMap::<Id, Vec<f64>>::new();
    let mut seen = BTreeSet::new();
    for r in &toi {
        assert!(seen.insert(&r[1]));
        if let Some(p) = number(&r[6]).filter(|v| *v > 0.) {
            periods.entry(id(&r[0], "").unwrap()).or_default().push(p);
        }
    }
    let mut curves: [Vec<Sample>; 4] = Default::default();
    let mut models: [Vec<Sample>; 5] = Default::default();
    let mut counts = [0usize; 6];
    for r in &toi {
        let tic = id(&r[0], "").unwrap();
        let [Some(mag), Some(teff), Some(period), Some(radius)] =
            [3, 4, 6, 7].map(|i: usize| number(&r[i]))
        else {
            continue;
        };
        if mag > 13.
            || !(3000.0..=7000.).contains(&teff)
            || !(0.6..=25.).contains(&period)
            || !(1.8..=4.).contains(&radius)
        {
            continue;
        }
        let clean = !matches!(&r[2], "FP" | "FA" | "APC");
        let t = (teff - 5000.) / 1000.;
        let y = radius.ln();
        for (j, keep) in [
            clean,
            clean && !r[8].is_empty() && &r[8] < "2025-05-01",
            true,
            clean && (2.0..=3.8).contains(&radius),
        ]
        .into_iter()
        .enumerate()
        {
            if keep {
                curves[j].push(Sample {
                    tic,
                    y,
                    w: 1.,
                    x: vec![
                        vec![1.],
                        vec![1., t],
                        vec![1., t, t * t],
                        vec![1., t, (t + 1.).min(0.), (t - 1.5).max(0.)],
                    ],
                });
            }
        }
        if !clean {
            continue;
        }
        let matched: Vec<_> = by_tic
            .get(&tic)
            .into_iter()
            .flatten()
            .filter(|p| matches_period(period, p))
            .collect();
        if matched.is_empty() {
            counts[0] += 1;
            continue;
        }
        if matched.len() != 1
            || periods[&tic]
                .iter()
                .filter(|p| matches_period(**p, matched[0]))
                .count()
                != 1
        {
            counts[1] += 1;
            continue;
        }
        let p = matched[0];
        let Some(g) = id(&p[2], "Gaia DR3 ") else {
            counts[2] += 1;
            continue;
        };
        if sources[&tic].len() != 1
            || aliases[&g].len() != 1
            || by_tic[&tic]
                .iter()
                .any(|row| id(&row[2], "Gaia DR3 ").is_none())
        {
            counts[3] += 1;
            continue;
        }
        let [Some(rs), Some(m), Some(hi), Some(lo)] = [&r[5], &p[5], &p[6], &p[7]].map(number)
        else {
            counts[4] += 1;
            continue;
        };
        let chord = rs - radius / 109.076;
        let orbit = |mass: f64| (mass * (period / 365.25).powi(2)).cbrt();
        if lo > 0.
            || hi < 0.
            || m + lo < 0.1
            || m + hi > 1.25
            || chord <= 0.
            || rs >= 215.032 * orbit(m + lo)
        {
            counts[5] += 1;
            continue;
        }
        for (j, mass) in [m, m, m, m + lo, m + hi].into_iter().enumerate() {
            let a = orbit(mass);
            let w = match j {
                1 => 1.,
                2 => 215.032 * a / (0.9 * rs),
                _ => 215.032 * a / chord,
            };
            let mut x = vec![vec![1., mass.ln()]];
            for feature in (0..3)
                .map(|k| -(grid.energy(mass, k) / (a * a)).ln_1p())
                .chain([-1. / period.sqrt(), period.ln(), f64::from(teff < 4000.)])
            {
                x.push(vec![1., mass.ln(), feature]);
            }
            models[j].push(Sample { tic, y, w, x });
        }
    }
    println!(
        "unmatched, ambiguous, missing DR3, alias, missing parameters, unsupported: {counts:?}"
    );
    assert_eq!(
        curves[0].len(),
        counts.iter().sum::<usize>() + models[0].len()
    );
    check_labels(curves[2].iter().map(|p| p.tic), &sources);
    for (name, data) in ["current", "creation", "inclusive", "interior"]
        .iter()
        .zip(curves)
    {
        compare(name, &data, &["flat", "linear", "smooth", "hinge"], 3);
    }
    for (name, data) in ["geometry", "unit", "impact", "lower", "upper"]
        .iter()
        .zip(models)
    {
        compare(
            name,
            &data,
            &[
                "formation",
                "slow",
                "median",
                "fast",
                "cooling",
                "migration",
                "mixing",
            ],
            2,
        );
    }
}

#[cfg(test)]
mod controls {
    use super::*;
    #[test]
    fn stellar_support_and_identity() {
        assert_ne!(
            id("Gaia DR3 3946945413106333696", "Gaia DR3 "),
            id("Gaia DR3 3946945413106333697", "Gaia DR3 ")
        );
        let g = Grid(std::array::from_fn(|i| [i as f64; 3]));
        assert_eq!(g.energy(1.25, 2), 23.);
        assert_eq!(g.energy(0.125, 1), 0.5);
        let row = Row::from(vec!["", "", "", "1.0009"]);
        assert!(matches_period(1., &row));
        assert!(!matches_period(1.01, &row));
        assert_eq!(number("NaN"), None);
    }
    #[test]
    #[should_panic]
    fn reject_extrapolation() {
        Grid([[1.; 3]; 24]).energy(1.26, 0);
    }
    #[test]
    fn saturation_and_residue() {
        let observe = |x: u32| (x.min(2), x % 4);
        let images: BTreeSet<_> = (0..6).map(observe).collect();
        assert_eq!(images.len(), 6);
        assert_eq!(observe(2).0, observe(3).0);
        assert_ne!(observe(2).1 % 2, observe(3).1 % 2);
        assert_eq!(observe(2), observe(6));
    }
    #[test]
    fn unit_oscillator() {
        let q = |t: f64, p: f64| 2. * t.cos() + p * t.sin();
        let half = std::f64::consts::PI;
        assert!((q(half, 1.) - q(half, -1.)).abs() < 1e-14);
        assert!((q(half / 2., 3.) - 3.).abs() < 1e-14);
        assert!((half - 1e-6).sin().abs().recip() > 9e5);
    }
    #[test]
    fn signed_probes() {
        let z = |[a, b]: [i32; 2]| [a * a, b * b];
        let x = |[a, b]: [i32; 2]| [(a + b).pow(2), (a - b).pow(2)];
        let plus = [1, 1];
        let minus = [1, -1];
        assert_eq!(z(plus), z(minus));
        assert_eq!(x(plus), [4, 0]);
        assert_eq!(x(minus), [0, 4]);
        let lift = |[a, b]: [i32; 2]| [a * a, a * b, b * b];
        assert_eq!(lift(plus), lift([-1, -1]));
        assert_ne!(plus[0], -plus[0]);
    }
    #[test]
    fn lag_channel() {
        let a = [1, 2, 3, 4, 5];
        let mut b = [1, 5, 2, 4, 3];
        let lag = |x: &[i32]| x.windows(2).map(|w| w[0] * w[1]).sum::<i32>();
        assert_ne!(lag(&a), lag(&b));
        b.sort();
        assert_eq!(a, b);
    }
    #[test]
    fn calibrated_rival() {
        use nalgebra::{DMatrix, DVector};
        use stats_core::calibrated_discrimination::efficient_information;
        let info = |k| {
            efficient_information(
                &DVector::from_element(1, 1.),
                &DMatrix::identity(1, 1),
                &DMatrix::from_element(1, 1, k),
            )
            .unwrap()
        };
        assert!(info(0.) < 1e-12);
        assert!((info(1.) - 0.5).abs() < 1e-12);
    }
    #[test]
    fn joint_overlap() {
        let (p, q) = ([1, 2], [2, 1]);
        let mut shared = 0;
        for i in 0..2 {
            for j in 0..2 {
                shared += std::cmp::min(p[i] * p[j], q[i] * q[j]);
            }
        }
        assert_eq!(shared, 6);
        let single: i32 = p.into_iter().zip(q).map(|(a, b)| a.min(b)).sum();
        assert!(shared > single.pow(2));
    }

    #[test]
    #[should_panic(expected = "shared DR3 identity")]
    fn aliased_hosts() {
        let sources = BTreeMap::from([(5, BTreeSet::from([42])), (6, BTreeSet::from([42]))]);
        check_labels([5, 6].into_iter(), &sources);
    }
    #[test]
    fn signed_holdout_loss() {
        let data = [1, 2, 3, 5, 5, 10].map(|tic| Sample {
            tic,
            y: 1.,
            w: 1.,
            x: vec![vec![f64::from(tic % 5 != 0)], vec![1.]],
        });
        let intervals = compare("test", &data, &["zero on held", "constant"], 1);
        assert!(intervals[0].1 < -0.99);
        assert_eq!(intervals[1], (0., 0.));
    }
    #[test]
    #[should_panic(expected = "invalid observation")]
    fn unsupported_weight() {
        compare(
            "test",
            &[Sample {
                tic: 5,
                y: 1.,
                w: f64::INFINITY,
                x: vec![vec![1.]],
            }],
            &["flat"],
            0,
        );
    }
}
