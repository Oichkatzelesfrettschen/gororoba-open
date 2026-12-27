//! E-202 measures the response of stacked velocity residuals to an injection.
//! Each quartile uses adaptive support and the same two fixed sets of six
//! and sixteen Q3 coordinates. A bootstrap draw repeats whole targets.
//! Multiplicity weights the stack while distinct targets determine support.
//! Fixed intervals condition on draws that cover every requested bin.
//! The physical origin of the Q3 peak remains open.

use anyhow::{Context, ensure};
use clap::Parser;
use cosmology_core::{
    harmonic_stacking::{
        CdDimensionParams, NormalizedPoint, NormalizedResiduals, StackingConfig,
        fourier_at_wavenumbers, inject_zd_signal, stack_residuals,
    },
    nfw_utils::{nfw_enclosed_mass_from_params, nfw_params_from_mass},
};
use data_core::catalogs::manga::{parse_manga_dapall_csv, parse_manga_rotcurves};
use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
};

const G_KPC_KMS2: f64 = 4.302e-6;

#[derive(Parser)]
#[command(name = "q3-injection-recovery")]
#[command(about = "F2: Q3 mass-quartile injection recovery validation (E-202)")]
struct Cli {
    #[arg(
        long,
        default_value = "data/external/manga/rotcurves/manga_rotcurves_all.csv"
    )]
    rotcurves: PathBuf,

    #[arg(long, default_value = "data/external/manga/dapall_selection.csv")]
    dapall: PathBuf,

    #[arg(long, default_value_t = 16)]
    cd_dim: usize,

    #[arg(long, default_value_t = 8)]
    min_points: usize,

    #[arg(long, default_value_t = 0.5)]
    x_min: f64,

    #[arg(long, default_value_t = 10.0)]
    x_max: f64,

    /// Number of bootstrap resamples.
    #[arg(long, default_value_t = 200)]
    n_bootstrap: usize,

    /// Random seed for bootstrap.
    #[arg(long, default_value_t = 42)]
    seed: u64,

    #[arg(
        long,
        default_value = "data/results/e202/q3_injection_recovery_distinct.csv"
    )]
    out_csv: PathBuf,
}

struct GalaxyWithMass {
    plateifu: String,
    log_m200: f64,
    residuals: NormalizedResiduals,
}

#[derive(Debug)]
struct Measurement {
    support: Vec<(usize, f64)>,
    modes: Vec<f64>,
    snr: f64,
}

/// Count each target once per bin. Discard a draw if the stack accepts fewer
/// visits than the closed radial intervals predict for any bin.
fn distinct_counts(
    curves: &[NormalizedResiduals],
    grid: &[f64],
    observations: &[usize],
) -> Option<Vec<usize>> {
    let mut bins = vec![(HashSet::new(), 0_usize); grid.len()];
    for curve in curves {
        let first = curve.points.first()?;
        let last = curve.points.last()?;
        let start = grid.partition_point(|&x| x < first.x);
        let end = grid.partition_point(|&x| x <= last.x);
        for (ids, visits) in bins.get_mut(start..end)? {
            ids.insert(curve.name.as_str());
            *visits += 1;
        }
    }
    if !bins.iter().map(|(_, visits)| visits).eq(observations) {
        return None;
    }
    Some(bins.iter().map(|(ids, _)| ids.len()).collect())
}

