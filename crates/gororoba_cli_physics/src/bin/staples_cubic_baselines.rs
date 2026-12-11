// SPDX-License-Identifier: MIT
//! The staple-associator increment against bispectrum and random cubic baselines.
//!
//! Runs the C-1741 fold-0 pipeline (file-grouped partition of seed 42, paired whole-file
//! bootstrap on the stream ChaCha8(10000 + index), refits in every draw) with the baseline
//! extended by bispectrum columns of the same six-row windows and by random cubic forms of
//! the associator's degree and receptive field. `--control flexible` ties the sign of each
//! (k, j, i) term to minus its (i, j, k) partner, so the control keeps the flexible law
//! [x, y, x] = 0 that makes the associator vanish on a steady field. `--control relabeled`
//! reads the associator through packing-admitted relabelings of the staple coordinates and
//! `--control twist` uses the associators of random basis-alternative twists. Each record
//! carries the response of its controls with a steady staple in two adjacent slots, which
//! is zero for a control that shares the associator's second-order response.

use anyhow::{Context, Result, ensure};
use clap::{Parser, ValueEnum};
use gororoba_cli_physics::{
    staple_associator::{STAPLE_DIM, staple_embedding},
    staple_calibration::{PreparedDataset, prepare},
    staple_controls::SparseCubicTensor,
    staple_cubic_baselines::{
        BISPECTRUM_FEATURES, alternative_twist_tensors, extra_columns, flexible_cubic_tensors,
        random_cubic_tensors, relabeled_cubic_tensors,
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
/// Largest admitted reproduction difference against the retained E-281 AUCs.
const REPRODUCTION_TOLERANCE: f64 = 1e-7;
/// Bootstrap draws the reproduction check compares (the retained E-281 draws 0..3).
const REPRODUCED_DRAWS: usize = 3;
/// Field of the steady staple in the steady-response probe of a control.
const STEADY_FIELD: [f64; 3] = [3.1, -4.2, 5.3];

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum Control {
    /// Every sign of the canonical support redrawn independently.
    Free,
    /// Signs of each outer-swap pair (i, j, k), (k, j, i) tied opposite.
    Flexible,
    /// The associator read through a relabeling of lags and channels.
    Relabeled,
    /// The associator of a random basis-alternative twist.
    Twist,
}

impl Control {
    fn label(self) -> &'static str {
        match self {
            Control::Free => "free",
            Control::Flexible => "flexible",
            Control::Relabeled => "relabeled",
            Control::Twist => "twist",
        }
    }
}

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
    /// Sign rule of the random cubic control.
    #[arg(long, value_enum, default_value_t = Control::Free)]
    control: Control,
    /// Also fit B+R_s+R_t for consecutive control seeds, the two-control analogue of B+R_s+A.
    #[arg(long)]
    control_pairs: bool,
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

/// Baseline plus the controls of two consecutive seeds.
fn pair_model(first: usize) -> (String, Vec<usize>) {
    let mut columns: Vec<usize> = (0..ASSOCIATOR_COLUMN).collect();
    columns.extend([RANDOM_START + first, RANDOM_START + first + 1]);
    (format!("B+R{}+R{}", CONTROL_SEEDS[first], CONTROL_SEEDS[first + 1]), columns)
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
    identity: &RunIdentity,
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
    Ok(json!({
        "arm": arm,
        "control_family": identity.control.label(),
        "control_seeds": &CONTROL_SEEDS[..identity.controls],
        "training_rms": rms,
        "auc": auc,
        "newton_iterations": iterations,
    }))
}

/// Control family, seed count and two-control models a record was computed under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RunIdentity {
    control: Control,
    controls: usize,
    pairs: bool,
}

impl RunIdentity {
    fn models(&self) -> Vec<(String, Vec<usize>)> {
        let mut models = model_list(self.controls);
        if self.pairs {
            models.extend((0..self.controls.saturating_sub(1)).map(pair_model));
        }
        models
    }
}

fn read_record(path: &Path) -> Result<Value> {
    let text = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    serde_json::from_slice(&text).with_context(|| format!("parse {}", path.display()))
}

/// Control family of a record. A record without the field predates it and used the free
/// rule; a field that is present holds a string.
fn record_family(record: &Value) -> Result<&str> {
    match record.get("control_family") {
        None => Ok("free"),
        Some(family) => family.as_str().context("control_family is not a string"),
    }
}

