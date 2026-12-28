//! HI 21cm FITS cube rotation curve extractor (E-193).
//!
//! Reads 3D or 4D (single-Stokes) HI FITS velocity cubes (THINGS, HALOGAS,
//! LITTLE THINGS), computes moment-1 velocity maps with sigma-clip noise
//! rejection, and extracts tilted-ring rotation curves via elliptical ring
//! averaging.
//!
//! Output CSV (name,r_kpc,v_obs_km_s,v_err_km_s,psf_flag) is compatible with
//! harmonic-halo stacking-hi and parse_hi_rotcurves(). Distance follows the flag.
//!
//! Algorithm:
//!   1. Read cube data and WCS velocity axis from FITS header.
//!   2. Estimate RMS from negative samples at both spectral edges.
//!   3. Moment-1 map: v_mom1(y,x) = sum_ch(T*v)/sum_ch(T), T > sigma_clip*rms.
//!   4. Ring averaging: v_circ = (v_obs - v_sys) / (sin(i)*cos(theta)),
//!      excluding |cos(theta)| < 0.5 (minor-axis noise).
//!   5. psf_flag = r_kpc < beam_fwhm_kpc (inner beam-smearing region).
//!
//! Usage:
//!   hi-cube-rotcurve-extractor \
//!     --cube-dir data/external/things/cubes \
//!     --cube-manifest data/external/things/things_cube_manifest.csv \
//!     --meta-csv data/external/things/things_metadata.csv \
//!     --out-csv things_optical.csv
//!
//! Reference: E-193
//! THINGS: Walter et al. (2008), AJ 136, 2563
//! de Blok et al. (2008), AJ 136, 2648 (THINGS rotation curves)
//! LITTLE THINGS: Hunter et al. (2012), AJ 144, 134

use anyhow::{Context, Result, anyhow};
use clap::Parser;
use data_core::catalogs::hi_cube::{
    HiCubeMetadata, hi_spectral::OpticalAxis, parse_hi_cube_metadata,
};
use fitsio::{FitsFile, hdu::HduInfo};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

/// arcsec -> radians conversion.
const ARCSEC_TO_RAD: f64 = std::f64::consts::PI / (180.0 * 3_600.0);

// ---- CLI ----

#[derive(Parser)]
#[command(name = "hi-cube-rotcurve-extractor")]
#[command(about = "Extract HI 21cm rotation curves from FITS velocity cubes (E-193)")]
struct Cli {
    /// Directory of FITS cubes. Supply a manifest for product-specific names.
    #[arg(long, default_value = "data/external/things/cubes")]
    cube_dir: PathBuf,

    /// Galaxy metadata CSV: name,ra_deg,dec_deg,distance_mpc,inclination_deg,pa_deg,
    ///   beam_fwhm_arcsec,channel_width_km_s,v_sys_km_s.
    #[arg(long, default_value = "data/external/things/things_metadata.csv")]
    meta_csv: PathBuf,

    /// Optional preferred-cube manifest written by `things-fetch cubes`.
    #[arg(long)]
    cube_manifest: Option<PathBuf>,

    /// Count ring support on both signs and with spectral adjacency.
    /// The output contains per-galaxy counts only.
    #[arg(long)]
    support_audit: bool,

    /// New output CSV. Existing observations remain intact.
    #[arg(long)]
    out_csv: PathBuf,

    /// Sigma-clipping threshold for moment-1 mask (T > sigma_clip * rms).
    #[arg(long, default_value_t = 3.0)]
    sigma_clip: f64,

    /// Maximum ring radius in arcsec (0 = auto: half the cube extent).
    #[arg(long, default_value_t = 0.0)]
    max_r_arcsec: f64,

    /// Minimum unmasked pixels per ring for inclusion.
    #[arg(long, default_value_t = 5)]
    min_ring_pixels: usize,
}

// ---- FITS cube in memory ----

/// HI velocity cube loaded into RAM.
struct HiCube {
    /// Flattened `[n_ch, ny, nx]` data in C row-major order (channel outermost).
    data: Vec<f32>,
    n_ch: usize,
    ny: usize,
    nx: usize,
    /// Heliocentric velocity at each channel in km/s.
    v_km_s: Vec<f64>,
    /// Pixel angular scale in arcsec/pixel (from CDELT2, assumed square).
    cdelt_arcsec: f64,
}

