//! E-202 measures the response of stacked velocity residuals to an injection.
//! Q1 uses both its full support and the exact six Q3 coordinates on the
//! original grid. Each bootstrap draw pairs baseline and injected curves.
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
use std::{collections::HashMap, path::PathBuf};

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
        default_value = "data/results/e202/q3_injection_recovery_matched.csv"
    )]
    out_csv: PathBuf,
}

struct GalaxyWithMass {
    log_m200: f64,
    residuals: NormalizedResiduals,
}

#[derive(Debug)]
struct Measurement {
    support: Vec<(usize, f64)>,
    modes: Vec<f64>,
    snr: f64,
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
    let minimum = config.min_galaxies_per_bin;
    let support: Vec<_> = match fixed {
        Some(mask) => {
            if mask.len() != 6 || !mask.windows(2).all(|p| p[0].0 < p[1].0) {
                return None;
            }
            for &(i, x) in mask {
                if stack.x_grid.get(i) != Some(&x) || stack.n_contributing[i] < minimum {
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
            .filter(|&(i, _)| stack.n_contributing[i] >= minimum)
            .collect(),
    };
    if support.len() < 3 {
        return None;
    }
    let mut counts = vec![0; config.n_grid];
    for &(i, _) in &support {
        counts[i] = stack.n_contributing[i];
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
fn clusters(curves: &[NormalizedResiduals]) -> Vec<Vec<usize>> {
    let mut ids = HashMap::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, curve) in curves.iter().enumerate() {
        let group = ids.entry(&curve.name).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[*group].push(i);
    }
    groups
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
        Some([
            self.deltas[n / 2],
            self.deltas[n / 40],
            self.deltas[39 * n / 40],
        ])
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
        let label = if self.fixed.is_some() {
            "matched_q3"
        } else {
            "standard"
        };
        let (base, after) = pair(self.curves, config, self.fixed, alpha)
            .with_context(|| format!("{} {label} lacks usable paired support", self.quartile))?;
        let groups = clusters(self.curves);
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
        for &(_, x) in &base.support {
            let count = groups
                .iter()
                .filter(|group| {
                    group.iter().any(|&i| {
                        let p = &self.curves[i].points;
                        p[0].x <= x && x <= p[p.len() - 1].x
                    })
                })
                .count();
            ensure!(
                count >= config.min_galaxies_per_bin,
                "too few distinct galaxies at {x}"
            );
        }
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

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    ensure!(cli.min_points > 0, "a rotation curve needs measured points");
    ensure!(
        cli.x_min.is_finite() && cli.x_max.is_finite() && cli.x_max > cli.x_min,
        "the radial grid needs finite, increasing limits"
    );
    ensure!(
        cli.cd_dim == 16,
        "the registered D16 controls require cd_dim=16"
    );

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
                    && points.windows(2).all(|w| w[0].x <= w[1].x),
                "rotation curve radii must be finite and sorted"
            );
            galaxies.push(GalaxyWithMass {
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

    let n_total = galaxies.len();
    eprintln!("Normalized {} galaxies ({} skipped)", n_total, skipped);

    // Sort by log(M200) and extract quartiles
    galaxies.sort_by(|a, b| a.log_m200.partial_cmp(&b.log_m200).unwrap());
    let q_size = n_total / 4;
    ensure!(q_size >= 3, "insufficient observations for quartile stacks");

    let q1_galaxies: Vec<NormalizedResiduals> = galaxies[..q_size]
        .iter()
        .map(|g| g.residuals.clone())
        .collect();
    let q3_galaxies: Vec<NormalizedResiduals> = galaxies[2 * q_size..3 * q_size]
        .iter()
        .map(|g| g.residuals.clone())
        .collect();

    let q3_log_m200_min = galaxies[2 * q_size].log_m200;
    let q3_log_m200_max = galaxies[3 * q_size - 1].log_m200;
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
        q3.support.len() >= 6 && q3.support.iter().take(6).enumerate().all(|(i, p)| i == p.0),
        "Q3 has {} valid bins, the matched comparison requires six",
        q3.support.len()
    );
    let q1_seed = cli.seed.wrapping_add(1000);
    let arms = [
        Arm {
            quartile: "Q3",
            curves: &q3_galaxies,
            fixed: None,
            seed: cli.seed,
        },
        Arm {
            quartile: "Q3",
            curves: &q3_galaxies,
            fixed: Some(&q3.support[..6]),
            seed: cli.seed,
        },
        Arm {
            quartile: "Q1",
            curves: &q1_galaxies,
            fixed: None,
            seed: q1_seed,
        },
        Arm {
            quartile: "Q1",
            curves: &q1_galaxies,
            fixed: Some(&q3.support[..6]),
            seed: q1_seed,
        },
    ];
    let mut records = Vec::new();
    for alpha in [0.001, 0.004, 0.01] {
        for arm in &arms {
            records.push(arm.record(&config, alpha, cli.n_bootstrap)?);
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
        assert_eq!(clusters(&curves)[0], vec![0, 8]);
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
        assert_eq!(record[28], "40");
        assert_eq!(record[31], "9");
        assert_eq!(record[32], "40");
    }
}
