// SPDX-License-Identifier: MIT
//! Spectral coordinates for neutral hydrogen. Greisen et al. (2006),
//! Representations of spectral coordinates in FITS.

pub const C_KM_S: f64 = 299_792.458;
pub const HI_HZ: f64 = 1_420_405_751.77;

/// Uncoupled FITS spectral axis. The pixel reference is one-based.
/// The caller supplies a cube in the systemic velocity's reference frame.
pub struct OpticalAxis<'a> {
    pub kind: &'a str,
    pub unit: Option<&'a str>,
    pub reference_pixel: f64,
    pub reference_value: f64,
    pub increment: f64,
    pub rest_hz: Option<f64>,
}

impl OpticalAxis<'_> {
    /// Optical velocity in km/s. Legacy FELO samples frequency uniformly.
    pub fn velocities(&self, count: usize) -> Result<Vec<f64>, &'static str> {
        if count == 0
            || !self.reference_pixel.is_finite()
            || !self.reference_value.is_finite()
            || !self.increment.is_finite()
            || self.increment == 0.0
        {
            return Err("invalid spectral WCS");
        }
        let scale = match (self.kind, self.unit) {
            ("FREQ", None | Some("Hz")) => 1.0,
            ("FREQ", Some("kHz")) => 1e3,
            ("FREQ", Some("MHz")) => 1e6,
            ("FREQ", _) => return Err("unsupported frequency unit"),
            (_, None | Some("m/s" | "m s-1")) => 0.001,
            (_, Some("km/s" | "km s-1")) => 1.0,
            _ => return Err("unsupported velocity unit"),
        };
        let v0 = self.reference_value * scale;
        let mut result = Vec::new();
        for i in 0..count {
            let offset = (i as f64 + 1.0 - self.reference_pixel) * self.increment * scale;
            let x = v0 + offset;
            let velocity = match self.kind {
                "FREQ" => {
                    let rest = self
                        .rest_hz
                        .filter(|f| f.is_finite() && *f > 0.0)
                        .ok_or("missing or invalid rest frequency")?;
                    if x <= 0.0 {
                        return Err("nonpositive frequency");
                    }
                    C_KM_S * ((rest - x) / x)
                }
                "VRAD" | "VELO-HEL" | "VELO-LSR" | "VELO-OBS" => x / (1.0 - x / C_KM_S),
                "VOPT" => x,
                "FELO" | "FELO-HEL" | "FELO-LSR" | "FELO-OBS" | "VOPT-F2W" => {
                    if v0 <= -C_KM_S {
                        return Err("invalid reference velocity");
                    }
                    v0 + offset / (1.0 - offset / (C_KM_S + v0))
                }
                _ => return Err("unsupported spectral axis"),
            };
            if !velocity.is_finite() || velocity <= -C_KM_S {
                return Err("invalid optical coordinate");
            }
            result.push(velocity);
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn axis() -> OpticalAxis<'static> {
        OpticalAxis {
            kind: "FELO-HEL",
            unit: None,
            reference_pixel: 47.0,
            reference_value: 565000.0,
            increment: -2585.929688,
            rest_hz: None,
        }
    }

    #[test]
    fn legacy_optical_matches_wcslib_at_both_ends_and_reference() {
        let v = axis().velocities(100).unwrap();
        for (i, expected) in [(0, 683.99989404829), (46, 565.0), (99, 428.00823640923)] {
            assert!((v[i] - expected).abs() < 1e-8);
        }
        assert!(v.windows(2).all(|pair| pair[0] > pair[1]));
    }

    #[test]
    fn radio_frequency_and_optical_agree_at_the_same_redshift() {
        for (kind, unit, value) in [
            ("FREQ", Some("MHz"), HI_HZ / 1e6 / 1.01),
            ("VRAD", Some("km/s"), C_KM_S / 101.0),
            ("VELO-HEL", None, C_KM_S * 1000.0 / 101.0),
            ("VOPT", None, C_KM_S * 10.0),
        ] {
            let a = OpticalAxis {
                kind,
                unit,
                reference_pixel: 1.0,
                reference_value: value,
                rest_hz: Some(HI_HZ),
                ..axis()
            };
            assert!((a.velocities(1).unwrap()[0] - C_KM_S / 100.0).abs() < 1e-8);
        }
    }

    #[test]
    fn incompatible_or_missing_coordinates_fail() {
        for a in [
            OpticalAxis {
                kind: "GLAT",
                ..axis()
            },
            OpticalAxis {
                kind: "FREQ",
                ..axis()
            },
            OpticalAxis {
                unit: Some("MHz"),
                ..axis()
            },
            OpticalAxis {
                increment: f64::NAN,
                ..axis()
            },
            OpticalAxis {
                kind: "VELO",
                ..axis()
            },
        ] {
            assert!(a.velocities(1).is_err());
        }
    }
}