// ---- FITS loading ----

/// Load a HI FITS velocity cube from disk.
///
/// Handles PRIMARY HDU shapes:
///   - 3D `[n_ch, ny, nx]`         (standard THINGS format)
///   - 4D `[1, n_ch, ny, nx]`      (single-Stokes wrapper)
///
/// The spectral axis and the systemic speed share the optical convention.
/// The input catalog and cube must already use compatible reference frames.
fn load_hi_cube(fits_path: &Path) -> Result<HiCube> {
    let path_str = fits_path.to_str().context("non-UTF8 path")?;
    let mut fptr =
        FitsFile::open(path_str).map_err(|e| anyhow!("fitsio open {}: {}", path_str, e))?;

    // Access primary HDU (index 0).
    let hdu = fptr
        .hdu(0usize)
        .map_err(|e| anyhow!("primary HDU: {}", e))?;

    // Determine 3D shape from FITS NAXIS layout.
    // cfitsio reports shape as [NAXIS_N, ..., NAXIS_2, NAXIS_1].
    let (n_ch, ny, nx) = match &hdu.info {
        HduInfo::ImageInfo { shape, .. } if shape.len() == 3 => (shape[0], shape[1], shape[2]),
        HduInfo::ImageInfo { shape, .. } if shape.len() == 4 && shape[0] == 1 => {
            // [Stokes=1, n_ch, ny, nx]: single-Stokes wrapper
            (shape[1], shape[2], shape[3])
        }
        HduInfo::ImageInfo { shape, .. } => {
            return Err(anyhow!(
                "unsupported cube shape {:?} (expected 3D or 4D)",
                shape
            ));
        }
        other => return Err(anyhow!("primary HDU is not an image: {:?}", other)),
    };

    anyhow::ensure!(n_ch > 0 && nx > 1 && ny > 1, "expected a resolved sky cube");
    let optional_string = |file: &mut FitsFile, key| -> Result<Option<String>> {
        match hdu.read_key::<String>(file, key) {
            Ok(value) => Ok(Some(value)),
            Err(fitsio::errors::Error::Fits(e)) if e.status == 202 => Ok(None),
            Err(e) => Err(e.into()),
        }
    };
    let ctype: String = hdu.read_key(&mut fptr, "CTYPE3")?;
    let velref = optional_string(&mut fptr, "VELREF")?
        .map(|v| v.trim().parse::<u16>())
        .transpose()?;
    let frame = optional_string(&mut fptr, "SPECSYS")?;
    anyhow::ensure!(
        frame
            .as_deref()
            .is_none_or(|v| matches!(v.trim(), "BARYCENT" | "HELIOCEN"))
            && velref.is_none_or(|v| matches!(v, 2 | 258))
            && !ctype.ends_with("-LSR")
            && !ctype.ends_with("-OBS"),
        "expected barycentric or historical heliocentric coordinates"
    );
    anyhow::ensure!(
        match ctype.trim() {
            "VELO-HEL" => velref == Some(258),
            "VRAD" => velref != Some(2),
            "VOPT" | "FELO" | "FELO-HEL" | "VOPT-F2W" => velref != Some(258),
            _ => true,
        },
        "velocity convention conflicts with VELREF or lacks the legacy radio flag"
    );
    anyhow::ensure!(
        frame.is_some() || velref.is_some() || ctype.trim().ends_with("-HEL"),
        "missing spectral reference frame"
    );
    let units = optional_string(&mut fptr, "CUNIT3")?;
    let rest = if ctype.trim() == "FREQ" {
        let key = if optional_string(&mut fptr, "RESTFRQ")?.is_some() {
            "RESTFRQ"
        } else {
            "RESTFREQ"
        };
        Some(hdu.read_key::<f64>(&mut fptr, key)?)
    } else {
        None
    };
    let axis = OpticalAxis {
        kind: ctype.trim(),
        unit: units.as_deref().map(str::trim),
        reference_pixel: hdu.read_key(&mut fptr, "CRPIX3")?,
        reference_value: hdu.read_key(&mut fptr, "CRVAL3")?,
        increment: hdu.read_key(&mut fptr, "CDELT3")?,
        rest_hz: rest,
    };
    let v_km_s = axis.velocities(n_ch).map_err(anyhow::Error::msg)?;
    let cdelt2_deg: f64 = hdu.read_key(&mut fptr, "CDELT2")?;
    let cdelt_arcsec = cdelt2_deg.abs() * 3_600.0;
    anyhow::ensure!(
        cdelt_arcsec.is_finite() && cdelt_arcsec > 0.0,
        "invalid CDELT2"
    );

    // Read cube data. For 4D cubes, read only the first Stokes plane (n_ch*ny*nx pixels).
    let n_total = n_ch
        .checked_mul(ny)
        .and_then(|n| n.checked_mul(nx))
        .context("cube size overflow")?;
    let data: Vec<f32> = hdu
        .read_section(&mut fptr, 0, n_total)
        .map_err(|e| anyhow!("read_section primary HDU: {}", e))?;

    Ok(HiCube {
        data,
        n_ch,
        ny,
        nx,
        v_km_s,
        cdelt_arcsec,
    })
}