/// Fourier amplitudes and centered RMS use the same measured bins.
/// The fixed mask checks the index and coordinate together so a new grid
/// with the same bin count cannot substitute for matched support.
fn measure(
    curves: &[NormalizedResiduals],
    config: &StackingConfig,
    fixed: Option<&[(usize, f64)]>,
) -> Option<Measurement> {
    let stack = stack_residuals(curves, config);
    if stack.n_galaxies != curves.len() {
        return None;
    }
    let minimum = config.min_galaxies_per_bin;
    let distinct = distinct_counts(curves, &stack.x_grid, &stack.n_contributing)?;
    let support: Vec<_> = match fixed {
        Some(mask) => {
            if !matches!(mask.len(), 6 | 16) {
                return None;
            }
            for (index, &(i, x)) in mask.iter().enumerate() {
                if i != index || stack.x_grid.get(i) != Some(&x) || distinct[i] < minimum {
                    return None;
                }
            }
            mask.to_vec()
        }
        None => stack
            .x_grid
            .iter()
            .copied()
            .enumerate()
            .filter(|&(i, _)| distinct[i] >= minimum)
            .collect(),
    };
    if support.len() < 3 {
        return None;
    }
    let mut counts = vec![0; config.n_grid];
    for &(i, _) in &support {
        counts[i] = distinct[i];
    }
    let values: Vec<_> = support.iter().map(|&(i, _)| stack.delta_stack[i]).collect();
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let rms = (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n).sqrt();
    if !rms.is_finite() || rms < 1e-10 {
        return None;
    }
    let (power, _) = fourier_at_wavenumbers(
        &stack.x_grid,
        &stack.delta_stack,
        &counts,
        minimum,
        &config.cd_params.predicted_wavenumbers(),
    );
    let modes: Vec<_> = power.into_iter().map(|p| p.sqrt() / rms).collect();
    if modes.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let snr = modes.iter().copied().reduce(f64::max)?;
    Some(Measurement {
        support,
        modes,
        snr,
    })
}

fn pair(
    curves: &[NormalizedResiduals],
    config: &StackingConfig,
    fixed: Option<&[(usize, f64)]>,
    alpha: f64,
) -> Option<(Measurement, Measurement)> {
    let base = measure(curves, config, fixed)?;
    let injected = inject_zd_signal(curves, alpha, config.cd_params.cd_dim);
    let after = measure(&injected, config, fixed)?;
    (base.support == after.support).then_some((base, after))
}

/// Each MaNGA object can have several observations. Preserve first-observation
/// order so a catalog with unique objects replays the historical random draws.
fn clusters<'a>(names: impl Iterator<Item = &'a str>) -> Vec<Vec<usize>> {
    let mut ids = HashMap::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, name) in names.enumerate() {
        let group = ids.entry(name).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[*group].push(i);
    }
    groups
}

/// Keep the observation-rank boundaries. A target takes the quartile of its
/// first visit in mass and Plate-IFU order, including visits across a boundary.
fn quartile_indices(galaxies: &mut [GalaxyWithMass]) -> anyhow::Result<[Vec<usize>; 2]> {
    let size = galaxies.len() / 4;
    ensure!(size >= 3, "insufficient observations for quartile stacks");
    galaxies.sort_by(|a, b| {
        a.log_m200
            .total_cmp(&b.log_m200)
            .then_with(|| a.plateifu.cmp(&b.plateifu))
    });
    let mut rank = 0;
    let mut selected = [Vec::new(), Vec::new()];
    for group in clusters(galaxies.iter().map(|g| g.residuals.name.as_str())) {
        let first = &galaxies[group[0]];
        ensure!(
            group
                .iter()
                .all(|&i| galaxies[i].log_m200 == first.log_m200),
            "conflicting halo masses for target {}",
            first.residuals.name
        );
        let quartile = rank / size;
        rank += group.len();
        if matches!(quartile, 0 | 2) {
            selected[quartile / 2].extend(group);
        }
    }
    ensure!(
        selected.iter().all(|q| q.len() >= 3),
        "empty or undersized quartile"
    );
    Ok(selected)
}

#[derive(Default)]
struct Bootstrap {
    deltas: Vec<f64>,
    same_support: usize,
}

impl Bootstrap {
    fn interval(&mut self) -> Option<[f64; 3]> {
        let n = self.deltas.len();
        if n < 10 {
            return None;
        }
        self.deltas.sort_by(f64::total_cmp);
        // Hyndman-Fan type 7 interpolates between adjacent order statistics.
        Some([0.5, 0.025, 0.975].map(|q| {
            let h = (n - 1) as f64 * q;
            let a = self.deltas[h.floor() as usize];
            let b = self.deltas[h.ceil() as usize];
            a + h.fract() * (b - a)
        }))
    }
}

struct Arm<'a> {
    quartile: &'static str,
    curves: &'a [NormalizedResiduals],
    fixed: Option<&'a [(usize, f64)]>,
    seed: u64,
}

