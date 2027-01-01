//! Direction 3: Repeating FRB Temporal Cascades
//!
//! Analyzes temporal structure of repeating FRBs to detect SOC
//! (Self-Organized Criticality) patterns and ultrametric hierarchy
//! in waiting-time distributions.
//!
//! # Method
//!
//! For each repeater with >= min_bursts events:
//! 1. Keep the earliest sub-burst of each event; the sub-bursts share one fluence
//! 2. Compute waiting-time statistics
//! 3. Estimate Hurst exponent (persistence in temporal correlations)
//! 4. Build distance matrix in (log_dt, log_energy) space
//! 5. Run ultrametric fraction test against permuted fluences
//! 6. Test the order of the gaps against random orders
//! 7. Report per-source and aggregate results
//!
//! # Usage
//!
//! frb-cascades --input data/external/chime_frb_cat2.csv \
//!              --min-bursts 5 \
//!              --output data/csv/c071d_frb_cascades_permuted_fluence.csv

use clap::Parser;
use std::{collections::HashSet, path::PathBuf};

use data_core::catalogs::chime::{extract_repeaters, parse_chime_csv};
use stats_core::{
    claims_gates::Verdict,
    ultrametric::temporal::{analyze_temporal_cascade, gap_order_test},
};

#[derive(Parser)]
#[command(name = "frb-cascades")]
#[command(about = "Direction 3: Test ultrametric temporal cascades in repeating FRBs")]
struct Cli {
    /// Path to CHIME FRB Cat 2 CSV.
    #[arg(long, default_value = "data/external/chime_frb_cat2.csv")]
    input: PathBuf,

    /// Minimum number of bursts per repeater to include in analysis.
    #[arg(long, default_value = "5")]
    min_bursts: usize,

    /// Number of triples for ultrametric fraction test.
    #[arg(long, default_value = "50000")]
    n_triples: usize,

    /// Number of permutations for null distribution.
    #[arg(long, default_value = "200")]
    n_permutations: usize,

    /// Count each sub-burst as a burst of its own.
    #[arg(long)]
    keep_sub_bursts: bool,

    /// Output CSV path.
    #[arg(
        long,
        default_value = "data/csv/c071d_frb_cascades_permuted_fluence.csv"
    )]
    output: PathBuf,
}