// ---- Moment-1 computation ----

/// For zero-centered symmetric noise E[X^2 | X < 0] equals the variance.
/// Positive emission cannot enter the sum directly. Absorption, baseline
/// offsets and residual sidelobes still bias this diagnostic estimator.
fn estimate_rms(cube: &HiCube) -> Result<f64> {
    let edge = (cube.n_ch / 10).max(1);
    let mut sum = 0.;
    let mut count = 0usize;
    for (ch, plane) in cube.data.chunks_exact(cube.ny * cube.nx).enumerate() {
        if ch >= edge && ch < cube.n_ch - edge {
            continue;
        }
        for &x in plane {
            if x.is_finite() && x < 0. {
                sum += f64::from(x).powi(2);
                count += 1;
            }
        }
    }
    anyhow::ensure!(count >= 2, "insufficient negative edge samples for RMS");
    Ok((sum / count as f64).sqrt())
}

/// Compute the flux-weighted mean velocity (moment-1) map with sigma-clip masking.
///
/// Returns a flat `[ny * nx]` array. Pixels with no unmasked emission are NaN.
fn moment1_map(cube: &HiCube, threshold: f64) -> Vec<f64> {
    masked_moment(cube, threshold, false, false)
}

fn masked_moment(cube: &HiCube, threshold: f64, invert: bool, adjacent: bool) -> Vec<f64> {
    let n_pix = cube.ny * cube.nx;
    let signed = |i: usize| {
        let x = f64::from(cube.data[i]);
        if invert { -x } else { x }
    };
    let passes = |x: f64| x.is_finite() && x > threshold;
    let mut sum_tv = vec![0.0_f64; n_pix];
    let mut sum_t = vec![0.0_f64; n_pix];

    for ch in 0..cube.n_ch {
        let v = cube.v_km_s[ch];
        let base = ch * n_pix;
        for pix in 0..n_pix {
            let i = base + pix;
            let t = signed(i);
            if passes(t)
                && (!adjacent
                    || (ch > 0 && passes(signed(i - n_pix)))
                    || (ch + 1 < cube.n_ch && passes(signed(i + n_pix))))
            {
                sum_tv[pix] += t * v;
                sum_t[pix] += t;
            }
        }
    }

    sum_tv
        .iter()
        .zip(sum_t.iter())
        .map(|(&tv, &t)| if t > 0.0 { tv / t } else { f64::NAN })
        .collect()
}

// ---- Tilted-ring extraction ----