/// Run identity a record declares through its model names: its control seeds are the
/// leading seeds of CONTROL_SEEDS that have a B+R_s model.
fn declared_identity(record: &Value, control: Control) -> Result<RunIdentity> {
    let table = record["auc"].as_object().context("record holds no ROC-AUC table")?;
    let controls = CONTROL_SEEDS
        .iter()
        .take_while(|seed| table.contains_key(&format!("B+R{seed}")))
        .count();
    ensure!(controls > 0, "record holds no control seeds");
    let pairs = controls > 1 && table.contains_key(&pair_model(0).0);
    Ok(RunIdentity { control, controls, pairs })
}

/// T(w, s, s) of each control, normalized, with s the staple of the steady field
/// STEADY_FIELD and w a fixed vector off the steady subspace: zero for a control whose
/// score is second order in the departure from a steady field.
fn steady_responses(tensors: &[SparseCubicTensor]) -> Vec<f64> {
    let steady = staple_embedding(&[STEADY_FIELD; 4])[0];
    let probe: [f64; STAPLE_DIM] = std::array::from_fn(|n| 1.0 - 0.07 * ((n * n) % 11) as f64);
    tensors.iter().map(|tensor| tensor.normalized_score(&probe, &steady, &steady)).collect()
}

/// A record is admitted when its arm, control family and listed seeds match the identity
/// and its ROC-AUC table holds exactly the identity's models, each a number in [0, 1].
fn check_record(record: &Value, arm: &str, identity: &RunIdentity) -> Result<()> {
    ensure!(record["arm"] == arm, "record holds another arm");
    let family = record_family(record)?;
    ensure!(family == identity.control.label(), "record was computed with the {family} control");
    if let Some(seeds) = record.get("control_seeds") {
        ensure!(
            *seeds == json!(&CONTROL_SEEDS[..identity.controls]),
            "record lists another control seed set"
        );
    }
    let table = record["auc"].as_object().context("record holds no ROC-AUC table")?;
    let expected: BTreeSet<String> = identity.models().into_iter().map(|(name, _)| name).collect();
    ensure!(
        table.len() == expected.len() && table.keys().all(|name| expected.contains(name)),
        "record holds {} models where its run identity has {}",
        table.len(),
        expected.len()
    );
    for (name, value) in table {
        let auc = value.as_f64().with_context(|| format!("model {name} has no numeric ROC-AUC"))?;
        ensure!((0.0..=1.0).contains(&auc), "model {name} has ROC-AUC {auc} outside [0, 1]");
    }
    match record.get("control_steady_response") {
        Some(response) => {
            let response = response.as_array().context("steady response is not an array")?;
            ensure!(
                response.len() == identity.controls,
                "record holds {} steady responses for {} controls",
                response.len(),
                identity.controls
            );
            for value in response {
                let value = value.as_f64().context("steady response is not numeric")?;
                ensure!(value.is_finite() && value >= 0.0, "steady response {value} is no norm");
            }
        }
        // The free and tied-sign records on file predate the field.
        None => ensure!(
            matches!(identity.control, Control::Free | Control::Flexible),
            "record of the {} family holds no steady response",
            identity.control.label()
        ),
    }
    Ok(())
}

/// Admit a record under the identity its model names declare; every record of one stage
/// shares that identity.
fn admit(
    record: &Value,
    arm: &str,
    control: Control,
    stage: &mut Option<RunIdentity>,
) -> Result<RunIdentity> {
    let identity = declared_identity(record, control)?;
    check_record(record, arm, &identity)?;
    if let Some(first) = *stage {
        ensure!(
            first == identity,
            "record has {} controls (pairs: {}) where its stage has {} (pairs: {})",
            identity.controls,
            identity.pairs,
            first.controls,
            first.pairs
        );
    } else {
        *stage = Some(identity);
    }
    Ok(identity)
}

/// A resumed run skips an existing record only when the record is admitted under the
/// run's own identity.
fn check_existing(path: &Path, arm: &str, identity: &RunIdentity) -> Result<()> {
    check_record(&read_record(path)?, arm, identity)
        .with_context(|| format!("resume over {}", path.display()))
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
    let arms = args
        .arm
        .iter()
        .map(|name| {
            ARMS.iter()
                .copied()
                .find(|arm| arm == name)
                .with_context(|| format!("unknown calibration arm {name}"))
        })
        .collect::<Result<Vec<_>>>()?;
    let distinct: BTreeSet<&str> = arms.iter().copied().collect();
    ensure!(distinct.len() == arms.len(), "an arm is named twice");
    Ok(arms)
}

