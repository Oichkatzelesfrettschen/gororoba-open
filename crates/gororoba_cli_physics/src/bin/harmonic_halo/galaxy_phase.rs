//! E-194 measures the concentration of Fourier phases across MaNGA rotation curves.
//!
//! Each mode counts curves with finite positive Fourier power. The nominal
//! Rayleigh tail assumes independent uniform phases. Repeated observations
//! and common selection can violate that assumption. E-192 measures the
//! stability of a stacked profile under radial bin deletion.
//!
//! The optional diagnostic gives each MaNGA target equal weight. Its sign
//! flips condition on the observed vectors. Common residual structure can
//! break sign symmetry, so this comparison alone cannot calibrate a detection.

use anyhow::{Context, ensure};
use clap::Args;
use cosmology_core::{
    harmonic_stacking::{
        CdDimensionParams, NormalizedPoint, NormalizedResiduals, PhaseCoherenceResult,
        galaxy_ensemble_phase_coherence, per_galaxy_dft, predicted_wavenumbers_cd,
    },
    nfw_utils::{nfw_enclosed_mass_from_params, nfw_params_from_mass},
};
use data_core::catalogs::manga::{parse_manga_dapall_csv, parse_manga_rotcurves};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

const G_KPC_KMS2: f64 = 4.302e-6;

#[derive(Args)]
pub struct Cli {
    /// Path to MaNGA rotation curves CSV.
    #[arg(
        long,
        default_value = "data/external/manga/rotcurves/manga_rotcurves_all.csv"
    )]
    rotcurves: PathBuf,

    /// Path to DAPall selection CSV.
    #[arg(long, default_value = "data/external/manga/dapall_selection.csv")]
    dapall: PathBuf,

    /// CD dimension for wavenumber prediction.
    #[arg(long, default_value_t = 16)]
    cd_dim: usize,

    /// Minimum rotation curve points per galaxy.
    #[arg(long, default_value_t = 5)]
    min_points: usize,

    /// Output CSV with normalized curve count n_gal and phase count n_valid by mode.
    #[arg(long, default_value = "galaxy_phase_coherence.csv")]
    rayleigh_csv: PathBuf,

    /// Separate diagnostic CSV with equal target weights and whole-target sign-flip RMS.
    #[arg(long)]
    cluster_csv: Option<PathBuf>,
}

pub fn run(cli: Cli) -> anyhow::Result<()> {
    check_distinct_paths(&cli.rayleigh_csv, &cli.rotcurves)?;
    check_distinct_paths(&cli.rayleigh_csv, &cli.dapall)?;
    if let Some(path) = &cli.cluster_csv {
        check_distinct_paths(path, &cli.rayleigh_csv)?;
        check_distinct_paths(path, &cli.rotcurves)?;
        check_distinct_paths(path, &cli.dapall)?;
    }
    eprintln!("Loading MaNGA rotation curves from {:?}...", cli.rotcurves);
    let rotcurves = parse_manga_rotcurves(&cli.rotcurves).map_err(|e| anyhow::anyhow!(e))?;
    eprintln!("Loaded {} galaxy rotation curves", rotcurves.len());

    eprintln!("Loading DAPall metadata from {:?}...", cli.dapall);
    let dapall = parse_manga_dapall_csv(&cli.dapall).map_err(|e| anyhow::anyhow!(e))?;

    // Build lookup map
    let dapall_map: std::collections::HashMap<String, _> = dapall
        .into_iter()
        .map(|e| (e.plateifu.clone(), e))
        .collect();

    // Normalize each galaxy to x = r/r_s and fractional residuals
    let mut normalized: Vec<NormalizedResiduals> = Vec::new();
    let mut mangaids = Vec::new();
    let mut skipped = 0usize;

    for galaxy in &rotcurves {
        let meta = match dapall_map.get(&galaxy.plateifu) {
            Some(m) => m,
            None => {
                skipped += 1;
                continue;
            }
        };

        let m200 = 10.0_f64.powf(meta.estimated_log_m200());
        let z = meta.z;
        let nfw = nfw_params_from_mass(m200, z);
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
            mangaids.push(meta.mangaid.as_str());
            normalized.push(NormalizedResiduals {
                name: galaxy.plateifu.clone(),
                r_s_kpc: r_s,
                points,
            });
        } else {
            skipped += 1;
        }
    }

    eprintln!(
        "Normalized {} curves ({} skipped: <{} points or missing metadata)",
        normalized.len(),
        skipped,
        cli.min_points
    );

    // Compute ensemble Rayleigh phase coherence
    let wavenumbers = predicted_wavenumbers_cd(cli.cd_dim);
    let n_modes = CdDimensionParams::new(cli.cd_dim).n_modes;
    eprintln!(
        "CD dimension D={}: {} modes, wavenumbers k_1..k_{}",
        cli.cd_dim, n_modes, n_modes
    );

    let result = galaxy_ensemble_phase_coherence(&normalized, &wavenumbers, cli.min_points);

    eprintln!("Nominal Rayleigh probabilities assume independent uniform phases.");
    for (i, &n) in result.n_valid.iter().enumerate() {
        ensure!(n >= 2, "mode {} has only {n} valid phases", i + 1);
    }
    if let Some(path) = &cli.cluster_csv {
        let dfts = per_galaxy_dft(&normalized, &wavenumbers, cli.min_points);
        let mut rows = Vec::with_capacity(wavenumbers.len());
        for (i, &k) in wavenumbers.iter().enumerate() {
            let row = clustered_mode(&mangaids, &dfts, i, k)?;
            ensure!(row.n_valid == result.n_valid[i], "phase count mismatch");
            rows.push(row);
        }
        let mut wtr = csv::Writer::from_path(path)?;
        for row in rows {
            wtr.serialize(row)?;
        }
        wtr.flush()?;
        eprintln!("Equal-target phase diagnostic written to {path:?}");
    }
    let mut wtr = csv::Writer::from_path(&cli.rayleigh_csv)?;
    write_phases(&mut wtr, &result)?;
    wtr.flush()?;
    eprintln!("Rayleigh CSV written to {:?}", cli.rayleigh_csv);

    Ok(())
}

