//! MaNGA measurement support, nominal phase tests and paired response.
use anyhow::{Context, Result, ensure};
use clap::Parser;
use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

#[derive(Parser, Debug)]
#[command(
    name = "manga-null-synthesis",
    about = "Aggregate E-183/E-194/E-201/E-202 outputs into one synthesis"
)]
struct Cli {
    /// Root of the results tree (the four experiment dirs live below it).
    #[arg(long, default_value = "data/results")]
    results_root: PathBuf,

    /// Output stem (`<stem>.csv` and `<stem>.md` are written).
    /// Default lands under data/output/audit/ to keep generated reports in
    /// the per-run artifact lane the governance gate already skips.
    #[arg(long, default_value = "data/output/audit/manga_measurement_support")]
    output_stem: PathBuf,

    /// E-183 stacking dimension list. Each value D must have a
    /// corresponding `manga_stack_D{D}.csv` in `<root>/e183/`.
    #[arg(long, value_delimiter = ',', default_values_t = [16usize, 64, 256, 1024])]
    e183_dims: Vec<usize>,

    /// Override the E-194 Rayleigh CSV path.
    #[arg(long, alias = "e192-csv")]
    e194_csv: Option<PathBuf>,

    /// Override the E-201 face-on CSV path.
    #[arg(long)]
    e201_csv: Option<PathBuf>,

    /// Override the E-202 injection CSV path.
    #[arg(long)]
    e202_csv: Option<PathBuf>,
}

/// One row of the flat output table.
#[derive(Debug, Clone)]
struct Row {
    experiment: &'static str,
    dataset_label: String,
    statistic: &'static str,
    value: f64,
    n: i64,
    note: String,
}

fn fmt_value(v: f64) -> String {
    if v.is_nan() {
        "NaN".to_string()
    } else if v.abs() < 1.0e-3 || v.abs() >= 1.0e6 {
        format!("{:.6e}", v)
    } else {
        format!("{:.6}", v)
    }
}

fn row(
    experiment: &'static str,
    label: &str,
    statistic: &'static str,
    value: f64,
    n: i64,
    note: &str,
) -> Row {
    Row {
        experiment,
        dataset_label: label.into(),
        statistic,
        value,
        n,
        note: note.into(),
    }
}

struct Table {
    header: csv::StringRecord,
    rows: Vec<csv::StringRecord>,
}
impl Table {
    fn read(path: &Path) -> Result<Self> {
        let mut csv =
            csv::Reader::from_path(path).with_context(|| format!("open {}", path.display()))?;
        let header = csv.headers()?.clone();
        let rows = csv.records().collect::<csv::Result<Vec<_>>>()?;
        ensure!(
            !rows.is_empty()
                && header
                    .iter()
                    .collect::<std::collections::HashSet<_>>()
                    .len()
                    == header.len(),
            "empty table or duplicate column in {}",
            path.display()
        );
        Ok(Self { header, rows })
    }
    fn field<'a>(&self, r: &'a csv::StringRecord, k: &str) -> Result<&'a str> {
        let i = self
            .header
            .iter()
            .position(|s| s == k)
            .with_context(|| format!("missing {k}"))?;
        r.get(i).filter(|s| !s.is_empty()).context("empty field")
    }
    fn value(&self, r: &csv::StringRecord, k: &str) -> Result<f64> {
        let v = self.field(r, k)?.parse::<f64>()?;
        ensure!(v.is_finite(), "nonfinite {k}");
        Ok(v)
    }
}

