use clap::Parser;
use gororoba_algebra::physics::amplitudes::enumerate_chambers;
use std::collections::HashMap;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Number of gluons
    #[arg(long, default_value_t = 6)]
    n: usize,
}

fn main() {
    let args = Args::parse();
    let n = args.n;

    // The survey stores 4^(n-2) assignments.
    if !(3..=12).contains(&n) {
        eprintln!("n must lie in 3..=12");
        std::process::exit(2);
    }
    println!("Surveying Amplitude Chambers for n={} gluons...", n);
    let stats = enumerate_chambers(n);
    println!(
        "Sign assignments, treated as free: {} (momenta reach only some of them)",
        stats.len()
    );

    let mut imbalance_map: HashMap<String, Vec<i8>> = HashMap::new();

    let mut nonzero_count = 0;
    let mut min_imbalance = 1.0;
    let mut max_imbalance = 0.0;

    for s in &stats {
        let f_str = format!("{:.4}", s.imbalance);
        imbalance_map.entry(f_str).or_default().push(s.amplitude);

        if s.amplitude != 0 {
            nonzero_count += 1;
        }
        if s.imbalance < min_imbalance {
            min_imbalance = s.imbalance;
        }
        if s.imbalance > max_imbalance {
            max_imbalance = s.imbalance;
        }
    }

    println!("\nImbalance Distribution:");
    let mut sorted_keys: Vec<_> = imbalance_map.keys().collect();
    sorted_keys.sort();

    for key in sorted_keys {
        let amps = &imbalance_map[key];
        let n_total = amps.len();
        let n_nonzero = amps.iter().filter(|&&a| a != 0).count();
        println!(
            " - Imbalance {}: {} assignments ({} nonzero)",
            key, n_total, n_nonzero
        );
    }

    println!("\nSummary:");
    println!(
        " - Nonzero formula values: {} ({:.2}%)",
        nonzero_count,
        100.0 * nonzero_count as f64 / stats.len() as f64
    );
    println!(
        " - Imbalance Range: [{:.4}, {:.4}]",
        min_imbalance, max_imbalance
    );

    // Each factor of the product formula is (adj + cumul) / 2, which vanishes exactly when
    // the two signs differ, so this count is an identity of the formula.
    let zero_imbalance = stats.iter().filter(|s| s.imbalance == 0.0).count();
    assert_eq!(nonzero_count, zero_imbalance);
    println!(
        "\nThe formula is nonzero exactly on the {zero_imbalance} assignments of imbalance 0."
    );
}
