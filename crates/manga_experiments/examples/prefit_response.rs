// SPDX-License-Identifier: GPL-2.0-or-later

use manga_experiments::h1_prefit_injection::{FIT_ERROR_FRACTION, H1Config, run_h1};

fn main() {
    println!(concat!(
        "noise_fraction,radii,alpha,seed,n_galaxies,gain_plus,gain_minus,mean_gain,loss,mean_snr,",
        "fit_error_fraction,mean_fractional_residual_rms,score_kind"
    ));
    for (noise_frac, n_radial_points) in [(0.05, 30), (0.0, 30), (0.05, 6)] {
        let result = run_h1(&H1Config {
            noise_frac,
            n_radial_points,
            ..H1Config::default()
        });
        eprintln!(
            "noise={noise_frac} radii={n_radial_points} {}",
            result.summary
        );
        for cell in result.cells {
            let field =
                |value: Option<f64>| value.map_or_else(|| "NA".to_owned(), |v| v.to_string());
            let score_kind = if cell.mean_snr.is_some() {
                "normalized_residual"
            } else {
                "optimizer_residual"
            };
            println!(
                "{noise_frac},{n_radial_points},{},{},{},{},{},{},{},{},{FIT_ERROR_FRACTION},{},{score_kind}",
                cell.alpha,
                cell.seed,
                cell.n_galaxies,
                field(cell.gain_positive),
                field(cell.gain_negative),
                field(cell.mean_gain),
                field(cell.mean_absorption),
                field(cell.mean_snr),
                cell.mean_fractional_residual_rms
            );
        }
    }
}