fn process_e183(root: &Path, dims: &[usize]) -> Result<Vec<Row>> {
    ensure!(
        dims.len() >= 2
            && dims.iter().collect::<std::collections::HashSet<_>>().len() == dims.len(),
        "need distinct dimensions"
    );
    let mut grid = vec![];
    let mut ranges: Vec<(f64, f64)> = vec![];
    for (j, d) in dims.iter().enumerate() {
        let t = Table::read(&root.join(format!("e183/manga_stack_D{d}.csv")))?;
        let mut coords: Vec<(f64, usize)> = vec![];
        for (i, r) in t.rows.iter().enumerate() {
            let x = t.value(r, "x")?;
            let n = t.field(r, "n_contributing")?.parse::<usize>()?;
            let v = t.value(r, "delta_stack")?;
            ensure!(i == 0 || x > coords[i - 1].0, "unordered grid");
            coords.push((x, n));
            if j == 0 {
                ranges.push((v, v))
            } else {
                let pair = ranges.get_mut(i).context("longer grid")?;
                *pair = (pair.0.min(v), pair.1.max(v));
            }
        }
        if j == 0 {
            grid = coords;
        } else {
            ensure!(grid == coords, "grid or support mismatch");
        }
    }
    let supported: Vec<_> = ranges
        .iter()
        .zip(&grid)
        .filter_map(|(&(a, b), &(_, n))| (n >= 10).then_some(b - a))
        .collect();
    ensure!(!supported.is_empty(), "empty radial support");
    let label = format!("{dims:?}");
    let count = supported.len() as i64;
    let max = supported.iter().copied().fold(0., f64::max);
    Ok(vec![
        row(
            "E-183",
            &label,
            "dim_invariance_max_delta_stack",
            max,
            count,
            if max <= 1e-12 {
                "Radial means agree within 1e-12. This stage precedes the harmonic projection."
            } else {
                "Radial means differ across dimensions."
            },
        ),
        row(
            "E-183",
            &label,
            "dim_invariance_min_delta_stack",
            supported.iter().copied().fold(f64::INFINITY, f64::min),
            count,
            "Supported rows only.",
        ),
        row(
            "E-183",
            &label,
            "dim_invariance_n_bins",
            count as f64,
            count,
            "Historical bins with at least ten contributing curves.",
        ),
    ])
}

fn process_e194(path: &Path) -> Result<Vec<Row>> {
    let t = Table::read(path)?;
    assess_phases(&t)
}

fn assess_phases(t: &Table) -> Result<Vec<Row>> {
    let mut out = vec![];
    let mut sample = None;
    let mut seen = std::collections::BTreeSet::new();
    let mut rmax = 0.0_f64;
    let mut min_p = 1.0_f64;
    let counted = t.header.iter().any(|name| name == "n_valid");
    for r in &t.rows {
        let m = t.field(r, "mode")?.parse::<usize>()?;
        let n = t.field(r, "n_gal")?.parse::<i64>()?;
        let contributing = if counted {
            t.field(r, "n_valid")?.parse::<i64>()?
        } else {
            n
        };
        let v = t.value(r, "rayleigh_r")?;
        let p = t.value(r, "rayleigh_p")?;
        ensure!(
            (1..=7).contains(&m)
                && (t.value(r, "k")? - std::f64::consts::TAU * m as f64 / 7.0).abs() <= 0.00000051
                && p + 0.00000051 >= (-(n as f64) * (v + 0.00000051).powi(2)).exp()
                && seen.insert(m)
                && (2..=n).contains(&contributing)
                && sample.get_or_insert(n) == &n
                && (0.0..=1.).contains(&v)
                && (0.0..=1.).contains(&p),
            "invalid phase row"
        );
        rmax = rmax.max(v);
        min_p = min_p.min(p);
        let log_probability = -(contributing as f64) * v * v;
        if counted {
            ensure!(
                p > 0. && (p.ln() - log_probability).abs() <= 1e-10,
                "inconsistent phase count or probability"
            );
        }
        if !counted {
            // Legacy probabilities and R were rounded independently to six places.
            let low_r = (v - 0.00000051).max(0.);
            ensure!(
                p <= (-2. * low_r.powi(2)).exp() + 0.00000051,
                "impossible legacy phase probability"
            );
        }
        let logp = log_probability / std::f64::consts::LN_10;
        out.push(row(
            "E-194",
            &m.to_string(),
            "nominal_log10_p",
            logp,
            contributing,
            if logp < (0.05 / t.rows.len() as f64).log10() {
                "The nominal tail crosses the Bonferroni threshold under independent uniform phases."
            } else {
                "The nominal tail does not cross the Bonferroni threshold."
            },
        ));
    }
    ensure!(seen.into_iter().eq(1..=7), "expected modes 1 through 7");
    let n = sample.context("missing sample")?;
    out.push(row(
        "E-194",
        "all",
        "rayleigh_p_min",
        min_p,
        n,
        if counted {
            "Nominal independent phase model."
        } else {
            "Reported to six decimals. Zero denotes rounding."
        },
    ));
    out.push(row(
        "E-194",
        "all",
        "rayleigh_r_max",
        rmax,
        n,
        "Test correlated selection and residual geometry before attribution.",
    ));
    out.push(row(
        "E-194",
        "all",
        "rayleigh_n_galaxies",
        n as f64,
        n,
        if counted {
            "Input curves. Each mode uses its own positive-power count."
        } else {
            "Catalog size. Nominal tails assume all input curves contribute."
        },
    ));
    Ok(out)
}