/// Extract rotation curve points from a moment-1 map using tilted-ring averaging.
///
/// For each pixel:
///   1. Project to galaxy frame (PA rotation, inclination deprojection).
///   2. Compute azimuthal angle theta in the disk plane.
///   3. Skip minor-axis pixels (|cos(theta)| < 0.5) to reduce projection noise.
///   4. Derive v_circ = (v_obs - v_sys) / (sin(i) * cos(theta)).
///   5. Average within rings of width = beam_fwhm_arcsec.
///
/// Returns Vec of (r_kpc, v_circ_km_s, v_err_km_s, psf_flag) sorted by radius.
/// Rings with fewer than `min_ring_pixels` unmasked pixels are dropped.
fn extract_rings(
    mom1: &[f64],
    meta: &HiCubeMetadata,
    cube: &HiCube,
    max_r_arcsec: f64,
    min_ring_pixels: usize,
) -> Vec<(f64, f64, f64, bool)> {
    let incl_deg = meta.inclination_deg;
    if !(20.0..=80.0).contains(&incl_deg) {
        // Face-on (i < 20 deg): v_los -> 0, projection noise dominates.
        // Edge-on (i > 80 deg): severe beam smearing along the line of sight.
        return vec![];
    }

    let sin_i = incl_deg.to_radians().sin();
    let cos_i = incl_deg.to_radians().cos();
    let pa_rad = meta.pa_deg.to_radians();
    let (sin_pa, cos_pa) = pa_rad.sin_cos();

    let ny = cube.ny as i32;
    let nx = cube.nx as i32;
    // Image center in pixel coordinates.
    let cx = (nx as f64 - 1.0) / 2.0;
    let cy = (ny as f64 - 1.0) / 2.0;

    let cdelt = cube.cdelt_arcsec;
    // kpc per arcsec at the galaxy distance.
    let kpc_per_arcsec = meta.distance_mpc * 1_000.0 * ARCSEC_TO_RAD;

    // Ring width = synthesized beam FWHM (at least 2 pixels).
    let ring_width_arcsec = meta.beam_fwhm_arcsec.max(cdelt * 2.0);
    let psf_radius_kpc = meta.beam_fwhm_arcsec * kpc_per_arcsec;

    let effective_max = if max_r_arcsec > 0.0 {
        max_r_arcsec
    } else {
        (nx.min(ny) as f64 / 2.0 - 1.0) * cdelt
    };
    let outer = (nx as f64).hypot(ny as f64) * cdelt / cos_i;
    let n_rings = ((effective_max.min(outer) / ring_width_arcsec) as usize).max(1);

    // Accumulate v_circ samples per ring.
    let mut ring_samples: Vec<Vec<f64>> = vec![Vec::new(); n_rings];

    for iy in 0..ny {
        for ix in 0..nx {
            let idx = (iy * nx + ix) as usize;
            let v_obs = mom1[idx];
            if !v_obs.is_finite() {
                continue;
            }

            // Offset from center in arcsec (East = +dx, North = +dy).
            let dx = (ix as f64 - cx) * cdelt;
            let dy = (iy as f64 - cy) * cdelt;

            // Rotate to galaxy major-axis frame.
            // xi: along major axis; eta: along minor axis.
            let xi = -dx * sin_pa + dy * cos_pa;
            let eta = -dx * cos_pa - dy * sin_pa;

            // Deproject eta to galaxy plane using inclination.
            let eta_disk = eta / cos_i;
            let r_arcsec = (xi * xi + eta_disk * eta_disk).sqrt();

            if r_arcsec >= effective_max || r_arcsec < cdelt * 0.5 {
                continue;
            }

            // Azimuthal angle in the disk plane.
            let theta = eta_disk.atan2(xi);
            let cos_theta = theta.cos();
            // Exclude minor axis: projection factor -> 0, velocity noise -> infinity.
            if cos_theta.abs() < 0.5 {
                continue;
            }

            // Deproject line-of-sight velocity to circular velocity.
            let v_circ = (v_obs - meta.v_sys_km_s) / (sin_i * cos_theta);

            let ring_idx = (r_arcsec / ring_width_arcsec) as usize;
            if ring_idx < n_rings {
                ring_samples[ring_idx].push(v_circ);
            }
        }
    }

    // Reduce each ring to (r_kpc, mean_v_circ, err, psf_flag).
    let mut result = Vec::new();
    for (i, samples) in ring_samples.iter().enumerate() {
        if samples.len() < min_ring_pixels {
            continue;
        }
        let n = samples.len() as f64;
        let mean = samples.iter().copied().sum::<f64>() / n;
        let var = samples
            .iter()
            .map(|&v| (v - mean) * (v - mean))
            .sum::<f64>()
            / n;
        // Standard error of the mean; floor at 1 km/s to avoid division artifacts.
        let err = (var.sqrt() / n.sqrt()).max(1.0);

        // Ring center radius.
        let r_arcsec = (i as f64 + 0.5) * ring_width_arcsec;
        let r_kpc = r_arcsec * kpc_per_arcsec;
        let psf_flag = r_kpc < psf_radius_kpc;

        result.push((r_kpc, mean, err, psf_flag));
    }
    result
}

// ---- File discovery ----