/// Linear-interpolated percentile of a sorted, nonempty slice at fraction q.
fn linear_percentile(sorted: &[f64], q: f64) -> Result<f64> {
    ensure!(!sorted.is_empty(), "percentile of an empty sample");
    let position = q * (sorted.len() - 1) as f64;
    let (low, high) = (position.floor() as usize, position.ceil() as usize);
    Ok(sorted[low] + (sorted[high] - sorted[low]) * (position - low as f64))
}

fn interval(mut values: Vec<f64>) -> Result<Value> {
    ensure!(
        !values.is_empty() && values.iter().all(|value| value.is_finite()),
        "interval over an empty or nonfinite sample"
    );
    values.sort_by(f64::total_cmp);
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    Ok(json!({
        "draws": values.len(),
        "mean": mean,
        "median": linear_percentile(&values, 0.5)?,
        "low_2p5": linear_percentile(&values, 0.025)?,
        "high_97p5": linear_percentile(&values, 0.975)?,
        "minimum": values[0],
        "maximum": values[values.len() - 1],
    }))
}

fn field(statistics: &Value, name: &str) -> Result<f64> {
    statistics[name].as_f64().with_context(|| format!("missing statistic {name}"))
}

/// Bootstrap records of one arm: none, or exactly draws 0..expected. A partial run declares
/// its length through --end; any other set of draws holds a lost or a stray record.
fn bootstrap_records(out_dir: &Path, arm: &str, expected: usize) -> Result<Vec<Value>> {
    let path = |index: usize| out_dir.join(format!("bootstrap-{index:03}-{arm}.json"));
    let mut present = Vec::new();
    for index in 0..REPLICATES {
        let candidate = path(index);
        if candidate.try_exists().with_context(|| format!("stat {}", candidate.display()))? {
            present.push(index);
        }
    }
    if present.is_empty() {
        return Ok(Vec::new());
    }
    ensure!(
        present.iter().copied().eq(0..expected),
        "{arm} holds {} bootstrap draws ending at {:?}; the run declares draws 0..{expected}",
        present.len(),
        present.last()
    );
    present.iter().map(|&index| read_record(&path(index))).collect()
}

fn auc_of(record: &Value, name: &str) -> Result<f64> {
    record["auc"][name].as_f64().with_context(|| format!("missing model {name}"))
}

/// Statistics of one admitted record over the control seeds of its identity.
fn statistics(record: &Value, identity: &RunIdentity) -> Result<Value> {
    let base = auc_of(record, "B")?;
    let delta_a = auc_of(record, "B+A")? - base;
    let delta_s = auc_of(record, "B+S")? - base;
    let delta_sa = auc_of(record, "B+S+A")? - auc_of(record, "B+S")?;
    let seeds = &CONTROL_SEEDS[..identity.controls];
    ensure!(!seeds.is_empty(), "record holds no control seeds");
    let mut random = Vec::new();
    let mut primary = Vec::new();
    let mut head_to_head = Vec::new();
    let mut over_random = Vec::new();
    for seed in seeds {
        let key = format!("B+R{seed}");
        random.push(auc_of(record, &key)? - base);
        primary.push(
            auc_of(record, &format!("B+S+R{seed}+A"))? - auc_of(record, &format!("B+S+R{seed}"))?,
        );
        head_to_head.push(auc_of(record, "B+A")? - auc_of(record, &key)?);
        over_random.push(auc_of(record, &format!("B+R{seed}+A"))? - auc_of(record, &key)?);
    }
    let mean = |values: &[f64]| values.iter().sum::<f64>() / values.len() as f64;
    let delta_r = mean(&random);
    let mut pairs = Vec::new();
    if identity.pairs {
        for window in seeds.windows(2) {
            let key = format!("B+R{}+R{}", window[0], window[1]);
            pairs.push(auc_of(record, &key)? - auc_of(record, &format!("B+R{}", window[0]))?);
        }
    }
    let delta_rr = if pairs.is_empty() { Value::Null } else { json!(mean(&pairs)) };
    Ok(json!({
        "baseline_auc": base,
        "d_a": delta_a,
        "d_s": delta_s,
        "d_sa": delta_sa,
        "d_r": delta_r,
        "d_r_over_d_a": delta_r / delta_a,
        "d_primary": mean(&primary),
        "a_minus_r": mean(&head_to_head),
        "d_ra": mean(&over_random),
        "d_rr": delta_rr,
        "control_pairs": pairs.len(),
        "controls": random.len(),
    }))
}