fn process_e201(path: &Path) -> Result<Vec<Row>> {
    let t = Table::read(path)?;
    let mut out = vec![];
    for label in ["fixed_gamma", "free_gamma"] {
        let mut records = t
            .rows
            .iter()
            .filter(|r| t.field(r, "analysis").ok() == Some(label));
        let r = records.next().context("missing noise model")?;
        ensure!(
            records.next().is_none() && t.rows.len() == 2,
            "unexpected noise model"
        );
        let n = t.field(r, "n_galaxies")?.parse::<i64>()?;
        ensure!(n > 0, "empty group");
        let mut invalid = 0;
        for i in 1..=7 {
            let obs = t.value(r, &format!("r_obs_mode{i}"))?;
            ensure!((0.0..=1.).contains(&obs), "impossible resultant length");
            let pred = t.value(r, &format!("r_pred_mode{i}"))?;
            invalid += usize::from(!(0.0..=1.).contains(&pred));
        }
        out.push(row(
            "E-201",
            label,
            "predictions_outside_unit_interval",
            invalid as f64,
            7,
            if invalid > 0 {
                "Reject this mean function for resultant length."
            } else {
                "Range check passes. Covariance still needs calibration."
            },
        ));
        out.push(row(
            "E-201",
            label,
            "face_on_corrected_alpha_zd",
            t.value(r, "corrected_alpha_zd")?,
            n,
            "Descriptive fit. The jackknife samples overlap.",
        ));
    }
    Ok(out)
}

fn spectrum(x: &[f64]) -> Result<(usize, f64)> {
    use cosmology_core::harmonic_stacking::predicted_wavenumbers_cd;
    use nalgebra::DMatrix;
    ensure!(
        x.len() >= 3 && x.iter().all(|v| v.is_finite()) && x.windows(2).all(|w| w[0] < w[1]),
        "invalid radii"
    );
    let k = predicted_wavenumbers_cd(16);
    let mut mat = DMatrix::from_fn(x.len(), 2 * k.len(), |i, j| {
        let angle = x[i] * k[j / 2];
        if j % 2 == 0 { angle.sin() } else { angle.cos() }
    });
    let mean = x.iter().sum::<f64>() / x.len() as f64;
    let norm = x.iter().map(|v| (v - mean).powi(2)).sum::<f64>();
    for mut col in mat.column_iter_mut() {
        let level = col.mean();
        let slope = x
            .iter()
            .zip(col.iter())
            .map(|(v, y)| (v - mean) * y)
            .sum::<f64>()
            / norm;
        for (i, y) in col.iter_mut().enumerate() {
            *y -= level + slope * (x[i] - mean);
        }
    }
    let s = mat.svd(false, false).singular_values;
    let rank = s.iter().filter(|&&v| v > 1e-10 * s[0]).count();
    ensure!(rank > 0, "zero design");
    Ok((rank, s[0] / s[rank - 1]))
}

fn process_e202(path: &Path) -> Result<Vec<Row>> {
    assess_injections(&Table::read(path)?)
}