fn check_distinct_paths(a: &Path, b: &Path) -> anyhow::Result<()> {
    fn resolved(path: &Path) -> anyhow::Result<PathBuf> {
        if path.try_exists()? || path.is_symlink() {
            return Ok(path.canonicalize()?);
        }
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        Ok(parent
            .canonicalize()?
            .join(path.file_name().context("missing filename")?))
    }
    ensure!(
        resolved(a)? != resolved(b)?,
        "conflicting paths {a:?} and {b:?}"
    );
    #[cfg(unix)]
    if a.try_exists()? && b.try_exists()? {
        use std::os::unix::fs::MetadataExt;
        let x = a.metadata()?;
        let y = b.metadata()?;
        ensure!(
            (x.dev(), x.ino()) != (y.dev(), y.ino()),
            "hard-linked paths {a:?} and {b:?}"
        );
    }
    Ok(())
}

#[derive(serde::Serialize)]
struct ClusterMode {
    mode: usize,
    k: f64,
    n_valid: usize,
    n_galaxies: usize,
    mean_re: f64,
    mean_im: f64,
    mean_r: f64,
    sign_flip_rms: f64,
}

/// Each galaxy contributes its mean unit vector across positive-power visits.
/// Opposite visits cancel while the galaxy retains its weight. Independent
/// fair signs on whole galaxies erase cross terms in the squared magnitude,
/// leaving the sum of squared galaxy lengths divided by the squared count.
fn clustered_mode(
    mangaids: &[&str],
    dfts: &[Vec<(f64, f64)>],
    i: usize,
    k: f64,
) -> anyhow::Result<ClusterMode> {
    ensure!(mangaids.len() == dfts.len(), "unmatched MaNGA identifiers");
    let mut targets = BTreeMap::<&str, (usize, f64, f64)>::new();
    let mut n_valid = 0;
    for (&id, spectrum) in mangaids.iter().zip(dfts) {
        ensure!(!id.trim().is_empty(), "missing MaNGA object identifier");
        let &(power, phase) = spectrum.get(i).context("missing Fourier mode")?;
        if power.is_finite() && power > 0.0 && phase.is_finite() {
            let (visits, re, im) = targets.entry(id).or_default();
            *visits += 1;
            *re += phase.cos();
            *im += phase.sin();
            n_valid += 1;
        }
    }
    let n_galaxies = targets.len();
    ensure!(n_galaxies > 0, "mode {} lacks valid phases", i + 1);
    let mut mean_re = 0.0_f64;
    let mut mean_im = 0.0_f64;
    let mut sum_power = 0.0_f64;
    for (visits, re, im) in targets.into_values() {
        let x = re / visits as f64;
        let y = im / visits as f64;
        mean_re += x;
        mean_im += y;
        sum_power += x * x + y * y;
    }
    mean_re /= n_galaxies as f64;
    mean_im /= n_galaxies as f64;
    Ok(ClusterMode {
        mode: i + 1,
        k,
        n_valid,
        n_galaxies,
        mean_re,
        mean_im,
        mean_r: mean_re.hypot(mean_im),
        sign_flip_rms: sum_power.sqrt() / n_galaxies as f64,
    })
}