impl Arm<'_> {
    fn record(
        &self,
        config: &StackingConfig,
        alpha: f64,
        requested: usize,
    ) -> anyhow::Result<Vec<String>> {
        let label = match self.fixed {
            Some(mask) if mask.len() == 16 => "matched_q3_16bin",
            Some(_) => "matched_q3",
            None => "standard",
        };
        let (base, after) = pair(self.curves, config, self.fixed, alpha)
            .with_context(|| format!("{} {label} lacks usable paired support", self.quartile))?;
        let groups = clusters(self.curves.iter().map(|curve| curve.name.as_str()));
        let contributors = groups
            .iter()
            .filter(|group| {
                group.iter().any(|&i| {
                    let points = &self.curves[i].points;
                    base.support
                        .iter()
                        .any(|&(_, x)| points[0].x <= x && x <= points[points.len() - 1].x)
                })
            })
            .count();
        ensure!(
            contributors >= config.min_galaxies_per_bin,
            "insufficient distinct contributing galaxies"
        );
        let mut rng = ChaCha8Rng::seed_from_u64(self.seed);
        let mut boot = Bootstrap::default();
        for _ in 0..requested {
            let mut sample = Vec::with_capacity(self.curves.len());
            for _ in 0..groups.len() {
                let selected = &groups[rng.random_range(0..groups.len())];
                sample.extend(selected.iter().map(|&i| self.curves[i].clone()));
            }
            if let Some((before, injected)) = pair(&sample, config, self.fixed, alpha) {
                boot.same_support += usize::from(before.support == base.support);
                boot.deltas.push(injected.snr - before.snr);
            }
        }
        let delta = after.snr - base.snr;
        let interval = boot.interval();
        let response = match interval {
            Some([_, lo, _]) if lo > 0.0 && delta > 0.0 => "increase",
            Some([_, _, hi]) if hi < 0.0 && delta < 0.0 => "decrease",
            Some(_) => "unresolved",
            None => "inconclusive",
        };
        eprintln!(
            "{} {label} alpha={alpha:.3} bins={} delta_SNR={delta:.6} bootstrap={}/{requested} response={response}",
            self.quartile,
            base.support.len(),
            boot.deltas.len()
        );
        let mut record = vec![
            self.quartile.to_string(),
            label.to_string(),
            format!("{alpha:.6}"),
            base.snr.to_string(),
            after.snr.to_string(),
            delta.to_string(),
            base.support.len().to_string(),
        ];
        record.extend(match interval {
            Some(values) => values.map(|v| v.to_string()),
            None => std::array::from_fn(|_| "NA".to_string()),
        });
        record.extend(base.modes.iter().chain(&after.modes).map(f64::to_string));
        record.extend([
            groups.len().to_string(),
            base.support
                .iter()
                .map(|(i, _)| i.to_string())
                .collect::<Vec<_>>()
                .join("|"),
            base.support
                .iter()
                .map(|(_, x)| x.to_string())
                .collect::<Vec<_>>()
                .join("|"),
            requested.to_string(),
            boot.deltas.len().to_string(),
            response.to_string(),
            contributors.to_string(),
            self.curves.len().to_string(),
            boot.same_support.to_string(),
        ]);
        Ok(record)
    }
}

