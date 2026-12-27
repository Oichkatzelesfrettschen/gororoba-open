//! Variance quantization test on per-galaxy Fourier power distributions.
//!
//! Tests the marginal shape of per-record power for CD-ZD and its controls.
//! The marginal dip test does not identify the source of variation.
//!
//! Uses the existing per-galaxy DFT CSV (cross_algebra_correlation.galaxies.csv)
//! which provides a single complex coefficient per algebra per galaxy.
//! Computes power = re^2 + im^2 for each galaxy and applies the dip test
//! to the resulting distribution.
//!
//! Also computes the coefficient of variation (CV = std/mean) of per-galaxy
//! power for each algebra and tests whether CD-ZD CV exceeds control CV.
//!
//! Reference: Hypothesis H2 from novel hypothesis plan.

use clap::Parser;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use stats_core::dip::hartigan_dip_test;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "variance-quantization-test")]
#[command(about = "Dip test on per-galaxy Fourier power for variance quantization")]
struct Cli {
    /// Per-galaxy DFT CSV (columns: plateifu, cd_re, cd_im, g2_re, g2_im, ...).
    #[arg(long)]
    galaxies_csv: PathBuf,

    /// Number of uniform Monte Carlo draws for the dip test.
    #[arg(long, default_value_t = 5000)]
    n_perm: usize,

    /// RNG seed for reproducibility.
    #[arg(long, default_value_t = 42)]
    seed: u64,
}

struct AlgebraPower {
    label: &'static str,
    powers: Vec<f64>,
}

fn coefficient_of_variation(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    if mean.abs() < 1e-30 {
        return 0.0;
    }
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
    var.sqrt() / mean
}

fn excess_kurtosis(values: &[f64]) -> f64 {
    if values.len() < 4 {
        return 0.0;
    }
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
    if var < 1e-30 {
        return 0.0;
    }
    let m4 = values.iter().map(|v| (v - mean).powi(4)).sum::<f64>() / n;
    m4 / (var * var) - 3.0
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    anyhow::ensure!(cli.n_perm > 0, "--n-perm must be positive");

    eprintln!("=== H2: Variance Quantization Test ===");
    eprintln!();

    // Load per-galaxy DFT coefficients.
    let mut rdr = csv::Reader::from_path(&cli.galaxies_csv)?;
    let headers = rdr.headers()?.clone();
    eprintln!("Columns: {:?}", headers.iter().collect::<Vec<_>>());

    let mut algebras: Vec<AlgebraPower> = vec![
        AlgebraPower {
            label: "CD-ZD (sedenion)",
            powers: Vec::new(),
        },
        AlgebraPower {
            label: "G2 Aut(O)",
            powers: Vec::new(),
        },
        AlgebraPower {
            label: "Albert J3(O)",
            powers: Vec::new(),
        },
        AlgebraPower {
            label: "sl(2) partner",
            powers: Vec::new(),
        },
    ];

    let labels = ["cd", "g2", "j3o", "sl2"];
    let columns = labels
        .map(|label| {
            let real = format!("{label}_re");
            let imag = format!("{label}_im");
            let index = |key: &str| {
                headers
                    .iter()
                    .position(|header| header == key)
                    .ok_or_else(|| anyhow::anyhow!("missing required column {key}"))
            };
            Ok::<_, anyhow::Error>((index(&real)?, index(&imag)?))
        })
        .into_iter()
        .collect::<anyhow::Result<Vec<_>>>()?;
    for (row, result) in rdr.records().enumerate() {
        let rec = result?;
        for (algebra, &(real, imag)) in algebras.iter_mut().zip(&columns) {
            let read = |column| -> anyhow::Result<f64> {
                Ok(rec
                    .get(column)
                    .ok_or_else(|| {
                        anyhow::anyhow!("row {} is missing a power coefficient", row + 2)
                    })?
                    .parse()?)
            };
            let re = read(real)?;
            let im = read(imag)?;
            let power = re * re + im * im;
            anyhow::ensure!(power.is_finite(), "row {} has a nonfinite power", row + 2);
            algebra.powers.push(power);
        }
    }

    let n_gal = algebras[0].powers.len();
    anyhow::ensure!(n_gal >= 4, "dip calibration needs at least four records");
    eprintln!("Loaded {} galaxies with 4 algebra powers", n_gal);
    eprintln!("Dip test: {} uniform draws, seed {}", cli.n_perm, cli.seed);
    eprintln!();

    // Run dip test on each algebra.
    println!("algebra,n_galaxies,dip_statistic,dip_p_value,cv,excess_kurtosis");

    let mut rng = ChaCha8Rng::seed_from_u64(cli.seed);

    let dip_results: Vec<_> = algebras
        .iter()
        .map(|algebra| hartigan_dip_test(&algebra.powers, cli.n_perm, &mut rng))
        .collect();
    for (alg, dip_result) in algebras.iter().zip(&dip_results) {
        let cv = coefficient_of_variation(&alg.powers);
        let kurt = excess_kurtosis(&alg.powers);

        println!(
            "{},{},{:.8e},{:.6},{:.6},{:.4}",
            alg.label,
            alg.powers.len(),
            dip_result.dip_statistic,
            dip_result.p_value,
            cv,
            kurt
        );

        eprintln!(
            "  {}: D={:.6e}, p={:.4}, CV={:.4}, kurtosis={:.4}",
            alg.label, dip_result.dip_statistic, dip_result.p_value, cv, kurt
        );
    }

    eprintln!();

    // Cross-algebra comparison: CD-ZD vs average of other three.
    let cd_cv = coefficient_of_variation(&algebras[0].powers);
    let other_cv_mean = (1..4)
        .map(|i| coefficient_of_variation(&algebras[i].powers))
        .sum::<f64>()
        / 3.0;
    let cv_ratio = if other_cv_mean > 1e-30 {
        cd_cv / other_cv_mean
    } else {
        f64::NAN
    };

    eprintln!("--- Cross-algebra CV comparison ---");
    eprintln!("  CD-ZD CV = {:.4}", cd_cv);
    eprintln!("  Mean other CV = {:.4}", other_cv_mean);
    eprintln!("  CV ratio (CD / others) = {:.4}", cv_ratio);

    eprintln!();
    eprintln!("=== Verdict ===");

    let cd_p_value = dip_results[0].p_value;
    let decision = if cd_p_value < 0.05 {
        "reject unimodality under the uniform-reference calibration"
    } else {
        "fail to reject unimodality under the uniform-reference calibration"
    };
    eprintln!("  CD-ZD dip p = {cd_p_value:.4}: {decision}.");

    if cv_ratio > 1.5 {
        eprintln!(
            "  CV ratio = {:.4} > 1.5: CD-ZD CV exceeds the comparison threshold.",
            cv_ratio
        );
    } else {
        eprintln!(
            "  CV ratio = {:.4} <= 1.5: CD-ZD CV stays within the comparison threshold.",
            cv_ratio
        );
    }

    Ok(())
}