/// Product suffixes require an explicit manifest. Galaxy identifiers
/// alone admit an exact normalized stem and a unique file.
fn find_fits_file(dir: &Path, needle: &str) -> Result<Option<PathBuf>> {
    let key = things_name_key(needle);
    anyhow::ensure!(!key.is_empty(), "empty galaxy identifier");
    let mut candidate = None;
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let lower = name.to_ascii_lowercase();
        if let Some(stem) = lower
            .strip_suffix(".fits")
            .or_else(|| lower.strip_suffix(".fits.gz"))
            && things_name_key(stem) == key
        {
            anyhow::ensure!(candidate.is_none(), "ambiguous cube for {needle}");
            candidate = Some(path);
        }
    }
    Ok(candidate)
}

fn things_name_key(raw: &str) -> String {
    raw.chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_uppercase())
        .collect()
}

fn load_cube_manifest(path: &Path) -> Result<HashMap<String, PathBuf>> {
    let mut reader = csv::Reader::from_path(path)?;
    let headers = reader.headers()?.clone();
    let key_idx = headers
        .iter()
        .position(|header| header == "galaxy_key")
        .context("cube manifest missing galaxy_key column")?;
    let filename_idx = headers
        .iter()
        .position(|header| header == "filename")
        .context("cube manifest missing filename column")?;
    let mut map = HashMap::new();
    for row in reader.records() {
        let row = row?;
        let key = things_name_key(row.get(key_idx).unwrap_or(""));
        let filename = row.get(filename_idx).unwrap_or("").trim();
        anyhow::ensure!(
            !key.is_empty() && !filename.is_empty(),
            "missing cube key or filename"
        );
        anyhow::ensure!(
            Path::new(filename).file_name().and_then(|s| s.to_str()) == Some(filename)
                && filename
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._- ".contains(c))
                && (filename.to_ascii_lowercase().ends_with(".fits")
                    || filename.to_ascii_lowercase().ends_with(".fits.gz")),
            "manifest requires a FITS basename"
        );
        anyhow::ensure!(
            map.insert(key, PathBuf::from(filename)).is_none(),
            "duplicate galaxy key"
        );
    }
    Ok(map)
}

fn resolve_cube_path(
    cube_dir: &Path,
    manifest: Option<&HashMap<String, PathBuf>>,
    galaxy_name: &str,
) -> Result<Option<PathBuf>> {
    if let Some(manifest) = manifest {
        let key = things_name_key(galaxy_name);
        return Ok(manifest.get(&key).map(|relative| cube_dir.join(relative)));
    }
    find_fits_file(cube_dir, galaxy_name)
}

fn validate_geometry(meta: &HiCubeMetadata) -> Result<()> {
    anyhow::ensure!(
        meta.beam_fwhm_arcsec.is_finite()
            && meta.beam_fwhm_arcsec > 0.
            && (0.0..=90.0).contains(&meta.inclination_deg)
            && meta.pa_deg.is_finite()
            && meta.v_sys_km_s.is_finite(),
        "invalid beam, inclination, position angle or systemic speed for {}",
        meta.name
    );
    Ok(())
}

// ---- Entry point ----

