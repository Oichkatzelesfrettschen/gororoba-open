// SPDX-License-Identifier: MIT
//! MATH-349: the staple-associator increment against bispectrum and random cubic baselines.
//!
//! Runs the C-1741 fold-0 pipeline (file-grouped partition of seed 42, paired whole-file
//! bootstrap on the stream ChaCha8(10000 + index), refits in every draw) with the baseline
//! extended by bispectrum columns of the same six-row windows and by random cubic forms of
//! the associator's degree and receptive field.

use anyhow::{Context, Result, ensure};
use clap::{Parser, ValueEnum};
use gororoba_cli_physics::{
    staple_calibration::{PreparedDataset, prepare},
    staple_cubic_baselines::{
        BISPECTRUM_FEATURES, extra_columns, random_cubic_tensors,
    },
    staple_logistic::{fit_irls, weighted_auc},
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use rayon::prelude::*;
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, path::{Path, PathBuf}};

#[path = "staples_calibration_refits/splitting.rs"]
mod splitting;

use splitting::{draw_counts, folds, selected_rows, unit_counts};

const ORIGINAL_STRIDE: usize = 7;
const PVI_COLUMN: usize = 4;
const ASSOCIATOR_COLUMN: usize = 6;
const BISPECTRUM_START: usize = ORIGINAL_STRIDE;
const RANDOM_START: usize = BISPECTRUM_START + BISPECTRUM_FEATURES;
const CONTROL_SEEDS: [u64; 19] = [
    1000, 1001, 1002, 1003, 1004, 1005, 1006, 1007, 1008, 1009, 1010, 1011, 1012, 1013, 1014, 1015,
    1016, 1017, 1018,
];
const STRIDE: usize = RANDOM_START + CONTROL_SEEDS.len();
const EPSILON: f64 = 1e-12;
const RIDGE: f64 = 1e-6;
const WARMUP: usize = 256;
const ARMS: [&str; 3] = ["daily_file", "frozen_training", "prewindow_rolling"];
const PARTITION_SEED: u64 = 42;
const REPLICATES: usize = 100;

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Stage {
    Point,
    Bootstrap,
    Summarize,
}

#[derive(Parser)]
#[command(about = "Associator increment against bispectrum and random cubic baselines")]
struct Args {
    #[arg(long)]
    input_root: PathBuf,
    #[arg(long)]
    scores: PathBuf,
    #[arg(long)]
    file_map: PathBuf,
    #[arg(long)]
    catalog: PathBuf,
    #[arg(long)]
    out_dir: PathBuf,
    #[arg(long, value_enum)]
    stage: Stage,
    /// Calibration arms to run, by name; default all three.
    #[arg(long)]
    arm: Vec<String>,
    /// Control seeds used (the first n of 1000..=1018).
    #[arg(long, default_value_t = 19)]
    controls: usize,
    /// First bootstrap draw index.
    #[arg(long, default_value_t = 0)]
    start: usize,
    /// One past the last bootstrap draw index.
    #[arg(long, default_value_t = REPLICATES)]
    end: usize,
    /// Retained E-281 results directory for the reproduction check of the summary.
    #[arg(long)]
    retained: Option<PathBuf>,
}

/// Column set of one model: baseline, plus the named blocks.
fn model_columns(associator: bool, bispectrum: bool, random: Option<usize>) -> Vec<usize> {
    let mut columns: Vec<usize> = (0..ASSOCIATOR_COLUMN).collect();
    if bispectrum {
        columns.extend(BISPECTRUM_START..RANDOM_START);
    }
    if let Some(index) = random {
        columns.push(RANDOM_START + index);
    }
    if associator {
        columns.push(ASSOCIATOR_COLUMN);
    }
    columns
}

fn model_name(associator: bool, bispectrum: bool, random: Option<usize>) -> String {
    let mut name = "B".to_owned();
    if bispectrum {
        name.push_str("+S");
    }
    if let Some(index) = random {
        name.push_str(&format!("+R{}", CONTROL_SEEDS[index]));
    }
    if associator {
        name.push_str("+A");
    }
    name
}