fn summarize(args: &Args) -> Result<()> {
    ensure!(args.start == 0, "the summary reads draws 0..end; --end declares a partial run");
    let arms = arms_requested(args)?;
    let mut summary = serde_json::Map::new();
    summary.insert("control_family".to_owned(), json!(args.control.label()));
    let mut per_draw: Vec<(usize, Vec<Value>)> = Vec::new();
    let mut point_stage = None;
    let mut bootstrap_stage = None;
    for arm in &arms {
        let records = bootstrap_records(&args.out_dir, arm, args.end)?;
        let mut draws = Vec::with_capacity(records.len());
        for (index, record) in records.iter().enumerate() {
            let identity = admit(record, arm, args.control, &mut bootstrap_stage)
                .with_context(|| format!("{arm} bootstrap draw {index}"))?;
            ensure!(!identity.pairs, "{arm} bootstrap draw {index} holds two-control models");
            draws.push(statistics(record, &identity)?);
        }
        let key = |name: &str| -> Result<Vec<f64>> { draws.iter().map(|d| field(d, name)).collect() };
        let point_path = args.out_dir.join(format!("point-{arm}.json"));
        let point = if point_path
            .try_exists()
            .with_context(|| format!("stat {}", point_path.display()))?
        {
            let record = read_record(&point_path)?;
            let identity = admit(&record, arm, args.control, &mut point_stage)
                .with_context(|| format!("{arm} point record"))?;
            statistics(&record, &identity)?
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
                        "controls": draws[0]["controls"],
                        "d_a": interval(key("d_a")?)?,
                        "d_s": interval(key("d_s")?)?,
                        "d_sa": interval(key("d_sa")?)?,
                        "d_r": interval(key("d_r")?)?,
                        "d_primary": interval(key("d_primary")?)?,
                        "a_minus_r": interval(key("a_minus_r")?)?,
                        "d_ra": interval(key("d_ra")?)?,
                    }
                })
            },
        );
        per_draw.push((draws.len(), draws));
    }
    let common = per_draw.iter().map(|(count, _)| *count).min().unwrap_or(0);
    ensure!(
        per_draw.iter().all(|(count, _)| *count == common),
        "arms hold different bootstrap draw counts: {:?}",
        per_draw.iter().map(|(count, _)| *count).collect::<Vec<_>>()
    );
    if common > 0 {
        let minimum = |name: &str| -> Result<Vec<f64>> {
            (0..common)
                .map(|draw| {
                    per_draw
                        .iter()
                        .map(|(_, draws)| field(&draws[draw], name))
                        .try_fold(f64::INFINITY, |low, value| Ok::<f64, anyhow::Error>(low.min(value?)))
                })
                .collect()
        };
        summary.insert(
            "global_minimum_over_arms".to_owned(),
            json!({
                "arms": arms,
                "draws": common,
                "d_a": interval(minimum("d_a")?)?,
                "d_primary": interval(minimum("d_primary")?)?,
                "d_r": interval(minimum("d_r")?)?,
            }),
        );
    }
    if let Some(retained) = &args.retained {
        summary.insert("reproduction".to_owned(), reproduction(args, retained, &arms)?);
    }
    write_atomic(&args.out_dir.join("summary.json"), &Value::Object(summary))
}