fn write_phases(
    wtr: &mut csv::Writer<impl std::io::Write>,
    result: &PhaseCoherenceResult,
) -> csv::Result<()> {
    wtr.write_record(["mode", "k", "rayleigh_r", "rayleigh_p", "n_gal", "n_valid"])?;
    for (i, &k) in result.wavenumbers.iter().enumerate() {
        let r = result.rayleigh_r[i];
        let p = result.rayleigh_p[i];
        let n = result.n_valid[i];
        eprintln!("  mode {}: k={k}, R={r}, p={p:e}, n_valid={n}", i + 1);
        wtr.write_record([
            (i + 1).to_string(),
            k.to_string(),
            r.to_string(),
            format!("{p:e}"),
            result.n_jackknife.to_string(),
            n.to_string(),
        ])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_visits_share_weight_and_opposing_phases_cancel() {
        use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};
        let ids = ["a", "b", "a", "c"];
        let spectra = [
            vec![(1.0, 0.0); 3],
            vec![(1.0, FRAC_PI_2), (1.0, FRAC_PI_2), (1.0, PI)],
            vec![(4.0, 0.0), (4.0, PI), (4.0, 0.0)],
            vec![(0.0, 0.0); 3],
        ];
        let aligned = clustered_mode(&ids, &spectra, 0, 1.0).unwrap();
        assert_eq!((aligned.n_valid, aligned.n_galaxies), (3, 2));
        assert!((aligned.mean_re - 0.5).abs() < 1e-14);
        assert!((aligned.mean_im - 0.5).abs() < 1e-14);
        assert!((aligned.mean_r - FRAC_1_SQRT_2).abs() < 1e-14);
        assert!((aligned.sign_flip_rms - FRAC_1_SQRT_2).abs() < 1e-14);
        let opposed = clustered_mode(&ids, &spectra, 1, 2.0).unwrap();
        assert_eq!((opposed.n_valid, opposed.n_galaxies), (3, 2));
        assert!(opposed.mean_re.abs() < 1e-14);
        assert!((opposed.mean_im - 0.5).abs() < 1e-14);
        assert!((opposed.mean_r - 0.5).abs() < 1e-14);
        assert!((opposed.sign_flip_rms - 0.5).abs() < 1e-14);
        let opposite_targets = clustered_mode(&ids, &spectra, 2, 3.0).unwrap();
        assert!(opposite_targets.mean_r < 1e-14);
        assert!((opposite_targets.sign_flip_rms - FRAC_1_SQRT_2).abs() < 1e-14);
    }

    #[test]
    fn cluster_diagnostic_rejects_missing_ids_and_conflicting_paths() {
        assert!(clustered_mode(&[" "], &[vec![(1.0, 0.0)]], 0, 1.0).is_err());
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("phase.csv");
        let alias = dir.path().join("./phase.csv");
        assert!(check_distinct_paths(&path, &alias).is_err());
        let other = dir.path().join("cluster.csv");
        assert!(check_distinct_paths(&path, &other).is_ok());
        #[cfg(unix)]
        {
            std::fs::write(&path, "original").unwrap();
            std::fs::hard_link(&path, &other).unwrap();
            assert!(check_distinct_paths(&path, &other).is_err());
        }
    }

    #[test]
    fn phase_csv_preserves_counts_and_small_probabilities() {
        let k = std::f64::consts::TAU / 7.0;
        let r = 0.140_915_123_456_789_f64;
        let p = (-7023.0 * r * r).exp();
        let result = PhaseCoherenceResult {
            wavenumbers: vec![k],
            rayleigh_r: vec![r],
            rayleigh_p: vec![p],
            n_valid: vec![7023],
            n_jackknife: 7024,
        };
        let mut wtr = csv::Writer::from_writer(Vec::new());
        write_phases(&mut wtr, &result).unwrap();
        let bytes = wtr.into_inner().unwrap();
        let mut reader = csv::Reader::from_reader(bytes.as_slice());
        let headers = reader.headers().unwrap();
        assert_eq!(&headers[4], "n_gal");
        assert_eq!(&headers[5], "n_valid");
        let row = reader.records().next().unwrap().unwrap();
        for (field, expected) in row.iter().skip(1).zip([k, r, p]) {
            assert_eq!(field.parse::<f64>().unwrap().to_bits(), expected.to_bits());
        }
        assert_eq!(&row[4], "7024");
        assert_eq!(&row[5], "7023");
    }
}
