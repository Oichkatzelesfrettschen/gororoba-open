// SPDX-License-Identifier: MIT
//! Current Galactic SALSA exports. The telescope writes its sampled
//! frequency grid and the additive LSR correction separately. Historical
//! GNU Radio files require a different pixel convention.

use super::{Channel, HI_HZ, Scale, radio_vlsr_km_s};
use anyhow::{Result, ensure};
use fitsio::{FitsFile, hdu::HduInfo};
use std::path::Path;

#[derive(Debug)]
pub struct Observation {
    pub dish: String,
    pub start: String,
    pub exposure_s: f64,
    pub galactic_deg: [f64; 2],
    pub correction_mps: f64,
    pub scale: Scale,
    pub channels: Vec<Channel>,
}

pub fn read(path: &Path) -> Result<Observation> {
    let mut f = FitsFile::open(path)?;
    let h = f.primary_hdu()?;
    let HduInfo::ImageInfo { ref shape, .. } = h.info else {
        anyhow::bail!("expected a spectrum")
    };
    ensure!(
        shape.len() == 3
            && shape[..2] == [1, 1]
            && (64..=8192).contains(&shape[2])
            && shape[2].is_power_of_two(),
        "unsupported SALSA shape"
    );
    let n = shape[2];
    for (key, value) in [
        ("ORIGIN", "SALSA"),
        ("CTYPE1", "FREQ"),
        ("CUNIT1", "Hz"),
        ("CTYPE2", "GLON"),
        ("CTYPE3", "GLAT"),
        ("SPECSYS", "LSRK"),
    ] {
        ensure!(
            h.read_key::<String>(&mut f, key)?.trim() == value,
            "unexpected {key}"
        );
    }
    for key in ["CRPIX1", "CRPIX2", "CRPIX3"] {
        ensure!(h.read_key::<f64>(&mut f, key)? == 1.0, "unsupported {key}");
    }
    let rest = h.read_key::<f64>(&mut f, "RESTFRQ")?;
    // The upstream card writer uses nine significant digits at 1.42 GHz.
    ensure!((rest - HI_HZ).abs() <= 5.0, "wrong HI rest frequency");
    let correction_mps = h.read_key::<f64>(&mut f, "VELOSYS")?;
    let legacy = h.read_key::<f64>(&mut f, "VELO-LSR")?;
    ensure!(
        correction_mps.abs() <= 51000. && (correction_mps - 1000. * legacy).abs() <= 0.00011,
        "conflicting velocity correction"
    );
    let first = h.read_key::<f64>(&mut f, "CRVAL1")?;
    let step = h.read_key::<f64>(&mut f, "CDELT1")?;
    let width = n as f64 * step;
    ensure!(
        (1.35e9..=1.7e9).contains(&(first + width / 2.))
            && [1e6, 2.5e6, 5e6, 12.5e6, 25e6]
                .iter()
                .any(|b| (width - b).abs() < 0.1),
        "unsupported grid"
    );
    let scale = match h.read_key::<String>(&mut f, "OBSMODE")?.trim() {
        "FreqSwitched" => {
            ensure!(
                h.read_key::<String>(&mut f, "BUNIT")?.trim() == "K",
                "expected kelvin"
            );
            Scale::Kelvin
        }
        "Raw" => {
            ensure!(
                matches!(h.read_key::<String>(&mut f,"BUNIT"), Err(fitsio::errors::Error::Fits(e)) if e.status==202),
                "raw power has no calibrated unit"
            );
            Scale::RelativePower
        }
        _ => anyhow::bail!("unknown acquisition mode"),
    };
    let galactic_deg = [
        h.read_key::<f64>(&mut f, "CRVAL2")?,
        h.read_key::<f64>(&mut f, "CRVAL3")?,
    ];
    let exposure_s = h.read_key::<f64>(&mut f, "EXPOSURE")?;
    ensure!(
        galactic_deg[0].is_finite()
            && galactic_deg[1].abs() <= 90.
            && exposure_s.is_finite()
            && exposure_s > 0.,
        "invalid target or exposure"
    );
    let amplitudes: Vec<f64> = h.read_image(&mut f)?;
    ensure!(
        amplitudes.len() == n && amplitudes.iter().all(|v| v.is_finite()),
        "invalid spectrum"
    );
    let channels = amplitudes
        .into_iter()
        .enumerate()
        .map(|(i, amplitude)| {
            let frequency_hz = first + i as f64 * step;
            Channel {
                frequency_hz,
                amplitude,
                vlsr_km_s: radio_vlsr_km_s(frequency_hz, correction_mps),
            }
        })
        .collect();
    Ok(Observation {
        dish: h.read_key(&mut f, "TELESCOP")?,
        start: h.read_key(&mut f, "DATE-OBS")?,
        exposure_s,
        galactic_deg,
        correction_mps,
        scale,
        channels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use fitsio::images::{ImageDescription, ImageType};
    #[test]
    fn current_writer_grid_rejects_legacy_pixel_offset_and_flipped_sign() -> Result<()> {
        let dir = tempfile::tempdir()?;
        for (pixel, legacy, valid) in [(1., -12., true), (3., -12., false), (1., 12., false)] {
            let path = dir.path().join(format!("grid-{pixel}-{legacy}.fits"));
            let mut f = FitsFile::create(&path)
                .with_custom_primary(&ImageDescription {
                    data_type: ImageType::Float,
                    dimensions: &[1, 1, 512],
                })
                .open()?;
            let h = f.primary_hdu()?;
            for (k, v) in [
                ("ORIGIN", "SALSA"),
                ("CTYPE1", "FREQ"),
                ("CUNIT1", "Hz"),
                ("CTYPE2", "GLON"),
                ("CTYPE3", "GLAT"),
                ("SPECSYS", "LSRK"),
                ("TELESCOP", "brage"),
                ("OBSMODE", "FreqSwitched"),
                ("BUNIT", "K"),
                ("DATE-OBS", "2026-12-01T00:00:00"),
            ] {
                h.write_key(&mut f, k, v)?;
            }
            for (k, v) in [
                ("CRPIX1", pixel),
                ("CRPIX2", 1.),
                ("CRPIX3", 1.),
                ("CRVAL1", 1419150000.),
                ("CDELT1", 4882.8125),
                ("CRVAL2", 120.),
                ("CRVAL3", 0.),
                ("RESTFRQ", 1420405750.),
                ("VELOSYS", -12000.),
                ("VELO-LSR", legacy),
                ("EXPOSURE", 30.),
            ] {
                h.write_key(&mut f, k, v)?;
            }
            h.write_image(&mut f, &[2f32; 512])?;
            drop(f);
            let observed = read(&path);
            if valid {
                assert!((observed?.channels[256].vlsr_km_s + 10.786024864).abs() < 1e-8);
            } else {
                assert!(observed.is_err());
            }
        }
        Ok(())
    }
}