fn model_list(controls: usize) -> Vec<(String, Vec<usize>)> {
    let mut models = Vec::new();
    for bispectrum in [false, true] {
        for associator in [false, true] {
            models.push((
                model_name(associator, bispectrum, None),
                model_columns(associator, bispectrum, None),
            ));
        }
    }
    for index in 0..controls {
        for bispectrum in [false, true] {
            for associator in [false, true] {
                models.push((
                    model_name(associator, bispectrum, Some(index)),
                    model_columns(associator, bispectrum, Some(index)),
                ));
            }
        }
    }
    models
}

fn training_rms(data: &PreparedDataset, counts: &[u32]) -> Result<f64> {
    let mut squares = 0.0;
    let mut increments = 0.0;
    for file in &data.files {
        let multiplicity = f64::from(counts[usize::from(file.id)]);
        squares += file.increment_square_sum * multiplicity;
        increments += file.increment_count as f64 * multiplicity;
    }
    let rms = (squares / increments).sqrt();
    ensure!(rms.is_finite() && rms > 0.0, "invalid training calibration RMS");
    Ok(rms)
}

fn set_calibration(wide: &mut [f32], data: &PreparedDataset, arm: &str, rms: f64) -> Result<()> {
    ensure!(ARMS.contains(&arm), "unknown calibration arm {arm}");
    wide.par_chunks_mut(STRIDE).enumerate().for_each(|(row, values)| {
        values[PVI_COLUMN] = match arm {
            "frozen_training" => (data.pvi_numerator[row] / rms + EPSILON).ln() as f32,
            "prewindow_rolling" => data.rolling_log_pvi[row],
            _ => data.features[row * ORIGINAL_STRIDE + PVI_COLUMN],
        };
    });
    ensure!(
        wide.par_iter().all(|value| value.is_finite()),
        "nonfinite calibrated features"
    );
    Ok(())
}

fn standardize(wide: &[f32], rows: &[u32], columns: &[usize]) -> Result<(Vec<f64>, Vec<f64>)> {
    ensure!(!rows.is_empty(), "empty training rows");
    let width = columns.len();
    let sum = rows
        .par_chunks(65536)
        .map(|chunk| {
            let mut result = vec![0.0; width];
            for &row in chunk {
                for (slot, &column) in result.iter_mut().zip(columns) {
                    *slot += f64::from(wide[row as usize * STRIDE + column]);
                }
            }
            result
        })
        .reduce(
            || vec![0.0; width],
            |mut left, right| {
                left.iter_mut().zip(&right).for_each(|(a, b)| *a += b);
                left
            },
        );
    let mean: Vec<f64> = sum.iter().map(|value| value / rows.len() as f64).collect();
    let squares = rows
        .par_chunks(65536)
        .map(|chunk| {
            let mut result = vec![0.0; width];
            for &row in chunk {
                for ((slot, &column), center) in result.iter_mut().zip(columns).zip(&mean) {
                    let delta = f64::from(wide[row as usize * STRIDE + column]) - center;
                    *slot += delta * delta;
                }
            }
            result
        })
        .reduce(
            || vec![0.0; width],
            |mut left, right| {
                left.iter_mut().zip(&right).for_each(|(a, b)| *a += b);
                left
            },
        );
    let scale: Vec<f64> = squares.iter().map(|value| (value / rows.len() as f64).sqrt()).collect();
    ensure!(
        mean.iter().all(|value| value.is_finite())
            && scale.iter().all(|value| value.is_finite() && *value > 0.0),
        "nonfinite or zero training scale"
    );
    Ok((mean, scale))
}

fn weighted_roc_auc(logits: &[f64], labels: &[u8], weights: &[f64]) -> Result<f64> {
    ensure!(
        logits.len() == labels.len() && logits.len() == weights.len(),
        "metric dimension mismatch"
    );
    ensure!(logits.iter().all(|value| value.is_finite()), "nonfinite predicted logits");
    let mut order: Vec<usize> = (0..logits.len()).collect();
    order.par_sort_unstable_by(|&left, &right| logits[right].total_cmp(&logits[left]));
    let sorted: Vec<f64> = order.iter().map(|&index| logits[index]).collect();
    let sorted_labels: Vec<u8> = order.iter().map(|&index| labels[index]).collect();
    let sorted_weights: Vec<f64> = order.iter().map(|&index| weights[index]).collect();
    let auc = weighted_auc(&sorted, &sorted_labels, &sorted_weights);
    ensure!(auc.is_finite(), "undefined weighted ROC-AUC");
    Ok(auc)
}

