//! Physics domain CLI binaries for gororoba.
//!
//! This crate contains 58 binaries covering GR, cosmology, optics, materials,
//! quantum mechanics, spectral analysis, fluids, HEP/QGP, and vacuum physics.

pub mod anomaly_residual;
pub mod detection_utility;
pub mod detection_utility_output;
pub mod ephemeris_loader;
pub mod flyby;
pub mod frb_distances;
pub mod heliosphere_boundary;
pub mod heliosphere_eval;
pub mod lbm_dispatch;
pub mod lbm_population_diagnostics;
pub mod nonlocal_report;
pub mod staple_associator;
pub mod staple_benchmark;
pub mod staple_calibration;
pub mod staple_controls;
pub mod staple_cubic_baselines;
pub mod staple_logistic;
pub mod staple_physical;
pub mod staple_trend_blind;
pub mod voyager_arrow;
pub mod voyager_encounter;

#[cfg(test)]
#[test]
fn takens_descriptor_sedenion_lane_matches_scalar_reference() {
    crate::heliosphere_eval::assert_takens_descriptor_sedenion_lane_matches_scalar_reference();
}

/// Guard catalog inputs and sibling products against output aliases.
pub fn check_distinct_paths(a: &std::path::Path, b: &std::path::Path) -> anyhow::Result<()> {
    use anyhow::{Context, ensure};
    use std::path::{Path, PathBuf};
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