fn assess_injections(t: &Table) -> Result<Vec<Row>> {
    let mut out = vec![];
    let mut seen = std::collections::BTreeSet::new();
    let mut support = std::collections::BTreeMap::new();
    let mut arms_by_name = std::collections::BTreeMap::new();
    let matched = t.header.iter().any(|k| k == "support_x");
    for r in &t.rows {
        let q = t.field(r, "quartile")?;
        let cfg = t.field(r, "config")?;
        let alpha = t.value(r, "alpha_zd")?;
        let n = t.field(r, "n_valid_bins")?.parse::<i64>()?;
        let base = t.value(r, "baseline_snr")?;
        let delta = t.value(r, "delta_snr")?;
        ensure!(
            alpha > 0.
                && n > 0
                && seen.insert((q, cfg, alpha.to_bits()))
                && (t.value(r, "injected_snr")? - base - delta).abs() < 2e-6,
            "invalid injection"
        );
        let label = format!("{q}/{cfg} alpha={alpha}");
        let name = match (q, cfg) {
            ("Q3", "matched_q3_16bin") => "q3_16bin_delta_snr",
            ("Q1", "matched_q3_16bin") => "q1_16bin_delta_snr",
            ("Q3", "matched_q3") => "q3_6bin_delta_snr",
            ("Q3", "standard") => "q3_standard_delta_snr",
            ("Q1", "standard") => "q1_standard_delta_snr",
            ("Q1", "synthetic_6bin" | "6bin" | "matched_q3") => "q1_6bin_delta_snr",
            _ => anyhow::bail!("unknown injection arm"),
        };
        let note = if cfg == "synthetic_6bin" || cfg == "6bin" {
            format!("Historical control has {n} bins. Its interval lacks resampling evidence.")
        } else {
            let mut result = String::new();
            if matched {
                let x = t
                    .field(r, "support_x")?
                    .split('|')
                    .map(str::parse::<f64>)
                    .collect::<Result<Vec<_>, _>>()?;
                let ix = t
                    .field(r, "support_indices")?
                    .split('|')
                    .map(str::parse::<usize>)
                    .collect::<Result<Vec<_>, _>>()?;
                ensure!(
                    x.len() == n as usize
                        && ix.len() == x.len()
                        && ix.windows(2).all(|p| p[0] < p[1])
                        && ix.iter().all(|&i| i < 200)
                        && ix
                            .iter()
                            .zip(&x)
                            .all(|(&i, &v)| (v - (0.5 + i as f64 * (9.5 / 199.))).abs() < 1e-12)
                        && ix.starts_with(&[0, 1, 2, 3, 4, 5]),
                    "bad support"
                );
                for (suffix, score) in [("base", base), ("inj", t.value(r, "injected_snr")?)] {
                    let mut peak = 0.0_f64;
                    for mode in 1..=7 {
                        let v = t.value(r, &format!("mode{mode}_{suffix}"))?;
                        ensure!(v >= 0., "negative mode score");
                        peak = peak.max(v);
                    }
                    ensure!((score - peak).abs() <= 1e-12, "peak disagrees with modes");
                }
                let key = (q, cfg);
                let reference = arms_by_name
                    .entry(key)
                    .or_insert_with(|| (ix.clone(), x.clone(), base));
                ensure!(
                    reference == &(ix.clone(), x.clone(), base),
                    "baseline changes across injections"
                );
                let (rank, condition) = spectrum(&x)?;
                if cfg.starts_with("matched_q3") {
                    ensure!(
                        n == if cfg == "matched_q3" { 6 } else { 16 },
                        "wrong fixed mask size"
                    );
                    let entry = support
                        .entry((cfg, alpha.to_bits()))
                        .or_insert_with(|| (ix.clone(), x.clone()));
                    ensure!(entry == &(ix, x), "different matched support");
                }
                let requested = t.field(r, "n_bootstrap_requested")?.parse::<usize>()?;
                let success = t.field(r, "n_bootstrap_success")?.parse::<usize>()?;
                let same = t.field(r, "n_bootstrap_same_support")?.parse::<usize>()?;
                ensure!(
                    same <= success && success <= requested,
                    "invalid resampling counts"
                );
                write!(
                    result,
                    "D16 sine/cosine rank {rank} after offset and slope, condition {condition:.3e}. Same support {same}/{success} successful of {requested}. "
                )?;
                for field in ["boot_lo_95", "boot_hi_95", "boot_median"] {
                    ensure!(
                        (success < 10) == (t.field(r, field)? == "NA"),
                        "draw count disagrees with interval"
                    );
                }
                ensure!(
                    !cfg.starts_with("matched_q3") || same == success,
                    "support changed in fixed arm"
                );
                if success < 10 {
                    ensure!(
                        t.field(r, "response")? == "inconclusive",
                        "response without interval"
                    );
                    result.push_str("Insufficient draws.");
                }
            } else {
                ensure!(
                    !cfg.starts_with("matched_q3"),
                    "missing matched coordinates"
                );
                result.push_str("Historical interval. ");
            }
            if t.field(r, "boot_lo_95")? != "NA" {
                let lo = t.value(r, "boot_lo_95")?;
                let hi = t.value(r, "boot_hi_95")?;
                let median = t.value(r, "boot_median")?;
                ensure!(lo <= median && median <= hi, "invalid interval");
                let sign = if lo > 0. && delta > 0. {
                    "increase"
                } else if hi < 0. && delta < 0. {
                    "decrease"
                } else {
                    "unresolved"
                };
                ensure!(
                    !matched || t.field(r, "response")? == sign,
                    "response contradicts interval"
                );
                write!(result, "[{lo:.6},{hi:.6}] {sign}")?;
            }
            result
        };
        out.push(row("E-202", &label, name, delta, n, &note));
        if q == "Q3" {
            out.push(row(
                "E-202",
                &label,
                "q3_baseline_snr",
                base,
                n,
                "Baseline maximum across modes.",
            ));
        }
    }
    let mut arms = vec![("Q3", "standard"), ("Q1", "standard")];
    if matched {
        arms.extend([("Q3", "matched_q3"), ("Q1", "matched_q3")]);
        if arms_by_name
            .keys()
            .any(|&(_, cfg)| cfg == "matched_q3_16bin")
        {
            arms.extend([("Q1", "matched_q3_16bin"), ("Q3", "matched_q3_16bin")]);
            for q in ["Q1", "Q3"] {
                let (_, full, _) = arms_by_name
                    .get(&(q, "standard"))
                    .context("missing full arm")?;
                let (_, mask, _) = arms_by_name
                    .get(&(q, "matched_q3_16bin"))
                    .context("missing 16-bin arm")?;
                ensure!(
                    full.starts_with(mask) && (q != "Q3" || full == mask),
                    "wrong ordered mask"
                );
            }
        }
        for q in ["Q1", "Q3"] {
            let (_, full, _) = arms_by_name
                .get(&(q, "standard"))
                .context("missing full support")?;
            let (_, mask, _) = arms_by_name
                .get(&(q, "matched_q3"))
                .context("missing fixed support")?;
            ensure!(full.starts_with(mask), "mask absent from full grid");
        }
    } else {
        arms.push(("Q1", "synthetic_6bin"));
    }
    ensure!(
        seen.len() == 3 * arms.len()
            && [0.001_f64, 0.004, 0.01].iter().all(|a| arms
                .iter()
                .all(|&(q, c)| seen.contains(&(q, c, a.to_bits())))),
        "incomplete registered arms"
    );
    Ok(out)
}
fn write_csv(path: &Path, rows: &[Row]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut wtr = csv::Writer::from_path(path)?;
    wtr.write_record([
        "experiment",
        "dataset_label",
        "statistic",
        "value",
        "n",
        "note",
    ])?;
    for r in rows {
        wtr.write_record([
            r.experiment,
            &r.dataset_label,
            r.statistic,
            &fmt_value(r.value),
            &r.n.to_string(),
            &r.note,
        ])?;
    }
    wtr.flush()?;
    Ok(())
}

