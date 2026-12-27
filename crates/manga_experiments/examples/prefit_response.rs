// SPDX-License-Identifier: GPL-2.0-or-later

use manga_experiments::h1_prefit_injection::{H1Config, run_h1};

fn main() {
    println!(
        "noise_fraction,radii,alpha,seed,n_galaxies,gain_plus,gain_minus,mean_gain,loss,mean_snr"
    );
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
            println!(
                "{noise_frac},{n_radial_points},{},{},{},{},{},{},{},{}",
                cell.alpha,
                cell.seed,
                cell.n_galaxies,
                field(cell.gain_positive),
                field(cell.gain_negative),
                field(cell.mean_gain),
                field(cell.mean_absorption),
                cell.mean_snr
            );
        }
    }
}