struct Split<'a> {
    train_counts: &'a [u32],
    train_rows: &'a [u32],
    test_rows: &'a [u32],
    test_counts: &'a [u32],
}

/// Fit every model on the training rows and score the held-out rows; the ROC-AUC of a
/// model weights each test row by the multiplicity of its file.
fn evaluate_arm(
    data: &PreparedDataset,
    wide: &mut [f32],
    arm: &str,
    models: &[(String, Vec<usize>)],
    split: &Split<'_>,
) -> Result<Value> {
    let rms = training_rms(data, split.train_counts)?;
    set_calibration(wide, data, arm, rms)?;
    let wide: &[f32] = wide;
    let test_labels: Vec<u8> = split.test_rows.iter().map(|&row| data.labels[row as usize]).collect();
    let weights: Vec<f64> = split
        .test_rows
        .iter()
        .map(|&row| f64::from(split.test_counts[usize::from(data.file_index[row as usize])]))
        .collect();
    let results: Vec<Result<(String, f64, usize)>> = models
        .par_iter()
        .map(|(name, columns)| {
            let (mean, scale) = standardize(wide, split.train_rows, columns)?;
            let fit = fit_irls(
                wide,
                STRIDE,
                columns,
                split.train_rows,
                &data.labels,
                &mean,
                &scale,
                RIDGE,
            )?;
            ensure!(fit.converged, "{arm} model {name} exhausted the Newton budget");
            let logits: Vec<f64> = split
                .test_rows
                .par_iter()
                .map(|&row| {
                    let offset = row as usize * STRIDE;
                    fit.beta[0]
                        + columns
                            .iter()
                            .enumerate()
                            .map(|(slot, &column)| {
                                fit.beta[slot + 1] * (f64::from(wide[offset + column]) - mean[slot])
                                    / scale[slot]
                            })
                            .sum::<f64>()
                })
                .collect();
            Ok((name.clone(), weighted_roc_auc(&logits, &test_labels, &weights)?, fit.iterations))
        })
        .collect();
    let mut auc = serde_json::Map::new();
    let mut iterations = serde_json::Map::new();
    for result in results {
        let (name, value, steps) = result?;
        auc.insert(name.clone(), json!(value));
        iterations.insert(name, json!(steps));
    }
    Ok(json!({"arm":arm,"training_rms":rms,"auc":auc,"newton_iterations":iterations}))
}

fn write_atomic(path: &Path, value: &Value) -> Result<()> {
    let temporary = path.with_extension("json.part");
    fs::write(&temporary, serde_json::to_vec_pretty(value)?)?;
    fs::rename(&temporary, path)?;
    Ok(())
}

fn arms_requested(args: &Args) -> Result<Vec<&'static str>> {
    if args.arm.is_empty() {
        return Ok(ARMS.to_vec());
    }
    args.arm
        .iter()
        .map(|name| {
            ARMS.iter()
                .copied()
                .find(|arm| arm == name)
                .with_context(|| format!("unknown calibration arm {name}"))
        })
        .collect()
}

/// Linear-interpolated percentile of a sorted slice at fraction q.
fn linear_percentile(sorted: &[f64], q: f64) -> f64 {
    let position = q * (sorted.len() - 1) as f64;
    let (low, high) = (position.floor() as usize, position.ceil() as usize);
    sorted[low] + (sorted[high] - sorted[low]) * (position - low as f64)
}

fn interval(mut values: Vec<f64>) -> Value {
    values.sort_by(f64::total_cmp);
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    json!({
        "draws": values.len(),
        "mean": mean,
        "median": linear_percentile(&values, 0.5),
        "low_2p5": linear_percentile(&values, 0.025),
        "high_97p5": linear_percentile(&values, 0.975),
        "minimum": values[0],
        "maximum": values[values.len() - 1],
    })
}

fn auc_of(record: &Value, name: &str) -> Result<f64> {
    record["auc"][name].as_f64().with_context(|| format!("missing model {name}"))
}