fn write_markdown(path: &Path, rows: &[Row]) -> Result<()> {
    let mut s = String::new();
    writeln!(s, "# MaNGA measurement support").unwrap();
    writeln!(s).unwrap();
    writeln!(
        s,
        "Generated by `manga-null-synthesis` from the four upstream MaNGA experiments.",
    )
    .unwrap();
    writeln!(s).unwrap();
    writeln!(s, "## Per-experiment summary").unwrap();
    writeln!(s).unwrap();
    let mut last_exp = "";
    for r in rows {
        if r.experiment != last_exp {
            writeln!(s).unwrap();
            writeln!(s, "### {}", r.experiment).unwrap();
            writeln!(s).unwrap();
            writeln!(s, "| sample | statistic | value | n | note |").unwrap();
            writeln!(s, "|---|---|---|---|---|").unwrap();
            last_exp = r.experiment;
        }
        writeln!(
            s,
            "| {} | `{}` | {} | {} | {} |",
            r.dataset_label,
            r.statistic,
            fmt_value(r.value),
            r.n,
            r.note,
        )
        .unwrap();
    }
    writeln!(s).unwrap();
    writeln!(s, "## Synthesis").unwrap();
    writeln!(
        s,
        "The tests measure radial agreement, nominal phase uniformity, admissible noise predictions and response to an injected template separately. Physical attribution needs a calibrated joint null and a successful positive control."
    )?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, s)?;
    Ok(())
}
fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut rows = Vec::<Row>::new();

    let e194_path = cli
        .e194_csv
        .clone()
        .unwrap_or_else(|| cli.results_root.join("e183/galaxy_phase_coherence.csv"));
    let e201_path = cli
        .e201_csv
        .clone()
        .unwrap_or_else(|| cli.results_root.join("e201/face_on_red_noise_rayleigh.csv"));
    let e202_path = cli
        .e202_csv
        .clone()
        .unwrap_or_else(|| cli.results_root.join("e202/q3_injection_recovery.csv"));

    rows.extend(process_e183(&cli.results_root, &cli.e183_dims)?);
    rows.extend(process_e194(&e194_path)?);
    rows.extend(process_e201(&e201_path)?);
    rows.extend(process_e202(&e202_path)?);

    let csv_path = cli.output_stem.with_extension("csv");
    let md_path = cli.output_stem.with_extension("md");
    write_csv(&csv_path, &rows)?;
    write_markdown(&md_path, &rows)?;
    println!(
        "Wrote {} ({} rows) and {}",
        csv_path.display(),
        rows.len(),
        md_path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nuisance_fit_reduces_six_bin_rank() {
        let x: Vec<_> = (0..6).map(|i| 0.5 + i as f64 * 9.5 / 199.).collect();
        assert_eq!(spectrum(&x).unwrap().0, 4);
        assert!(spectrum(&[1., 1., 2.]).is_err());
    }
    #[test]
    fn missing_arm_and_invalid_intervals_fail_closed() {
        let path = repo_root::path!("data/results/e202/q3_injection_recovery_matched.csv");
        let mut records = Table::read(&path).unwrap();
        assert!(assess_injections(&records).is_ok());
        let valid = records.rows[0].clone();
        for (key, replacement) in [
            ("mode1_base", "999"),
            ("n_bootstrap_success", "0"),
            ("boot_hi_95", "NA"),
            ("boot_median", "999"),
            ("response", "decrease"),
            ("support_indices", "0|1|2|3|4|200"),
        ] {
            records.rows[0] = records
                .header
                .iter()
                .zip(&valid)
                .map(|(k, v)| if k == key { replacement } else { v })
                .collect();
            assert!(assess_injections(&records).is_err(), "{key}");
        }
        records.rows[0] = valid;
        records.rows.retain(|r| r.get(2) != Some("0.004000"));
        assert!(assess_injections(&records).is_err());
    }

    #[test]
    fn phase_counts_exclude_zero_power_and_bind_the_tail() {
        let mut table = Table {
            header: csv::StringRecord::from(vec![
                "mode",
                "k",
                "rayleigh_r",
                "rayleigh_p",
                "n_gal",
                "n_valid",
            ]),
            rows: (1..=7)
                .map(|m| {
                    csv::StringRecord::from(vec![
                        m.to_string(),
                        (std::f64::consts::TAU * m as f64 / 7.).to_string(),
                        "0.5".into(),
                        (-3.25_f64).exp().to_string(),
                        "20".into(),
                        "13".into(),
                    ])
                })
                .collect(),
        };
        let rows = assess_phases(&table).unwrap();
        assert_eq!(rows[0].n, 13);
        assert!((rows[0].value + 3.25 / std::f64::consts::LN_10).abs() < 1e-12);
        table.rows[0] = table.rows[0]
            .iter()
            .map(|v| if v == "13" { "20" } else { v })
            .collect();
        assert!(assess_phases(&table).is_err());
    }

    #[test]
    fn impossible_and_underflowed_probabilities_fail() {
        for counted in [true, false] {
            let mut header =
                csv::StringRecord::from(vec!["mode", "k", "rayleigh_r", "rayleigh_p", "n_gal"]);
            if counted {
                header.push_field("n_valid");
            }
            let rows = (1..=7)
                .map(|m| {
                    let mut row = csv::StringRecord::from(vec![
                        m.to_string(),
                        (std::f64::consts::TAU * m as f64 / 7.).to_string(),
                        "0.9".into(),
                        if counted { "0".into() } else { "1".into() },
                        "7024".into(),
                    ]);
                    if counted {
                        row.push_field("6000");
                    }
                    row
                })
                .collect();
            assert!(assess_phases(&Table { header, rows }).is_err());
        }
    }

    #[test]
    fn retained_tables_flag_out_of_range_predictions() {
        let root = repo_root::path!("data/results");
        let radial = process_e183(&root, &[16, 64]).unwrap();
        assert_eq!(radial[2].n, 16);
        let rows = process_e201(&root.join("e201/face_on_red_noise_rayleigh.csv")).unwrap();
        assert_eq!((rows[0].value, rows[2].value), (4., 1.));
        let phases = process_e194(&root.join("e183/galaxy_phase_coherence.csv")).unwrap();
        assert!(phases[6].value < -60.);
        let legacy = process_e202(&root.join("e202/q3_injection_recovery.csv")).unwrap();
        assert!(legacy.iter().any(|r| r.note.contains("200 bins")));
    }
}
