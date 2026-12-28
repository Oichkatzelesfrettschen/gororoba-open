// SPDX-License-Identifier: MIT
//! Differential response of the SALSA v1.5.47 narrow-spike filter.
//! Input is native power, one value per line as in the Brage test file.
//! Filtering an accumulated spectrum tests the operator on that array.
//! It cannot reconstruct the individual receiver cycles.

use std::io::Read;

#[path = "salsa/filter.rs"]
mod filter;
use filter::filter;

fn recovery(
    power: &[f64],
    blank: &[f64],
    center: usize,
    width: f64,
    peak: f64,
) -> Result<f64, &'static str> {
    if !width.is_finite()
        || width <= 0.0
        || !peak.is_finite()
        || peak <= 0.0
        || center >= power.len()
    {
        return Err("expected in-band index and positive finite width and amplitude");
    }
    let mut total = 0.0;
    let injected = power
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let line = peak
                * (-4.0 * std::f64::consts::LN_2 * (i.abs_diff(center) as f64 / width).powi(2))
                    .exp();
            total += line;
            x + line
        })
        .collect();
    let response = filter(injected)
        .iter()
        .zip(blank)
        .map(|(x, y)| x - y)
        .sum::<f64>()
        / total;
    if !response.is_finite() || !total.is_finite() {
        return Err("injection overflow");
    }
    Ok(response)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut csv = String::new();
    std::io::stdin().take(1_048_577).read_to_string(&mut csv)?;
    if csv.len() > 1_048_576 {
        return Err("input exceeds 1 MiB".into());
    }
    let power = csv
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.trim().parse::<f64>())
        .collect::<Result<Vec<_>, _>>()?;
    if power.len() != 8192 || power.iter().any(|x| !x.is_finite() || *x < 0.0) {
        return Err("expected 8192 finite nonnegative powers".into());
    }
    let mut args = std::env::args().skip(1);
    let peak = args
        .next()
        .ok_or("supply peak, FWHM in bins and channel indices")?
        .parse()?;
    let width = args.next().ok_or("missing FWHM")?.parse()?;
    let centers = args
        .map(|v| v.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;
    if centers.is_empty() {
        return Err("missing centers".into());
    }
    let blank = filter(power.clone());
    let rows = centers
        .iter()
        .map(|&center| recovery(&power, &blank, center, width, peak))
        .collect::<Result<Vec<_>, _>>()?;
    println!("center_bin,fwhm_bins,peak,recovery");
    for (i, y) in centers.iter().zip(rows) {
        println!("{i},{width},{peak},{y:.8}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_spike_and_broad_profile_have_different_responses() {
        let x: Vec<_> = (0..512)
            .map(|i| 10.0 + ((i * 17) % 23) as f64 / 100.0)
            .collect();
        let blank = filter(x.clone());
        assert!(recovery(&x, &blank, 256, 1.0, 4.0).unwrap().abs() < 0.2);
        assert!((recovery(&x, &blank, 256, 80.0, 4.0).unwrap() - 1.0).abs() < 0.05);
        assert!(recovery(&x, &blank, 512, 8.0, 4.0).is_err());
    }
}