fn validate(cli: &Cli) -> anyhow::Result<()> {
    gororoba_cli_physics::check_distinct_paths(&cli.out_csv, &cli.rotcurves)?;
    gororoba_cli_physics::check_distinct_paths(&cli.out_csv, &cli.dapall)?;
    ensure!(cli.min_points > 0, "a rotation curve needs measured points");
    ensure!(
        cli.x_min >= 0.0 && cli.x_max.is_finite() && cli.x_max > cli.x_min,
        "the radial grid needs finite, nonnegative, increasing limits"
    );
    ensure!(
        cli.cd_dim == 16,
        "the registered D16 controls require cd_dim=16"
    );
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    validate(&cli)?;

    eprintln!("Loading MaNGA rotation curves...");
    let rotcurves = parse_manga_rotcurves(&cli.rotcurves).map_err(|e| anyhow::anyhow!(e))?;
    let dapall = parse_manga_dapall_csv(&cli.dapall).map_err(|e| anyhow::anyhow!(e))?;
    let dapall_map: HashMap<String, _> = dapall
        .into_iter()
        .map(|e| (e.plateifu.clone(), e))
        .collect();

    let mut galaxies: Vec<GalaxyWithMass> = Vec::new();
    let mut skipped = 0usize;

    for galaxy in &rotcurves {
        let meta = match dapall_map.get(&galaxy.plateifu) {
            Some(m) => m,
            None => {
                skipped += 1;
                continue;
            }
        };

        let log_m200 = meta.estimated_log_m200();
        if !log_m200.is_finite() {
            skipped += 1;
            continue;
        }
        let m200 = 10.0_f64.powf(log_m200);
        let nfw = nfw_params_from_mass(m200, meta.z);
        let r_s = nfw.r_s_kpc;

        let points: Vec<NormalizedPoint> = galaxy
            .points
            .iter()
            .filter_map(|pt| {
                if pt.r_kpc <= 0.0 || r_s <= 0.0 {
                    return None;
                }
                let x = pt.r_kpc / r_s;
                let m_enc = nfw_enclosed_mass_from_params(pt.r_kpc, &nfw);
                let v_sq = G_KPC_KMS2 * m_enc / pt.r_kpc;
                let v_nfw = v_sq.max(0.0).sqrt();
                if v_nfw < 1.0 {
                    return None;
                }
                let delta_v = (pt.v_obs_km_s - v_nfw) / v_nfw;
                let delta_v_err = pt.v_err_km_s / v_nfw;
                if !delta_v.is_finite() || !delta_v_err.is_finite() {
                    return None;
                }
                Some(NormalizedPoint {
                    x,
                    delta_v,
                    delta_v_err,
                })
            })
            .collect();

        if points.len() >= cli.min_points {
            ensure!(!meta.mangaid.is_empty(), "missing MaNGA object identifier");
            ensure!(
                points.iter().all(|p| p.x.is_finite())
                    && points.windows(2).all(|w| w[0].x < w[1].x),
                "rotation curve radii must be finite and strictly increasing"
            );
            galaxies.push(GalaxyWithMass {
                plateifu: galaxy.plateifu.clone(),
                log_m200,
                residuals: NormalizedResiduals {
                    name: meta.mangaid.clone(),
                    r_s_kpc: r_s,
                    points,
                },
            });
        } else {
            skipped += 1;
        }
    }

    eprintln!(
        "Normalized {} observations ({} skipped)",
        galaxies.len(),
        skipped
    );
    let [q1, q3] = quartile_indices(&mut galaxies)?;
    let q1_galaxies: Vec<NormalizedResiduals> =
        q1.iter().map(|&i| galaxies[i].residuals.clone()).collect();
    let q3_galaxies: Vec<NormalizedResiduals> =
        q3.iter().map(|&i| galaxies[i].residuals.clone()).collect();

    let q3_log_m200_min = galaxies[q3[0]].log_m200;
    let q3_log_m200_max = galaxies[q3[q3.len() - 1]].log_m200;
    eprintln!(
        "Q3: N={}, log(M200)=[{:.2}, {:.2}]",
        q3_galaxies.len(),
        q3_log_m200_min,
        q3_log_m200_max
    );
    eprintln!("Q1 control: N={}", q1_galaxies.len());

    let cd_params = CdDimensionParams::new(cli.cd_dim);
    let config = StackingConfig {
        x_min: cli.x_min,
        x_max: cli.x_max,
        n_grid: 200,
        min_galaxies_per_bin: 3,
        inverse_variance_weighting: true,
        cd_params,
        exclude_psf_flagged: false,
    };
    let q3 = measure(&q3_galaxies, &config, None).context("Q3 lacks usable radial support")?;
    ensure!(
        q3.support.len() >= 16
            && q3
                .support
                .iter()
                .take(16)
                .enumerate()
                .all(|(i, p)| i == p.0),
        "Q3 has {} valid bins, the matched comparison requires bins 0 through 15",
        q3.support.len()
    );
    let q1_seed = cli.seed.wrapping_add(1000);
    let mut records = Vec::new();
    for alpha in [0.001, 0.004, 0.01] {
        for (quartile, curves, seed) in [
            ("Q3", &q3_galaxies, cli.seed),
            ("Q1", &q1_galaxies, q1_seed),
        ] {
            for fixed in [None, Some(&q3.support[..6]), Some(&q3.support[..16])] {
                let arm = Arm {
                    quartile,
                    curves,
                    fixed,
                    seed,
                };
                records.push(arm.record(&config, alpha, cli.n_bootstrap)?);
            }
        }
    }

    let mut headers = [
        "quartile",
        "config",
        "alpha_zd",
        "baseline_snr",
        "injected_snr",
        "delta_snr",
        "n_valid_bins",
        "boot_median",
        "boot_lo_95",
        "boot_hi_95",
    ]
    .map(String::from)
    .to_vec();
    for suffix in ["base", "inj"] {
        headers.extend((1..=config.cd_params.n_modes).map(|n| format!("mode{n}_{suffix}")));
    }
    headers.extend(
        [
            "n_galaxies",
            "support_indices",
            "support_x",
            "n_bootstrap_requested",
            "n_bootstrap_success",
            "response",
            "n_contributing_galaxies",
            "n_observations",
            "n_bootstrap_same_support",
        ]
        .map(String::from),
    );

    let mut wtr = csv::Writer::from_path(&cli.out_csv)?;
    wtr.write_record(headers)?;
    for record in records {
        wtr.write_record(record)?;
    }
    wtr.flush()?;
    eprintln!(
        "Responses measure the change in SNR under injection. The physical origin remains open."
    );
    eprintln!("Results written to {:?}", cli.out_csv);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (StackingConfig, Vec<NormalizedResiduals>) {
        let config = StackingConfig {
            x_min: 0.5,
            x_max: 10.0,
            n_grid: 200,
            min_galaxies_per_bin: 3,
            ..StackingConfig::default()
        };
        let curves = (0..8)
            .map(|i| NormalizedResiduals {
                name: format!("object-{i}"),
                r_s_kpc: 1.0,
                points: vec![
                    NormalizedPoint {
                        x: 0.5,
                        delta_v: 0.01 * i as f64,
                        delta_v_err: 0.1,
                    },
                    NormalizedPoint {
                        x: 10.0,
                        delta_v: 1.0,
                        delta_v_err: 0.1,
                    },
                ],
            })
            .collect();
        (config, curves)
    }

    #[test]
    fn matched_mask_uses_exact_coordinates_and_rejects_missing_support() {
        let (config, mut curves) = fixture();
        let full = measure(&curves, &config, None).unwrap();
        let mask = &full.support[..6];
        assert_eq!(full.support.len(), 200);
        let matched = measure(&curves, &config, Some(mask)).unwrap();
        assert_eq!(matched.support, mask);
        assert_ne!(matched.snr.to_bits(), full.snr.to_bits());
        assert!(measure(&curves, &config, Some(&mask[..5])).is_none());
        let short = StackingConfig {
            x_max: 0.74,
            ..config.clone()
        };
        assert!(measure(&curves, &short, Some(mask)).is_none());
        for curve in &mut curves {
            curve.points[1].x = mask[4].1;
        }
        assert!(measure(&curves, &config, Some(mask)).is_none());
        assert!(measure(&[], &config, None).is_none());
    }

    #[test]
    fn matched_bootstrap_resamples_objects_and_reports_missing_intervals() {
        let (config, mut curves) = fixture();
        curves.push(curves[0].clone());
        assert_eq!(
            clusters(curves.iter().map(|g| g.name.as_str()))[0],
            vec![0, 8]
        );
        let full = measure(&curves, &config, None).unwrap();
        let arm = Arm {
            quartile: "Q1",
            curves: &curves,
            fixed: Some(&full.support[..6]),
            seed: 42,
        };
        let missing = arm.record(&config, 0.004, 0).unwrap();
        assert_eq!(&missing[7..10], &["NA", "NA", "NA"]);
        assert_eq!(missing[29], "inconclusive");
        let record = arm.record(&config, 0.004, 40).unwrap();
        assert_eq!(record[6], "6");
        assert_ne!(record[8], record[9]);
        assert_eq!(record[24], "8");
        assert_eq!(record[25], "0|1|2|3|4|5");
        assert_eq!(record[27], "40");
        assert!((10..=40).contains(&record[28].parse::<usize>().unwrap()));
        assert_eq!(record[31], "9");
        assert_eq!(record[32], record[28]);
    }

    #[test]
    fn repeated_targets_cannot_supply_missing_outer_bins() {
        let (config, mut curves) = fixture();
        let full = measure(&curves, &config, None).unwrap();
        let mask = &full.support[..16];
        for curve in &mut curves[2..] {
            curve.points[1].x = mask[5].1;
        }
        curves.push(curves[0].clone());
        assert_eq!(measure(&curves, &config, None).unwrap().support, &mask[..6]);
        assert!(pair(&curves, &config, Some(mask), 0.004).is_none());
        curves[2].points[1].x = mask[15].1;
        let (before, after) = pair(&curves, &config, Some(mask), 0.004).unwrap();
        assert_eq!(before.support, mask);
        assert_eq!(after.support, mask);
        let mut shifted = mask.to_vec();
        shifted[15].1 += 1e-6;
        assert!(measure(&curves, &config, Some(&shifted)).is_none());
        let arm = Arm {
            quartile: "Q3",
            curves: &curves,
            fixed: Some(mask),
            seed: 42,
        };
        let record = arm.record(&config, 0.004, 200).unwrap();
        assert_eq!(record[1], "matched_q3_16bin");
        assert_eq!(record[6], "16");
        assert_eq!(record[27], "200");
        assert!((1..200).contains(&record[28].parse::<usize>().unwrap()));
        assert_eq!(record[32], record[28]);
    }

    #[test]
    fn tied_masses_keep_whole_targets_in_deterministic_quartiles() {
        let (_, curves) = fixture();
        let mut galaxies: Vec<_> = (0..12)
            .map(|i| {
                let mut residuals = curves[0].clone();
                residuals.name = format!("id-{}", if i == 10 { 2 } else { i });
                GalaxyWithMass {
                    plateifu: format!("plate-{i:02}"),
                    log_m200: 12.0,
                    residuals,
                }
            })
            .collect();
        let expected = [vec![0, 1, 2, 10], vec![5, 6, 7]];
        assert_eq!(quartile_indices(&mut galaxies).unwrap(), expected);
        galaxies.reverse();
        assert_eq!(quartile_indices(&mut galaxies).unwrap(), expected);
        galaxies[10].log_m200 = 13.0;
        assert!(quartile_indices(&mut galaxies).is_err());
    }

    #[test]
    fn bootstrap_percentiles_interpolate_between_order_statistics() {
        let mut boot = Bootstrap {
            deltas: (0..10).rev().map(f64::from).collect(),
            ..Bootstrap::default()
        };
        let [median, lo, hi] = boot.interval().unwrap();
        assert!((median - 4.5).abs() < 1e-14);
        assert!((lo - 0.225).abs() < 1e-14);
        assert!((hi - 8.775).abs() < 1e-14);
    }

    #[test]
    fn cli_rejects_output_aliases_and_invalid_grids() {
        let dir = tempfile::tempdir().unwrap();
        let mut cli = Cli::parse_from(["q3-injection-recovery"]);
        assert_eq!(cli.seed, 42);
        assert!(cli.out_csv.ends_with("q3_injection_recovery_distinct.csv"));
        cli.rotcurves = dir.path().join("curves.csv");
        cli.dapall = dir.path().join("dapall.csv");
        cli.out_csv = cli.dapall.clone();
        assert!(validate(&cli).is_err());
        cli.out_csv = cli.rotcurves.clone();
        assert!(validate(&cli).is_err());
        cli.out_csv = dir.path().join("output.csv");
        assert!(validate(&cli).is_ok());
        cli.x_max = cli.x_min;
        assert!(validate(&cli).is_err());
        cli.x_max = 10.0;
        cli.min_points = 0;
        assert!(validate(&cli).is_err());
    }
}