/// Absolute differences of the B and B+A ROC-AUC against the retained E-281 records: the
/// point fold and bootstrap draws 0..3 of every requested arm, each present, each labeled
/// with its arm, each within `REPRODUCTION_TOLERANCE`.
fn reproduction(args: &Args, retained: &Path, arms: &[&str]) -> Result<Value> {
    let read = |path: PathBuf| read_record(&path);
    let cv = read(retained.join("cv-seed-42.json"))?;
    let mut rows = Vec::new();
    let mut worst = 0.0_f64;
    for arm in arms {
        let slot = ARMS
            .iter()
            .position(|name| name == arm)
            .with_context(|| format!("unknown calibration arm {arm}"))?;
        let mut pairs = vec![(
            "point".to_owned(),
            read(args.out_dir.join(format!("point-{arm}.json")))?,
            cv["payload"]["arms"][slot]["folds"][0].clone(),
        )];
        for index in 0..REPRODUCED_DRAWS {
            pairs.push((
                format!("bootstrap-{index}"),
                read(args.out_dir.join(format!("bootstrap-{index:03}-{arm}.json")))?,
                read(retained.join(format!("bootstrap-{index:03}.json")))?["payload"]["arms"][slot]
                    .clone(),
            ));
        }
        for (stage, ours, theirs) in pairs {
            ensure!(ours["arm"] == *arm, "{stage} record of {arm} holds another arm");
            ensure!(theirs["arm"] == *arm, "retained {stage} entry {slot} is not arm {arm}");
            for (model, field) in [("B", "baseline"), ("B+A", "augmented")] {
                let expected = theirs[field]["roc_auc"]
                    .as_f64()
                    .with_context(|| format!("retained {stage} {arm} {field} roc_auc"))?;
                let difference = (auc_of(&ours, model)? - expected).abs();
                worst = worst.max(difference);
                rows.push(json!({"arm":arm,"stage":stage,"model":model,"abs_difference":difference}));
            }
        }
    }
    ensure!(
        rows.len() == arms.len() * (1 + REPRODUCED_DRAWS) * 2,
        "reproduction compared {} cells",
        rows.len()
    );
    ensure!(
        worst <= REPRODUCTION_TOLERANCE,
        "reproduction difference {worst} exceeds {REPRODUCTION_TOLERANCE}"
    );
    Ok(json!({"maximum_abs_difference": worst, "tolerance": REPRODUCTION_TOLERANCE, "comparisons": rows}))
}

