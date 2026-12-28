// SPDX-License-Identifier: MIT
//! Offline reader for the Galactic CSV emitted by SALSA v1.5.47.
//! Both exporters include the LSR correction in each velocity. Only an
//! explicit switched mode identifies antenna temperature in kelvin.

use super::hi_spectral::{C_KM_S, HI_HZ};
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub enum Scale {
    Kelvin,
    RelativePower,
    Unspecified,
}

#[derive(Debug)]
pub struct Channel {
    pub frequency_hz: f64,
    pub amplitude: f64,
    pub vlsr_km_s: f64,
}

#[derive(Debug)]
pub struct Spectrum<'a> {
    pub metadata: BTreeMap<&'a str, &'a str>,
    pub scale: Scale,
    channels: Vec<Channel>,
    delta_hz: f64,
}

/// Positive correction increases radio recession velocity. The start of
/// the passband sets the frequency grid, never the atomic reference.
pub fn radio_vlsr_km_s(hz: f64, correction_mps: f64) -> f64 {
    C_KM_S * ((HI_HZ - hz) / HI_HZ) + correction_mps / 1000.0
}

fn number(value: &str) -> Result<f64, &'static str> {
    value
        .parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or("expected a finite number")
}

impl<'a> Spectrum<'a> {
    /// Validate the exported grid and retain the recorded velocity labels.
    pub fn parse(csv: &'a str) -> Result<Self, &'static str> {
        let mut lines = csv.lines().peekable();
        let mut metadata = BTreeMap::new();
        while let Some(header) = lines.next_if(|line| line.starts_with('#')) {
            let (key, value) = header[1..]
                .trim()
                .split_once(':')
                .ok_or("invalid SALSA header")?;
            if value.trim().is_empty() || metadata.insert(key.trim(), value.trim()).is_some() {
                return Err("empty or repeated header");
            }
        }
        let columns = "frequency_hz,amplitude,vlsr_mps";
        if metadata.get("Origin") != Some(&"SALSA")
            || lines.next() != Some(columns)
            || metadata.get("Columns").is_some_and(|v| *v != columns)
        {
            return Err("expected Galactic SALSA CSV with vlsr_mps");
        }
        let scale = match metadata.get("Observation mode").copied() {
            Some("FreqSwitched") => Scale::Kelvin,
            Some("Raw") => Scale::RelativePower,
            None => Scale::Unspecified,
            _ => return Err("unsupported observation mode"),
        };
        let correction = number(
            metadata
                .get("VLSR correction")
                .and_then(|s| s.strip_suffix(" m/s"))
                .ok_or("missing VLSR correction in m/s")?,
        )?;
        // SALSA models 20 km/s solar and 30 km/s orbital terms.
        // One extra km/s covers rounding and observer motion.
        if correction.abs() > 51_000.0 {
            return Err("implausible Onsala correction");
        }
        let mut channels = Vec::new();
        for line in lines {
            if channels.len() >= 8192 {
                return Err("too many channels");
            }
            let mut fields = line.split(',');
            let mut read = || number(fields.next().ok_or("missing field")?);
            let frequency_hz = read()?;
            let amplitude = read()?;
            let velocity = read()?;
            if fields.next().is_some() {
                return Err("extra column");
            }
            let expected = 1000.0 * radio_vlsr_km_s(frequency_hz, correction);
            // The correction rounds to 0.01 m/s, each velocity to 0.0001 m/s.
            if (velocity - expected).abs() > 0.005051 {
                return Err("frequency and LSR velocity disagree");
            }
            channels.push(Channel {
                frequency_hz,
                amplitude,
                vlsr_km_s: velocity / 1000.0,
            });
        }
        let n = channels.len();
        if !(64..=8192).contains(&n)
            || !n.is_power_of_two()
            || metadata
                .get("Spectral channels")
                .is_some_and(|s| s.parse::<usize>() != Ok(n))
        {
            return Err("invalid or truncated spectral channel count");
        }
        let start = channels[0].frequency_hz;
        let delta_hz = (channels[n - 1].frequency_hz - start) / (n - 1) as f64;
        let span = delta_hz * n as f64;
        let center = start + span / 2.0;
        if !(1.35e9..=1.7e9).contains(&center)
            || ![1e6, 2.5e6, 5e6, 12.5e6, 25e6]
                .iter()
                .any(|b| (span - b).abs() < 0.01)
            || channels
                .iter()
                .enumerate()
                .any(|(i, ch)| (ch.frequency_hz - (start + i as f64 * delta_hz)).abs() > 0.001)
        {
            return Err("unsupported bandwidth, tuning or nonuniform channel grid");
        }
        for (key, hz, tolerance) in [
            ("Bandwidth", span, 50.01),
            ("Center frequency", center, 0.51),
        ] {
            if let Some(s) = metadata.get(key)
                && (number(s.strip_suffix(" MHz").ok_or("expected MHz")?)? * 1e6 - hz).abs()
                    > tolerance
            {
                return Err("receiver metadata disagrees with grid");
            }
        }
        Ok(Self {
            metadata,
            scale,
            channels,
            delta_hz,
        })
    }

    pub fn channels(&self) -> &[Channel] {
        &self.channels
    }

    pub fn spacing_km_s(&self) -> f64 {
        C_KM_S * self.delta_hz / HI_HZ
    }

    /// Mean native FFT coordinate minus label in the uniform-bin model.
    /// This diagnostic never mutates the observed velocity.
    pub fn bin_center_offset_km_s(&self) -> f64 {
        -0.5 * self.spacing_km_s() * (1.0 - self.channels.len() as f64 / 8192.0)
    }

    /// Fit a linear baseline outside a specified line interval. Restrict
    /// the fit to two flanking windows, one on either side of the line.
    /// Return signed integrated antenna temperature and residual RMS.
    pub fn line_area(&self, bounds: [f64; 4]) -> Result<(f64, f64), &'static str> {
        let [low, left, right, high] = bounds;
        if self.scale != Scale::Kelvin
            || !bounds.iter().all(|x| x.is_finite())
            || !(low < left && left < right && right < high)
            || low < self.channels[self.channels.len() - 1].vlsr_km_s
            || high > self.channels[0].vlsr_km_s
        {
            return Err("require switched kelvin data and four ordered in-band velocity bounds");
        }
        let mut off = Vec::new();
        let mut on = Vec::new();
        let mut below = 0;
        for ch in &self.channels {
            let x = ch.vlsr_km_s;
            if (left..=right).contains(&x) {
                on.push(ch);
            } else if (low..=high).contains(&x) {
                below += usize::from(x < left);
                off.push(ch);
            }
        }
        if below < 2 || off.len() - below < 2 || on.is_empty() {
            return Err("insufficient baseline or line channels");
        }
        let n = off.len() as f64;
        let x0 = off.iter().map(|p| p.vlsr_km_s).sum::<f64>() / n;
        let y0 = off.iter().map(|p| p.amplitude).sum::<f64>() / n;
        let slope = off
            .iter()
            .map(|p| (p.vlsr_km_s - x0) * (p.amplitude - y0))
            .sum::<f64>()
            / off.iter().map(|p| (p.vlsr_km_s - x0).powi(2)).sum::<f64>();
        let residual = |p: &Channel| p.amplitude - y0 - slope * (p.vlsr_km_s - x0);
        let area = on.into_iter().map(residual).sum::<f64>() * self.spacing_km_s();
        let rms = (off.into_iter().map(|p| residual(p).powi(2)).sum::<f64>() / (n - 2.0)).sqrt();
        if !area.is_finite() || !rms.is_finite() {
            return Err("nonfinite baseline result");
        }
        Ok((area, rms))
    }
}