/// Statistics of one record over the control seeds present in it.
fn statistics(record: &Value) -> Result<Value> {
    let base = auc_of(record, "B")?;
    let delta_a = auc_of(record, "B+A")? - base;
    let delta_s = auc_of(record, "B+S")? - base;
    let delta_sa = auc_of(record, "B+S+A")? - auc_of(record, "B+S")?;
    let mut random = Vec::new();
    let mut primary = Vec::new();
    let mut head_to_head = Vec::new();
    for seed in CONTROL_SEEDS {
        let key = format!("B+R{seed}");
        if record["auc"].get(&key).is_none() {
            continue;
        }
        random.push(auc_of(record, &key)? - base);
        primary.push(
            auc_of(record, &format!("B+S+R{seed}+A"))? - auc_of(record, &format!("B+S+R{seed}"))?,
        );
        head_to_head.push(auc_of(record, "B+A")? - auc_of(record, &key)?);
    }
    let mean = |values: &[f64]| values.iter().sum::<f64>() / values.len() as f64;
    ensure!(!random.is_empty(), "record holds no control seeds");
    let delta_r = mean(&random);
    Ok(json!({
        "baseline_auc": base,
        "d_a": delta_a,
        "d_s": delta_s,
        "d_sa": delta_sa,
        "d_r": delta_r,
        "d_r_over_d_a": delta_r / delta_a,
        "d_primary": mean(&primary),
        "a_minus_r": mean(&head_to_head),
        "controls": random.len(),
    }))
}

fn summarize(args: &Args) -> Result<()> {
    let arms = arms_requested(args)?;
    let mut summary = serde_json::Map::new();
    let mut per_draw: Vec<(usize, Vec<Value>)> = Vec::new();
    for arm in &arms {
        let mut draws = Vec::new();
        let mut index = 0;
        while let Ok(text) = fs::read(args.out_dir.join(format!("bootstrap-{index:03}-{arm}.json"))) {
            let record: Value = serde_json::from_slice(&text)?;
            draws.push(statistics(&record)?);
            index += 1;
        }
        let key = |field: &str| draws.iter().map(|d| d[field].as_f64().unwrap()).collect::<Vec<_>>();
        let point_path = args.out_dir.join(format!("point-{arm}.json"));
        let point = if point_path.exists() {
            statistics(&serde_json::from_slice(&fs::read(point_path)?)?)?
        } else {
            Value::Null
        };
        summary.insert(
            (*arm).to_owned(),
            if draws.is_empty() {
                json!({"point": point, "bootstrap": null})
            } else {
                json!({
                    "point": point,
                    "bootstrap": {
                        "d_a": interval(key("d_a")),
                        "d_s": interval(key("d_s")),
                        "d_sa": interval(key("d_sa")),
                        "d_r": interval(key("d_r")),
                        "d_primary": interval(key("d_primary")),
                        "a_minus_r": interval(key("a_minus_r")),
                    }
                })
            },
        );
        per_draw.push((draws.len(), draws));
    }
    let common = per_draw.iter().map(|(count, _)| *count).min().unwrap_or(0);
    if common > 0 {
        let minimum = |field: &str| -> Vec<f64> {
            (0..common)
                .map(|draw| {
                    per_draw
                        .iter()
                        .map(|(_, draws)| draws[draw][field].as_f64().unwrap())
                        .fold(f64::INFINITY, f64::min)
                })
                .collect()
        };
        summary.insert(
            "global_minimum_over_arms".to_owned(),
            json!({
                "arms": arms,
                "draws": common,
                "d_a": interval(minimum("d_a")),
                "d_primary": interval(minimum("d_primary")),
                "d_r": interval(minimum("d_r")),
            }),
        );
    }
    if let Some(retained) = &args.retained {
        summary.insert("reproduction".to_owned(), reproduction(args, retained, &arms)?);
    }
    write_atomic(&args.out_dir.join("summary.json"), &Value::Object(summary))
}