fn main() {
    let cli = Cli::parse();

    eprintln!("=== Direction 3: Repeating FRB Temporal Cascades ===");
    eprintln!("Input: {}", cli.input.display());

    // 1. Load CHIME Cat 2
    let mut events = parse_chime_csv(&cli.input).unwrap_or_else(|e| {
        eprintln!("Failed to parse CHIME CSV: {}", e);
        std::process::exit(1);
    });

    eprintln!("Loaded {} total events", events.len());

    // 2. Extract repeaters, one entry per named event in order of time
    events.retain(|event| event.mjd_400.is_finite() && event.mjd_400 > 0.0);
    let mut repeaters = extract_repeaters(&events);
    if !cli.keep_sub_bursts {
        for (_, bursts) in &mut repeaters {
            let mut seen = HashSet::new();
            bursts.retain(|b| b.tns_name.is_empty() || seen.insert(b.tns_name.as_str()));
        }
    }
    eprintln!("Found {} repeater sources", repeaters.len());

    // Filter to repeaters with enough bursts
    let mut qualified: Vec<&(String, Vec<&data_core::catalogs::chime::FrbEvent>)> = repeaters
        .iter()
        .filter(|(_, bursts)| bursts.len() >= cli.min_bursts)
        .collect();

    // Sort by burst count (descending) for reporting
    qualified.sort_by_key(|b| std::cmp::Reverse(b.1.len()));

    eprintln!(
        "Repeaters with >= {} bursts: {}",
        cli.min_bursts,
        qualified.len()
    );

    if qualified.is_empty() {
        eprintln!("No qualifying repeaters found");
        std::process::exit(1);
    }

    // 3. Analyze each repeater
    if let Some(parent) = cli.output.parent() {
        std::fs::create_dir_all(parent).ok();
    }

    let mut wtr = csv::Writer::from_path(&cli.output).unwrap();
    wtr.write_record([
        "source_id",
        "n_bursts",
        "n_intervals",
        "mean_dt_days",
        "median_dt_days",
        "cv",
        "hurst_exponent",
        "ultrametric_fraction",
        "null_fraction_mean",
        "p_value",
        "verdict",
        "n_with_fluence",
        "gap_order_fraction",
        "gap_order_null_mean",
        "gap_order_p_value",
    ])
    .unwrap();

    let mut n_pass = 0;
    let mut n_fail = 0;
    let mut n_analyzed = 0;
    let mut n_gap_order = 0;

    for (source_id, bursts) in &qualified {
        let timestamps: Vec<f64> = bursts.iter().map(|b| b.mjd_400).collect();
        if timestamps.len() < 3 {
            continue;
        }
        let fluences: Vec<Option<f64>> = bursts
            .iter()
            .map(|b| (b.fluence > 0.0).then_some(b.fluence))
            .collect();

        let result = analyze_temporal_cascade(
            source_id,
            &timestamps,
            &fluences,
            cli.n_triples.min(timestamps.len() * timestamps.len()),
            cli.n_permutations,
            42,
        );

        let gap_order = gap_order_test(&timestamps, cli.n_triples, cli.n_permutations, 42);
        n_gap_order += usize::from(gap_order.p_value <= 0.05);

        let wt = &result.waiting_time_stats;

        wtr.write_record([
            source_id.as_str(),
            &result.n_bursts.to_string(),
            &wt.n_intervals.to_string(),
            &format!("{:.4}", wt.mean_dt),
            &format!("{:.4}", wt.median_dt),
            &format!("{:.4}", wt.cv),
            &format!("{:.4}", result.hurst_exponent),
            &format!("{:.4}", result.ultrametric_fraction),
            &format!("{:.4}", result.null_fraction_mean),
            &format!("{:.4}", result.p_value),
            &format!("{:?}", result.verdict),
            &result.n_points.to_string(),
            &format!("{:.4}", gap_order.fraction),
            &format!("{:.4}", gap_order.null_fraction_mean),
            &format!("{:.4}", gap_order.p_value),
        ])
        .unwrap();

        if result.verdict != Verdict::Uncertain {
            n_analyzed += 1;
        }

        match result.verdict {
            Verdict::Pass => {
                n_pass += 1;
                eprintln!(
                    "  {} ({} bursts): PASS (H={:.3}, frac={:.3}, p={:.4})",
                    source_id,
                    result.n_bursts,
                    result.hurst_exponent,
                    result.ultrametric_fraction,
                    result.p_value,
                );
            }
            Verdict::Fail => {
                n_fail += 1;
                if result.n_bursts >= 20 {
                    eprintln!(
                        "  {} ({} bursts): FAIL (H={:.3}, frac={:.3}, p={:.4})",
                        source_id,
                        result.n_bursts,
                        result.hurst_exponent,
                        result.ultrametric_fraction,
                        result.p_value,
                    );
                }
            }
            _ => {}
        }
    }

    wtr.flush().unwrap();

    // 4. Summary
    eprintln!("\n=== Summary ===");
    eprintln!("Repeaters analyzed: {}", n_analyzed);
    eprintln!("Pass (ultrametric signal): {}", n_pass);
    eprintln!("Fail (no signal): {}", n_fail);
    eprintln!(
        "Gap order at or below 0.05: {n_gap_order} of {}",
        qualified.len()
    );
    eprintln!(
        "Rate: {:.1}% ({}/{})",
        if n_analyzed > 0 {
            100.0 * n_pass as f64 / n_analyzed as f64
        } else {
            0.0
        },
        n_pass,
        n_analyzed,
    );

    // Gate verdict for C-071d: pass if a meaningful fraction show signal
    let gate_verdict = if n_pass > 0 && n_pass as f64 / n_analyzed as f64 > 0.1 {
        Verdict::Pass
    } else {
        Verdict::Fail
    };

    eprintln!("\n=== C-071d Gate: {:?} ===", gate_verdict);
    eprintln!("Results written to {}", cli.output.display());
}
