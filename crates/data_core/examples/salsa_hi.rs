// SPDX-License-Identifier: MIT
//! Read one Galactic SALSA CSV on stdin. Optional velocities in km/s
//! specify lower band, line start, line end and upper band.
use data_core::catalogs::hi_cube::salsa::Spectrum;
use std::io::Read;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut csv = String::new();
    std::io::stdin().take(1_048_577).read_to_string(&mut csv)?;
    if csv.len() > 1_048_576 {
        return Err("CSV exceeds 1 MiB".into());
    }
    let s = Spectrum::parse(&csv)?;
    let args = std::env::args()
        .skip(1)
        .map(|a| a.parse::<f64>())
        .collect::<Result<Vec<_>, _>>()?;
    if !args.is_empty() {
        let (area, rms) = s.line_area(
            args.try_into()
                .map_err(|_| "expected four velocity bounds in km/s")?,
        )?;
        println!("area_K_km_s={area:.6} baseline_rms_K={rms:.6}");
    }
    println!(
        "channels={} scale={:?} spacing_km_s={:.6} modeled_offset_km_s={:.6}",
        s.channels().len(),
        s.scale,
        s.spacing_km_s(),
        s.bin_center_offset_km_s()
    );
    Ok(())
}