/// Largest absolute difference of the B and B+A ROC-AUC against the retained E-281 records.
fn reproduction(args: &Args, retained: &Path, arms: &[&str]) -> Result<Value> {
    let mut rows = Vec::new();
    let mut worst = 0.0_f64;
    let arm_position = |name: &str| ARMS.iter().position(|arm| *arm == name).unwrap();
    for arm in arms {
        let slot = arm_position(arm);
        let point = args.out_dir.join(format!("point-{arm}.json"));
        if point.exists() {
            let ours: Value = serde_json::from_slice(&fs::read(point)?)?;
            let cv: Value = serde_json::from_slice(&fs::read(retained.join("cv-seed-42.json"))
                .context("retained cv-seed-42.json")?)?;
            let fold = &cv["payload"]["arms"][slot]["folds"][0];
            for (model, field) in [("B", "baseline"), ("B+A", "augmented")] {
                let diff = (auc_of(&ours, model)? - fold[field]["roc_auc"].as_f64().unwrap()).abs();
                worst = worst.max(diff);
                rows.push(json!({"arm":arm,"stage":"point","model":model,"abs_difference":diff}));
            }
        }
        for index in 0..3 {
            let path = args.out_dir.join(format!("bootstrap-{index:03}-{arm}.json"));
            if !path.exists() {
                continue;
            }
            let ours: Value = serde_json::from_slice(&fs::read(path)?)?;
            let theirs: Value = serde_json::from_slice(&fs::read(
                retained.join(format!("bootstrap-{index:03}.json")),
            )?)?;
            let entry = &theirs["payload"]["arms"][slot];
            for (model, field) in [("B", "baseline"), ("B+A", "augmented")] {
                let diff = (auc_of(&ours, model)? - entry[field]["roc_auc"].as_f64().unwrap()).abs();
                worst = worst.max(diff);
                rows.push(json!({"arm":arm,"stage":format!("bootstrap-{index}"),"model":model,"abs_difference":diff}));
            }
        }
    }
    Ok(json!({"maximum_abs_difference": worst, "comparisons": rows}))
}