fn main() -> Result<()> {
    let args = Args::parse();
    ensure!((1..=CONTROL_SEEDS.len()).contains(&args.controls), "controls outside 1..=19");
    ensure!(args.start < args.end && args.end <= REPLICATES, "bootstrap range outside the planned draws");
    ensure!(
        !args.control_pairs || (args.controls > 1 && matches!(args.stage, Stage::Point)),
        "--control-pairs applies to the point stage with at least two controls"
    );
    fs::create_dir_all(&args.out_dir)?;
    if matches!(args.stage, Stage::Summarize) {
        return summarize(&args);
    }
    let arms = arms_requested(&args)?;
    let data = prepare(&args.input_root, &args.scores, &args.file_map, &args.catalog, WARMUP)
        .context("prepare the admitted E-281 dataset")?;
    eprintln!("prepared {} rows, {} files", data.labels.len(), data.files.len());
    let tensors = match args.control {
        Control::Free => random_cubic_tensors(&CONTROL_SEEDS),
        Control::Flexible => flexible_cubic_tensors(&CONTROL_SEEDS)?,
        Control::Relabeled => relabeled_cubic_tensors(&CONTROL_SEEDS),
        Control::Twist => alternative_twist_tensors(&CONTROL_SEEDS),
    };
    let steady_response = steady_responses(&tensors[..args.controls]);
    let identity =
        RunIdentity { control: args.control, controls: args.controls, pairs: args.control_pairs };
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
    let models = identity.models();
    match args.stage {
        Stage::Point => {
            let train_counts = unit_counts(&train_ids, data.files.len());
            let train_rows = selected_rows(&data, &train_counts);
            for arm in arms {
                let path = args.out_dir.join(format!("point-{arm}.json"));
                if path.exists() {
                    check_existing(&path, arm, &identity)?;
                    continue;
                }
                eprintln!("point arm {arm}: {} models", models.len());
                let split = Split {
                    train_counts: &train_counts,
                    train_rows: &train_rows,
                    test_rows: &test_rows,
                    test_counts: &test_counts_fixed,
                };
                let mut record = evaluate_arm(&data, &mut wide, arm, &models, &split, &identity)?;
                record["control_steady_response"] = json!(steady_response);
                write_atomic(&path, &record)?;
            }
        }
        Stage::Bootstrap => {
            for index in args.start..args.end {
                let mut pending: Vec<&str> = Vec::new();
                for &arm in &arms {
                    let path = args.out_dir.join(format!("bootstrap-{index:03}-{arm}.json"));
                    if path.exists() {
                        check_existing(&path, arm, &identity)?;
                    } else {
                        pending.push(arm);
                    }
                }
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
                    let mut record =
                        evaluate_arm(&data, &mut wide, arm, &models, &split, &identity)?;
                    record["control_steady_response"] = json!(steady_response);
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
        assert_eq!(linear_percentile(&values, 0.5).unwrap(), 2.0);
        assert!((linear_percentile(&values, 0.125).unwrap() - 0.5).abs() < 1e-12);
        assert_eq!(linear_percentile(&values, 1.0).unwrap(), 4.0);
        assert!(linear_percentile(&[], 0.5).is_err());
        assert!(interval(vec![1.0, f64::NAN]).is_err());
    }

    fn record_for(arm: &str, identity: &RunIdentity) -> Value {
        let auc: serde_json::Map<String, Value> =
            identity.models().into_iter().map(|(name, _)| (name, json!(0.8))).collect();
        json!({
            "arm": arm,
            "control_family": identity.control.label(),
            "control_seeds": &CONTROL_SEEDS[..identity.controls],
            "auc": auc,
        })
    }

    #[test]
    fn bootstrap_records_admit_none_or_exactly_the_declared_draws() {
        let dir =
            std::env::temp_dir().join(format!("cubic-baselines-draws-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let free = RunIdentity { control: Control::Free, controls: 1, pairs: false };
        let record = record_for("daily_file", &free);
        let path = |index: usize| dir.join(format!("bootstrap-{index:03}-daily_file.json"));
        assert!(bootstrap_records(&dir, "daily_file", 3).unwrap().is_empty());
        for index in [0, 2] {
            write_atomic(&path(index), &record).unwrap();
        }
        assert!(bootstrap_records(&dir, "daily_file", 3).is_err());
        write_atomic(&path(1), &record).unwrap();
        assert_eq!(bootstrap_records(&dir, "daily_file", 3).unwrap().len(), 3);
        assert!(bootstrap_records(&dir, "daily_file", 4).is_err());
        assert!(bootstrap_records(&dir, "daily_file", 2).is_err());
        assert!(check_existing(&path(0), "daily_file", &free).is_ok());
        assert!(check_existing(&path(0), "frozen_training", &free).is_err());
        for index in 0..3 {
            fs::remove_file(path(index)).unwrap();
        }
        fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn a_record_is_admitted_only_under_its_own_identity() {
        let free = RunIdentity { control: Control::Free, controls: 2, pairs: false };
        let record = record_for("daily_file", &free);
        assert!(check_record(&record, "daily_file", &free).is_ok());
        assert!(check_record(&record, "frozen_training", &free).is_err());
        let flexible = RunIdentity { control: Control::Flexible, ..free };
        assert!(check_record(&record, "daily_file", &flexible).is_err());
        assert!(check_record(&record, "daily_file", &RunIdentity { controls: 1, ..free }).is_err());
        assert!(check_record(&record, "daily_file", &RunIdentity { pairs: true, ..free }).is_err());
        let mut legacy = record.clone();
        legacy.as_object_mut().unwrap().remove("control_family");
        legacy.as_object_mut().unwrap().remove("control_seeds");
        assert!(check_record(&legacy, "daily_file", &free).is_ok());
        assert!(check_record(&legacy, "daily_file", &flexible).is_err());
        let mut null_family = record.clone();
        null_family["control_family"] = Value::Null;
        assert!(check_record(&null_family, "daily_file", &free).is_err());
        let mut missing = record.clone();
        missing["auc"].as_object_mut().unwrap().remove("B+S+R1001+A");
        assert!(check_record(&missing, "daily_file", &free).is_err());
        let mut out_of_range = record.clone();
        out_of_range["auc"]["B"] = json!(1.5);
        assert!(check_record(&out_of_range, "daily_file", &free).is_err());
        let mut listed = record.clone();
        listed["control_seeds"] = json!([1000]);
        assert!(check_record(&listed, "daily_file", &free).is_err());
        let relabeled = RunIdentity { control: Control::Relabeled, ..free };
        let bare = record_for("daily_file", &relabeled);
        assert!(check_record(&bare, "daily_file", &relabeled).is_err());
        for (response, admitted) in [
            (json!([0.0, 1e-17]), true),
            (json!([0.0]), false),
            (json!([0.0, -1e-17]), false),
            (json!([0.0, "0"]), false),
            (json!(0.0), false),
        ] {
            let mut with_response = bare.clone();
            with_response["control_steady_response"] = response.clone();
            let verdict = check_record(&with_response, "daily_file", &relabeled);
            assert_eq!(verdict.is_ok(), admitted, "{response}");
        }
    }

    #[test]
    fn reproduction_holds_within_tolerance_and_fails_beyond_it() {
        let dir = std::env::temp_dir()
            .join(format!("cubic-baselines-reproduction-{}", std::process::id()));
        let (out_dir, retained) = (dir.join("out"), dir.join("retained"));
        fs::create_dir_all(&out_dir).unwrap();
        fs::create_dir_all(&retained).unwrap();
        let flags = [
            ("--input-root", "unused"),
            ("--scores", "unused"),
            ("--file-map", "unused"),
            ("--catalog", "unused"),
            ("--out-dir", out_dir.to_str().unwrap()),
            ("--stage", "summarize"),
        ];
        let mut words = vec!["staples-cubic-baselines"];
        for (flag, value) in flags {
            words.extend([flag, value]);
        }
        let args = Args::parse_from(words);
        let arm = ARMS[1];
        let ours = |baseline: f64| json!({"arm": arm, "auc": {"B": baseline, "B+A": 0.81}});
        let cell = |value: f64| json!({"roc_auc": value});
        let theirs = json!({"arm": arm, "baseline": cell(0.8), "augmented": cell(0.81)});
        let point = out_dir.join(format!("point-{arm}.json"));
        write_atomic(&point, &ours(0.8)).unwrap();
        let fold = json!({"payload": {"arms": [null, {"folds": [theirs.clone()]}]}});
        write_atomic(&retained.join("cv-seed-42.json"), &fold).unwrap();
        for index in 0..REPRODUCED_DRAWS {
            let draw = out_dir.join(format!("bootstrap-{index:03}-{arm}.json"));
            write_atomic(&draw, &ours(0.8)).unwrap();
            let entry = json!({"payload": {"arms": [null, theirs.clone()]}});
            write_atomic(&retained.join(format!("bootstrap-{index:03}.json")), &entry).unwrap();
        }
        let report = reproduction(&args, &retained, &[arm]).unwrap();
        assert_eq!(report["comparisons"].as_array().unwrap().len(), 2 * (1 + REPRODUCED_DRAWS));
        assert_eq!(report["maximum_abs_difference"], json!(0.0));
        write_atomic(&point, &ours(0.8 + 5e-8)).unwrap();
        assert!(reproduction(&args, &retained, &[arm]).is_ok());
        write_atomic(&point, &ours(0.8 + 2e-7)).unwrap();
        assert!(reproduction(&args, &retained, &[arm]).is_err());
        write_atomic(&point, &ours(0.8)).unwrap();
        assert!(reproduction(&args, &retained, &[ARMS[0]]).is_err());
        fs::remove_file(out_dir.join(format!("bootstrap-002-{arm}.json"))).unwrap();
        assert!(reproduction(&args, &retained, &[arm]).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_stage_admits_one_identity() {
        let two = RunIdentity { control: Control::Free, controls: 2, pairs: false };
        let three = RunIdentity { controls: 3, ..two };
        let with_pairs = RunIdentity { pairs: true, ..two };
        let mut stage = None;
        let first = admit(&record_for("daily_file", &two), "daily_file", Control::Free, &mut stage);
        assert_eq!(first.unwrap(), two);
        for (record, arm) in [
            (record_for("daily_file", &three), "daily_file"),
            (record_for("daily_file", &with_pairs), "daily_file"),
            (record_for("frozen_training", &two), "daily_file"),
        ] {
            assert!(admit(&record, arm, Control::Free, &mut stage).is_err());
        }
        let other_arm = record_for("frozen_training", &two);
        assert!(admit(&other_arm, "frozen_training", Control::Free, &mut stage).is_ok());
        let mut pair_stage = None;
        let paired = record_for("daily_file", &with_pairs);
        let admitted = admit(&paired, "daily_file", Control::Free, &mut pair_stage);
        assert_eq!(admitted.unwrap(), with_pairs);
        let mut partial = record_for("daily_file", &RunIdentity { pairs: true, ..three });
        partial["auc"].as_object_mut().unwrap().remove("B+R1001+R1002");
        let mut fresh = None;
        assert!(admit(&partial, "daily_file", Control::Free, &mut fresh).is_err());
    }

    #[test]
    fn committed_records_are_admitted() {
        let root = repo_root::path!("data/output/audit/associator-cubic-baselines");
        for (directory, control, draws, pairs) in [
            ("results", Control::Free, REPLICATES, false),
            ("results-flexible", Control::Flexible, 0, false),
            ("results-flexible-pairs", Control::Flexible, 0, true),
            ("results-relabeled", Control::Relabeled, 0, false),
            ("results-twist", Control::Twist, 0, false),
        ] {
            let out_dir = root.join(directory);
            let mut point_stage = None;
            let mut bootstrap_stage = None;
            for arm in ARMS {
                let records = bootstrap_records(&out_dir, arm, REPLICATES).unwrap();
                assert_eq!(records.len(), draws, "{directory} {arm}");
                for record in &records {
                    admit(record, arm, control, &mut bootstrap_stage).unwrap();
                }
                let point = read_record(&out_dir.join(format!("point-{arm}.json"))).unwrap();
                admit(&point, arm, control, &mut point_stage).unwrap();
                let (second_order, generated) = match control {
                    Control::Relabeled => (true, relabeled_cubic_tensors(&CONTROL_SEEDS)),
                    Control::Twist => (false, alternative_twist_tensors(&CONTROL_SEEDS)),
                    Control::Free | Control::Flexible => continue,
                };
                let response: Vec<f64> =
                    serde_json::from_value(point["control_steady_response"].clone()).unwrap();
                let generated = steady_responses(&generated);
                assert_eq!(response.len(), generated.len(), "{directory} {arm}");
                for (value, expected) in response.into_iter().zip(generated) {
                    assert!((value - expected).abs() < 1e-12, "{directory} {arm}: {value}");
                    assert_eq!(value < 1e-9, second_order, "{directory} {arm}: {value}");
                    assert!(second_order || value > 1e-3, "{directory} {arm}: {value}");
                }
            }
            assert_eq!(point_stage, Some(RunIdentity { control, controls: 19, pairs }));
            if draws > 0 {
                let protocol = RunIdentity { control, controls: 3, pairs: false };
                assert_eq!(bootstrap_stage, Some(protocol));
            }
        }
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
        let one = RunIdentity { control: Control::Free, controls: 1, pairs: false };
        let stats = statistics(&json!({ "auc": auc.clone() }), &one).unwrap();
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
        close("d_ra", -0.801);
        assert!(stats["d_rr"].is_null());
        let (name, columns) = pair_model(0);
        assert_eq!(name, "B+R1000+R1001");
        assert_eq!(columns, vec![0, 1, 2, 3, 4, 5, RANDOM_START, RANDOM_START + 1]);
        for (name, value) in [
            ("B+R1001", 0.8015),
            ("B+R1001+A", 0.0),
            ("B+S+R1001", 0.0),
            ("B+S+R1001+A", 0.0),
            ("B+R1000+R1001", 0.8013),
        ] {
            auc.insert(name.to_owned(), json!(value));
        }
        let two = RunIdentity { controls: 2, pairs: true, ..one };
        let paired = statistics(&json!({ "auc": auc }), &two).unwrap();
        assert!((paired["d_rr"].as_f64().unwrap() - 0.0003).abs() < 1e-12);
        assert_eq!(paired["control_pairs"], 1);
    }

    #[test]
    fn weighted_auc_ranks_a_separable_sample() {
        let logits = [3.0, 2.0, 1.0, 0.0];
        assert_eq!(weighted_roc_auc(&logits, &[1, 1, 0, 0], &[1.0; 4]).unwrap(), 1.0);
        assert_eq!(weighted_roc_auc(&logits, &[0, 0, 1, 1], &[1.0; 4]).unwrap(), 0.0);
        assert_eq!(weighted_roc_auc(&logits, &[1, 0, 1, 0], &[1.0; 4]).unwrap(), 0.75);
    }
}