fn main() -> Result<()> {
    env_logger::init();
    let cli = Cli::parse();
    anyhow::ensure!(
        cli.sigma_clip.is_finite()
            && cli.sigma_clip > 0.0
            && cli.max_r_arcsec.is_finite()
            && cli.max_r_arcsec >= 0.0
            && cli.min_ring_pixels > 0,
        "invalid extraction thresholds"
    );

    eprintln!("Loading metadata from {}...", cli.meta_csv.display());
    let metas = parse_hi_cube_metadata(&cli.meta_csv).map_err(|e| anyhow::anyhow!(e))?;
    eprintln!("  {} galaxies in metadata catalog", metas.len());
    let cube_manifest = if let Some(path) = &cli.cube_manifest {
        Some(load_cube_manifest(path)?)
    } else {
        None
    };

    let root = cli.cube_dir.canonicalize()?;
    let mut wtr = csv::Writer::from_writer(Vec::new());
    if cli.support_audit {
        wtr.write_record([
            "name",
            "positive",
            "inverted",
            "overlap",
            "adjacent",
            "inverted_adjacent",
            "adjacent_overlap",
            "negative_means",
            "shifts_gt_10_km_s",
        ])?;
    } else {
        wtr.write_record([
            "name",
            "r_kpc",
            "v_obs_km_s",
            "v_err_km_s",
            "psf_flag",
            "distance_mpc",
        ])?;
    }

    let mut n_ok = 0_usize;
    let mut n_skip = 0_usize;

    for meta in &metas {
        let cube_path = match resolve_cube_path(&cli.cube_dir, cube_manifest.as_ref(), &meta.name)?
        {
            Some(p) => p,
            None => {
                eprintln!(
                    "  [skip] {}: no FITS file found in {}",
                    meta.name,
                    cli.cube_dir.display()
                );
                n_skip += 1;
                continue;
            }
        };

        eprintln!("Processing {} ({})...", meta.name, cube_path.display());
        let resolved = cube_path.canonicalize()?;
        anyhow::ensure!(
            resolved.starts_with(&root) && resolved.is_file(),
            "cube outside input directory"
        );
        let cube = load_hi_cube(&resolved).with_context(|| format!("loading {}", meta.name))?;

        validate_geometry(meta)?;
        let rms =
            estimate_rms(&cube).with_context(|| format!("estimating noise for {}", meta.name))?;
        let threshold = cli.sigma_clip * rms;
        anyhow::ensure!(threshold.is_finite(), "nonfinite mask threshold");
        if cli.support_audit {
            // All four selections share the same cube, threshold and ring grid.
            // Identical center calculations provide exact keys before CSV rounding.
            let support = |invert, adjacent| -> Result<HashMap<u64, f64>> {
                let map = masked_moment(&cube, threshold, invert, adjacent);
                let mut values = HashMap::new();
                for (r, v, err, _) in
                    extract_rings(&map, meta, &cube, cli.max_r_arcsec, cli.min_ring_pixels)
                {
                    anyhow::ensure!(
                        r.is_finite()
                            && r > 0.
                            && v.is_finite()
                            && v.abs() < data_core::catalogs::hi_cube::hi_spectral::C_KM_S
                            && err.is_finite(),
                        "invalid ring in support audit"
                    );
                    anyhow::ensure!(
                        values.insert(r.to_bits(), v).is_none(),
                        "duplicate ring center"
                    );
                }
                Ok(values)
            };
            let p = support(false, false)?;
            let n = support(true, false)?;
            let pa = support(false, true)?;
            let na = support(true, true)?;
            let both = p.keys().filter(|key| n.contains_key(*key)).count();
            let both_a = pa.keys().filter(|key| na.contains_key(*key)).count();
            let negative = p.values().filter(|v| **v < 0.).count();
            let mut shifts = 0usize;
            for (key, v) in &pa {
                let original = p
                    .get(key)
                    .context("adjacent ring lacks single-channel support")?;
                shifts += usize::from((v - original).abs() > 10.);
            }
            wtr.serialize((
                &meta.name,
                p.len(),
                n.len(),
                both,
                pa.len(),
                na.len(),
                both_a,
                negative,
                shifts,
            ))?;
            n_ok += 1;
            continue;
        }
        let mom1 = moment1_map(&cube, threshold);
        let rings = extract_rings(&mom1, meta, &cube, cli.max_r_arcsec, cli.min_ring_pixels);

        if rings.is_empty() {
            eprintln!("  [skip] {}: no valid rings extracted", meta.name);
            n_skip += 1;
            continue;
        }

        for (r_kpc, v_circ, v_err, psf_flag) in &rings {
            anyhow::ensure!(
                v_circ.is_finite()
                    && v_circ.abs() < data_core::catalogs::hi_cube::hi_spectral::C_KM_S
                    && v_err.is_finite(),
                "invalid circular speed or uncertainty"
            );
            wtr.write_record([
                meta.name.as_str(),
                &format!("{r_kpc:.6}"),
                &format!("{v_circ:.4}"),
                &format!("{v_err:.4}"),
                if *psf_flag { "true" } else { "false" },
                &format!("{:.6}", meta.distance_mpc),
            ])?;
        }

        eprintln!(
            "  {} rings (r = {:.1} to {:.1} kpc)",
            rings.len(),
            rings.first().map(|r| r.0).unwrap_or(0.0),
            rings.last().map(|r| r.0).unwrap_or(0.0),
        );
        n_ok += 1;
    }

    anyhow::ensure!(n_ok > 0, "no rotation curves extracted");
    let bytes = wtr.into_inner()?;
    let mut output = std::fs::File::create_new(&cli.out_csv)?;
    std::io::Write::write_all(&mut output, &bytes)?;
    eprintln!(
        "\nDone: {} output galaxies, {} skipped. Output: {}",
        n_ok,
        n_skip,
        cli.out_csv.display()
    );
    Ok(())
}