fn main() -> Result<()> {
    let args = Args::parse();
    ensure!((1..=CONTROL_SEEDS.len()).contains(&args.controls), "controls outside 1..=19");
    ensure!(args.start < args.end && args.end <= REPLICATES, "bootstrap range outside the planned draws");
    fs::create_dir_all(&args.out_dir)?;
    if matches!(args.stage, Stage::Summarize) {
        return summarize(&args);
    }
    let arms = arms_requested(&args)?;
    let data = prepare(&args.input_root, &args.scores, &args.file_map, &args.catalog, WARMUP)
        .context("prepare the admitted E-281 dataset")?;
    eprintln!("prepared {} rows, {} files", data.labels.len(), data.files.len());
    let tensors = random_cubic_tensors(&CONTROL_SEEDS);
    let extra = extra_columns(&args.input_root, &data, &tensors, WARMUP)?;
    eprintln!("extra columns built");
    let rows = data.labels.len();
    let mut wide = vec![0.0_f32; rows * STRIDE];
    wide.par_chunks_mut(STRIDE).enumerate().for_each(|(row, values)| {
        values[..ORIGINAL_STRIDE]
            .copy_from_slice(&data.features[row * ORIGINAL_STRIDE..(row + 1) * ORIGINAL_STRIDE]);
        values[BISPECTRUM_START..RANDOM_START].copy_from_slice(
            &extra.bispectrum[row * BISPECTRUM_FEATURES..(row + 1) * BISPECTRUM_FEATURES],
        );
        values[RANDOM_START..].copy_from_slice(
            &extra.random[row * CONTROL_SEEDS.len()..(row + 1) * CONTROL_SEEDS.len()],
        );
    });
    drop(extra);
    let file_ids: Vec<u16> = data.files.iter().map(|file| file.id).collect();
    let primary_folds = folds(&file_ids, PARTITION_SEED);
    let test_ids = &primary_folds[0];
    let test_set: BTreeSet<u16> = test_ids.iter().copied().collect();
    let train_ids: Vec<u16> = file_ids.iter().copied().filter(|id| !test_set.contains(id)).collect();
    let test_counts_fixed = unit_counts(test_ids, data.files.len());
    let test_rows = selected_rows(&data, &test_counts_fixed);
    let models = model_list(args.controls);
    match args.stage {
        Stage::Point => {
            let train_counts = unit_counts(&train_ids, data.files.len());
            let train_rows = selected_rows(&data, &train_counts);
            for arm in arms {
                let path = args.out_dir.join(format!("point-{arm}.json"));
                if path.exists() {
                    continue;
                }
                eprintln!("point arm {arm}: {} models", models.len());
                let split = Split {
                    train_counts: &train_counts,
                    train_rows: &train_rows,
                    test_rows: &test_rows,
                    test_counts: &test_counts_fixed,
                };
                let record = evaluate_arm(&data, &mut wide, arm, &models, &split)?;
                write_atomic(&path, &record)?;
            }
        }
        Stage::Bootstrap => {
            for index in args.start..args.end {
                let pending: Vec<&str> = arms
                    .iter()
                    .copied()
                    .filter(|arm| !args.out_dir.join(format!("bootstrap-{index:03}-{arm}.json")).exists())
                    .collect();
                if pending.is_empty() {
                    continue;
                }
                let mut random = ChaCha8Rng::seed_from_u64(10000 + index as u64);
                let train_counts = draw_counts(&train_ids, data.files.len(), &mut random);
                let test_counts = draw_counts(test_ids, data.files.len(), &mut random);
                let train_rows = selected_rows(&data, &train_counts);
                for arm in pending {
                    eprintln!("bootstrap {index} arm {arm}");
                    let split = Split {
                        train_counts: &train_counts,
                        train_rows: &train_rows,
                        test_rows: &test_rows,
                        test_counts: &test_counts,
                    };
                    let record = evaluate_arm(&data, &mut wide, arm, &models, &split)?;
                    write_atomic(
                        &args.out_dir.join(format!("bootstrap-{index:03}-{arm}.json")),
                        &record,
                    )?;
                }
            }
        }
        Stage::Summarize => unreachable!("summarize returns before data preparation"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_list_has_four_models_per_seed_and_unique_names() {
        let models = model_list(3);
        assert_eq!(models.len(), 4 + 3 * 4);
        let names: BTreeSet<&str> = models.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names.len(), models.len());
        let full = models.iter().find(|(name, _)| name == "B+S+R1001+A").unwrap();
        assert_eq!(full.1.len(), 6 + BISPECTRUM_FEATURES + 2);
        assert!(full.1.iter().all(|&column| column < STRIDE));
        let baseline = models.iter().find(|(name, _)| name == "B").unwrap();
        assert_eq!(baseline.1, vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn percentile_interpolates_linearly() {
        let values = vec![0.0, 1.0, 2.0, 3.0, 4.0];
        assert_eq!(linear_percentile(&values, 0.5), 2.0);
        assert!((linear_percentile(&values, 0.125) - 0.5).abs() < 1e-12);
        assert_eq!(linear_percentile(&values, 1.0), 4.0);
    }

    #[test]
    fn statistics_follow_the_declared_contrasts() {
        let mut auc = serde_json::Map::new();
        for (name, value) in [
            ("B", 0.80),
            ("B+A", 0.802),
            ("B+S", 0.83),
            ("B+S+A", 0.8305),
            ("B+R1000", 0.801),
            ("B+R1000+A", 0.0),
            ("B+S+R1000", 0.831),
            ("B+S+R1000+A", 0.8316),
        ] {
            auc.insert(name.to_owned(), json!(value));
        }
        let stats = statistics(&json!({ "auc": auc })).unwrap();
        let close = |field: &str, expected: f64| {
            assert!((stats[field].as_f64().unwrap() - expected).abs() < 1e-12, "{field}");
        };
        close("d_a", 0.002);
        close("d_s", 0.03);
        close("d_sa", 0.0005);
        close("d_r", 0.001);
        close("d_r_over_d_a", 0.5);
        close("d_primary", 0.0006);
        close("a_minus_r", 0.001);
    }

    #[test]
    fn weighted_auc_ranks_a_separable_sample() {
        let logits = [3.0, 2.0, 1.0, 0.0];
        assert_eq!(weighted_roc_auc(&logits, &[1, 1, 0, 0], &[1.0; 4]).unwrap(), 1.0);
        assert_eq!(weighted_roc_auc(&logits, &[0, 0, 1, 1], &[1.0; 4]).unwrap(), 0.0);
        assert_eq!(weighted_roc_auc(&logits, &[1, 0, 1, 0], &[1.0; 4]).unwrap(), 0.75);
    }
}