#[cfg(feature = "fits")]
pub mod fits;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;

    fn export(n: usize) -> String {
        let mut result = String::from(
            "# Origin: SALSA\n# Telescope: brage\n# VLSR correction: 100.00 m/s\nfrequency_hz,amplitude,vlsr_mps\n",
        );
        for i in 0..n {
            let f = HI_HZ - 1_250_000.0 + i as f64 * 2_500_000.0 / n as f64;
            let v = (HI_HZ - f) * 299_792_458.0 / HI_HZ + 100.004;
            let y = 2.0 + v / 50000.0 + if i == n / 2 { 5.0 } else { 0.0 };
            writeln!(result, "{f},{y},{v:.4}").unwrap();
        }
        result
    }

    #[test]
    fn rest_frequency_and_correction_sign_are_independent_of_band_origin() {
        for offset in [-12000., 0., 10000.] {
            let v = radio_vlsr_km_s(1_420_400_000., offset);
            assert!((v - (1.2139751363 + offset / 1000.)).abs() < 1e-9);
            let legacy = -C_KM_S * 1_250_000. / 1_419_150_000. - offset / 1000.;
            assert!((legacy - v).abs() > 240.);
        }
    }

    #[test]
    fn guest_preserves_labels_and_unknown_units() {
        let data = export(512);
        let spectrum = Spectrum::parse(&data).unwrap();
        assert_eq!(spectrum.scale, Scale::Unspecified);
        assert!((spectrum.channels()[256].vlsr_km_s - 0.100004).abs() < 1e-9);
        assert!((spectrum.bin_center_offset_km_s() + 0.4830806134).abs() < 1e-9);
        assert!(spectrum.line_area([-10., -2., 2., 10.]).is_err());
        assert!(
            Spectrum::parse(&export(8192))
                .unwrap()
                .bin_center_offset_km_s()
                .abs()
                < 1e-12
        );
    }

    #[test]
    fn line_integral_removes_sloping_baseline_only_for_switched_data() {
        let csv = format!(
            "# Observation mode: FreqSwitched\n# Bandwidth: 2.5000 MHz\n{}",
            export(512)
        );
        let s = Spectrum::parse(&csv).unwrap();
        let bounds = [-15., -3., 3., 15.];
        let (area, rms) = s.line_area(bounds).unwrap();
        assert!(rms < 1e-7 && (area - 5.0 * 1.0305719753).abs() < 1e-6);
        assert!(s.line_area([-1., -0.2, 0.2, 1.]).is_err());
        assert!(
            Spectrum::parse(&csv.replace("FreqSwitched", "Raw"))
                .unwrap()
                .line_area(bounds)
                .is_err()
        );
    }

    #[test]
    fn rejects_wrong_frame_units_and_damaged_grid() {
        let csv = export(64);
        for damaged in [
            csv.replace("100.00 m/s", "200.00 m/s"),
            csv.replace("vlsr_mps", "vlsr_km_s"),
            csv.replace("100.0040", "NaN"),
            csv.replace("100.0040", "0.1000"),
            format!("# Spectral channels: 512\n{csv}"),
            format!("# Bandwidth: 25 MHz\n{csv}"),
            format!("# Origin: SALSA\n{csv}"),
            csv.lines().take(67).collect::<Vec<_>>().join("\n"),
        ] {
            assert!(Spectrum::parse(&damaged).is_err());
        }
    }
}