// ---- Tests ----

#[cfg(test)]
mod tests {
    use super::*;
    use data_core::catalogs::hi_cube::HiCubeMetadata;

    fn make_cube(n_ch: usize, ny: usize, nx: usize, fill: f32, v0: f64) -> HiCube {
        HiCube {
            data: vec![fill; n_ch * ny * nx],
            n_ch,
            ny,
            nx,
            v_km_s: (0..n_ch).map(|i| v0 + i as f64 * 10.0).collect(),
            cdelt_arcsec: 5.0,
        }
    }

    #[test]
    fn manifest_admits_single_fits_names() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("manifest.csv");
        for (name, valid) in [
            ("NGC_925.FITS", true),
            ("../other.fits", false),
            ("/other.fits", false),
            ("data.txt", false),
        ] {
            std::fs::write(&file, format!("galaxy_key,filename\nNGC925,{name}\n")).unwrap();
            assert_eq!(load_cube_manifest(&file).is_ok(), valid);
        }
    }

    #[test]
    fn legacy_cube_reads_meters_per_second_without_a_unit_key() {
        use fitsio::images::{ImageDescription, ImageType};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.fits");
        let desc = ImageDescription {
            data_type: ImageType::Float,
            dimensions: &[1, 3, 2, 2],
        };
        {
            let mut file = FitsFile::create(&path)
                .with_custom_primary(&desc)
                .open()
                .unwrap();
            let hdu = file.primary_hdu().unwrap();
            hdu.write_key(&mut file, "CTYPE3", "FELO-HEL").unwrap();
            hdu.write_key(&mut file, "VELREF", 2i32).unwrap();
            hdu.write_key(&mut file, "CDELT2", 1.0 / 3600.0).unwrap();
            hdu.write_key(&mut file, "CRPIX3", 2.0).unwrap();
            hdu.write_key(&mut file, "CRVAL3", 565000.0).unwrap();
            hdu.write_key(&mut file, "CDELT3", -2585.929688).unwrap();
            hdu.write_image(&mut file, &[1.0f32; 12]).unwrap();
        }
        let cube = load_hi_cube(&path).unwrap();
        assert_eq!(cube.n_ch, 3);
        assert!((cube.v_km_s[0] - 567.58595195178).abs() < 1e-6);
        let conflict = dir.path().join("conflict.fits");
        std::fs::copy(&path, &conflict).unwrap();
        let mut bytes = std::fs::read(&conflict).unwrap();
        let card = bytes
            .chunks_exact_mut(80)
            .find(|c| c.starts_with(b"VELREF  "))
            .unwrap();
        card[10..30].copy_from_slice(b"                 258");
        std::fs::write(&conflict, bytes).unwrap();
        assert!(load_hi_cube(&conflict).is_err());
        let mut file = FitsFile::edit(&path).unwrap();
        file.primary_hdu()
            .unwrap()
            .write_key(&mut file, "SPECSYS", "LSRK")
            .unwrap();
        drop(file);
        assert!(load_hi_cube(&path).is_err());
    }

    #[test]
    fn adjacent_channels_follow_one_sightline_and_one_sign() {
        let mut cube = make_cube(3, 2, 2, 0., 100.);
        cube.data = vec![4., -5., 0., 5., 6., -5., 5., -6., 0., 0., 5., f32::INFINITY];
        let p = masked_moment(&cube, 3., false, true);
        let n = masked_moment(&cube, 3., true, true);
        assert_eq!(p[0], 106.);
        assert_eq!(p[2], 115.);
        assert!(p[1].is_nan() && p[3].is_nan());
        assert_eq!(n[1], 105.);
        assert!(n[0].is_nan() && n[2].is_nan() && n[3].is_nan());
        assert!(
            masked_moment(&cube, 5., false, true)
                .iter()
                .all(|v| v.is_nan())
        );
        assert_eq!(moment1_map(&cube, 3.)[3], 100.);
    }

    #[test]
    fn test_moment1_single_channel_uniform() {
        // 1 channel at 100 km/s, all pixels above threshold.
        let cube = make_cube(1, 3, 3, 10.0, 100.0);
        let mom1 = moment1_map(&cube, 0.0); // sigma_clip=0: accept all
        assert_eq!(mom1.len(), 9);
        for v in &mom1 {
            assert!((*v - 100.0).abs() < 1e-6, "expected 100 km/s, got {v}");
        }
    }

    #[test]
    fn test_moment1_all_clipped() {
        // Very high sigma_clip clips all emission -> all NaN.
        let cube = make_cube(1, 3, 3, 0.001, 50.0);
        let mom1 = moment1_map(&cube, 1_000.0);
        assert!(mom1.iter().all(|v| v.is_nan()));
    }

    #[test]
    fn supplied_manifest_is_exhaustive() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("NGC_925.FITS"), []).unwrap();
        assert!(
            resolve_cube_path(dir.path(), Some(&HashMap::new()), "NGC 925")
                .unwrap()
                .is_none()
        );
        let list = dir.path().join("manifest.csv");
        std::fs::write(
            &list,
            "galaxy_key,filename\nNGC925,a.FITS\nNGC_925,b.FITS\n",
        )
        .unwrap();
        assert!(load_cube_manifest(&list).is_err());
    }

    #[test]
    fn test_find_fits_file_no_match() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::write(root.join("NGC_9250.FITS"), []).unwrap();
        assert!(find_fits_file(root, "NGC 925").unwrap().is_none());
        std::fs::write(root.join("NGC_925.FITS"), []).unwrap();
        assert_eq!(
            find_fits_file(root, "NGC925").unwrap(),
            Some(root.join("NGC_925.FITS"))
        );
        std::fs::write(root.join("NGC925.fits.gz"), []).unwrap();
        assert!(find_fits_file(root, "NGC 925").is_err());
    }

    #[test]
    fn noise_requires_support_and_is_symmetric_under_axis_reversal() {
        let mut cube = make_cube(10, 2, 2, f32::NAN, 100.);
        assert!(estimate_rms(&cube).is_err());
        cube.data.fill(100.);
        assert!(estimate_rms(&cube).is_err());
        cube.data[0] = -3.;
        cube.data[39] = -4.;
        cube.data[8] = -1000.;
        for _ in 0..2 {
            assert_eq!(estimate_rms(&cube).unwrap(), 12.5_f64.sqrt());
            cube.data.reverse();
        }
    }

    #[test]
    fn test_extract_rings_face_on_returns_empty() {
        // Inclination < 20 deg: face-on, should return empty.
        let meta = HiCubeMetadata {
            name: "test".to_string(),
            ra_deg: 0.0,
            dec_deg: 0.0,
            distance_mpc: 10.0,
            inclination_deg: 5.0,
            pa_deg: 0.0,
            beam_fwhm_arcsec: 10.0,
            channel_width_km_s: 2.6,
            v_sys_km_s: 500.0,
        };
        assert!(validate_geometry(&meta).is_ok());
        for beam in [f64::NAN, -1., 0.] {
            assert!(
                validate_geometry(&HiCubeMetadata {
                    beam_fwhm_arcsec: beam,
                    ..meta.clone()
                })
                .is_err()
            );
        }
        let cube = make_cube(1, 5, 5, 5.0, 500.0);
        let mom1 = vec![500.0_f64; 25];
        let rings = extract_rings(&mom1, &meta, &cube, 0.0, 1);
        assert!(rings.is_empty(), "face-on galaxy should yield no rings");
    }

    #[test]
    fn test_extract_rings_edge_on_returns_empty() {
        // Inclination > 80 deg: edge-on, excluded.
        let meta = HiCubeMetadata {
            name: "test".to_string(),
            ra_deg: 0.0,
            dec_deg: 0.0,
            distance_mpc: 10.0,
            inclination_deg: 85.0,
            pa_deg: 0.0,
            beam_fwhm_arcsec: 10.0,
            channel_width_km_s: 2.6,
            v_sys_km_s: 500.0,
        };
        let cube = make_cube(1, 5, 5, 5.0, 500.0);
        let mom1 = vec![500.0_f64; 25];
        let rings = extract_rings(&mom1, &meta, &cube, 0.0, 1);
        assert!(rings.is_empty(), "edge-on galaxy should yield no rings");
    }
}
