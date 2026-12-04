// SPDX-License-Identifier: GPL-2.0-or-later
//! Draw a paired-subsampling bias record and write it as a tab-separated file.
//!
//! Arguments: seed fine_points coarse_points n_batches loops_per_batch output_path.

use casimir_core::plate_bias::{
    BiasRecord, PairedSamplingPlan, bias_mean_and_covariance, fit_bias_series, format_bias_record,
    sample_paired_batch_means,
};
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 6 {
        return Err("usage: seed fine coarse n_batches loops_per_batch output_path".into());
    }
    let plan = PairedSamplingPlan {
        seed: args[0].parse()?,
        fine_points: args[1].parse()?,
        coarse_points: args[2].parse()?,
        n_batches: args[3].parse()?,
        loops_per_batch: args[4].parse()?,
    };
    // A three-term fit needs at least four levels; check before sampling.
    let level_count = (plan.fine_points / plan.coarse_points.max(1))
        .checked_ilog2()
        .map_or(0, |k| k + 1);
    if level_count < 4 {
        return Err("fine_points / coarse_points must give at least four levels".into());
    }
    let start = Instant::now();
    let batches = sample_paired_batch_means(&plan)?;
    let seconds = start.elapsed().as_secs_f64();
    let loops = plan.n_batches * plan.loops_per_batch;
    let (mean, covariance) = bias_mean_and_covariance(&batches)?;
    let record = BiasRecord {
        levels: batches.levels.clone(),
        mean,
        covariance,
    };
    let fit = fit_bias_series(&record.levels, &record.mean, &record.covariance, 3)?;
    let comments = vec![
        "Brownian-polygon plate estimator, paired subsampling in Rust: one fine bridge, subsampled to n"
            .to_string(),
        "b_n = 1 - mean(R_n^4) / (2 pi^4 / 15); cov is the covariance of the mean over batch means"
            .to_string(),
        format!(
            "seed {} (ChaCha8, loop k on stream k), N {}, {} batches of {} loops",
            plan.seed, plan.fine_points, plan.n_batches, plan.loops_per_batch
        ),
    ];
    std::fs::write(&args[5], format_bias_record(&record, &comments))?;
    println!(
        "loops {loops} seconds {seconds:.2} rate {:.0}/s C {:.6} +- {:.6} c2 {:.5} +- {:.5} c3 {:.4} +- {:.4} chi2 {:.3} dof {}",
        loops as f64 / seconds,
        fit.coefficients[0],
        fit.standard_errors[0],
        fit.coefficients[1],
        fit.standard_errors[1],
        fit.coefficients[2],
        fit.standard_errors[2],
        fit.chi2,
        fit.dof
    );
    Ok(())
}
