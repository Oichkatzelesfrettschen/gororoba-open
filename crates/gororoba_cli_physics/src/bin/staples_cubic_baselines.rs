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
//!
//! `--control relabeled-enumerated --channel-class C` runs the 24 lag orders of channel class C
//! (control ids 2000 + 24 C + lag index), and `--control curvature` runs the parity curvature and
//! the second-difference energy of the window (ids 3000 and 3001), both trend-blind quadratic
//! statistics, and `--control wedge` the area spanned by consecutive increments (id 3100), which
//! also vanishes on motion along one direction. `--stage lag-table` reads the eight class
//! summaries and the curvature summary and writes the numbers the lag-order and curvature
//! predictions read.
//!
//! `--control trend-blind-window` and `--control trend-blind-slot` draw one real-coefficient
//! cubic form per seed from a linear family on the associator support: the forms that vanish on
//! every window linear in time and whose first-order term at a steady window vanishes, for the
//! six-sample window as a whole or for each slot separately, without the span of the relabeled
//! associators that keep the support. A record of these families holds the first-order response,
//! the trend response and the coefficient digest of each control, and a run stops before any
//! fit when a response exceeds FAMILY_RESPONSE_CEILING.

use anyhow::{Context, Result, ensure};
use clap::{Parser, ValueEnum};
use gororoba_cli_physics::{
    staple_associator::{STAPLE_DIM, staple_embedding},
    staple_calibration::{PreparedDataset, prepare},
    staple_controls::{
        CHANNEL_CLASS_COUNT, LAG_ORDER_COUNT, UNSAMPLED_LAG_ORDERS, channel_class_representatives,
        lag_orders, lag_parity, trend_parity,
    },
    staple_cubic_baselines::{
        BISPECTRUM_FEATURES, ControlColumn, alternative_twist_tensors,
        enumerated_relabeled_tensors, extra_columns, flexible_cubic_tensors, random_cubic_tensors,
        relabeled_cubic_tensors, tensor_columns, trend_blind_columns,
    },
    staple_logistic::{fit_irls, weighted_auc},
    staple_trend_blind::{SecondOrder, first_order_response, trend_response},
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use rayon::prelude::*;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    ops::RangeInclusive,
    path::{Path, PathBuf},
};

#[path = "staples_calibration_refits/splitting.rs"]
mod splitting;

use splitting::{draw_counts, folds, selected_rows, unit_counts};

const ORIGINAL_STRIDE: usize = 7;
const PVI_COLUMN: usize = 4;
const ASSOCIATOR_COLUMN: usize = 6;
const BISPECTRUM_START: usize = ORIGINAL_STRIDE;
const RANDOM_START: usize = BISPECTRUM_START + BISPECTRUM_FEATURES;
/// Control ids of the seeded families: the seed of each control.
const CONTROL_SEEDS: [u64; 19] = [
    1000, 1001, 1002, 1003, 1004, 1005, 1006, 1007, 1008, 1009, 1010, 1011, 1012, 1013, 1014, 1015,
    1016, 1017, 1018,
];
/// Control id of lag order i in channel class c of the enumerated family: 2000 + 24 c + i.
const ENUMERATED_BASE: u64 = 2000;
/// Control ids of the curvature family: the parity curvature and the second-difference energy.
const CURVATURE_IDS: [u64; 2] = [3000, 3001];
/// Control id of the wedge family: the area spanned by consecutive increments.
const WEDGE_IDS: [u64; 1] = [3100];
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
/// Largest first-order response and trend response a control of a trend-blind family may have.
const FAMILY_RESPONSE_CEILING: f64 = 1e-12;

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
    /// The associator under each of the 24 lag orders, the channels permuted by the
    /// representative of the class that --channel-class names.
    RelabeledEnumerated,
    /// The parity curvature and the second-difference energy of the six-sample window.
    Curvature,
    /// The area spanned by consecutive increments of the six-sample window.
    Wedge,
    /// A sampled trend-blind cubic form whose score is second order in the departure of the
    /// six-sample window from a steady field.
    TrendBlindWindow,
    /// A sampled trend-blind cubic form that vanishes with a steady staple in any two slots.
    TrendBlindSlot,
}

impl Control {
    fn label(self) -> &'static str {
        match self {
            Control::Free => "free",
            Control::Flexible => "flexible",
            Control::Relabeled => "relabeled",
            Control::Twist => "twist",
            Control::RelabeledEnumerated => "relabeled-enumerated",
            Control::Curvature => "curvature",
            Control::Wedge => "wedge",
            Control::TrendBlindWindow => "trend-blind-window",
            Control::TrendBlindSlot => "trend-blind-slot",
        }
    }

    /// The first-order condition of a trend-blind family; none for every other family.
    fn second_order(self) -> Option<SecondOrder> {
        match self {
            Control::TrendBlindWindow => Some(SecondOrder::Window),
            Control::TrendBlindSlot => Some(SecondOrder::Slot),
            _ => None,
        }
    }

    /// Counts of controls the family admits.
    fn admitted_controls(self) -> RangeInclusive<usize> {
        match self {
            Control::RelabeledEnumerated => LAG_ORDER_COUNT..=LAG_ORDER_COUNT,
            Control::Curvature => CURVATURE_IDS.len()..=CURVATURE_IDS.len(),
            Control::Wedge => WEDGE_IDS.len()..=WEDGE_IDS.len(),
            _ => 1..=CONTROL_SEEDS.len(),
        }
    }

    /// Every control id of the family; a run uses the leading `controls` of them. The
    /// channel class enters the enumerated family alone.
    fn family_ids(self, channel_class: usize) -> Vec<u64> {
        match self {
            Control::RelabeledEnumerated => {
                let first = ENUMERATED_BASE + (LAG_ORDER_COUNT * channel_class) as u64;
                (first..first + LAG_ORDER_COUNT as u64).collect()
            }
            Control::Curvature => CURVATURE_IDS.to_vec(),
            Control::Wedge => WEDGE_IDS.to_vec(),
            _ => CONTROL_SEEDS.to_vec(),
        }
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Stage {
    Point,
    Bootstrap,
    Summarize,
    /// Table of the enumerated family: per lag order and channel class, from the summaries.
    LagTable,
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
    /// Number of controls used (the first n ids of the family); default is all of them:
    /// 19 seeds 1000..=1018, the 24 lag orders of a channel class, the 2 curvatures or the wedge.
    #[arg(long)]
    controls: Option<usize>,
    /// Channel class 0..=7 of the relabeled-enumerated family, and of no other.
    #[arg(long)]
    channel_class: Option<usize>,
    /// Summary of the curvature family, read by the lag-table stage.
    #[arg(long)]
    curvature: Option<PathBuf>,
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

fn model_name(ids: &[u64], associator: bool, bispectrum: bool, random: Option<usize>) -> String {
    let mut name = "B".to_owned();
    if bispectrum {
        name.push_str("+S");
    }
    if let Some(index) = random {
        name.push_str(&format!("+R{}", ids[index]));
    }
    if associator {
        name.push_str("+A");
    }
    name
}

/// Baseline plus the controls of two consecutive ids.
fn pair_model(ids: &[u64], first: usize) -> (String, Vec<usize>) {
    let mut columns: Vec<usize> = (0..ASSOCIATOR_COLUMN).collect();
    columns.extend([RANDOM_START + first, RANDOM_START + first + 1]);
    (format!("B+R{}+R{}", ids[first], ids[first + 1]), columns)
}

fn model_list(ids: &[u64]) -> Vec<(String, Vec<usize>)> {
    let mut models = Vec::new();
    for bispectrum in [false, true] {
        for associator in [false, true] {
            models.push((
                model_name(ids, associator, bispectrum, None),
                model_columns(associator, bispectrum, None),
            ));
        }
    }
    for index in 0..ids.len() {
        for bispectrum in [false, true] {
            for associator in [false, true] {
                models.push((
                    model_name(ids, associator, bispectrum, Some(index)),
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
    ensure!(
        rms.is_finite() && rms > 0.0,
        "invalid training calibration RMS"
    );
    Ok(rms)
}

fn set_calibration(
    wide: &mut [f32],
    stride: usize,
    data: &PreparedDataset,
    arm: &str,
    rms: f64,
) -> Result<()> {
    ensure!(ARMS.contains(&arm), "unknown calibration arm {arm}");
    wide.par_chunks_mut(stride)
        .enumerate()
        .for_each(|(row, values)| {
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

fn standardize(
    wide: &[f32],
    stride: usize,
    rows: &[u32],
    columns: &[usize],
) -> Result<(Vec<f64>, Vec<f64>)> {
    ensure!(!rows.is_empty(), "empty training rows");
    let width = columns.len();
    let sum = rows
        .par_chunks(65536)
        .map(|chunk| {
            let mut result = vec![0.0; width];
            for &row in chunk {
                for (slot, &column) in result.iter_mut().zip(columns) {
                    *slot += f64::from(wide[row as usize * stride + column]);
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
                    let delta = f64::from(wide[row as usize * stride + column]) - center;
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
    let scale: Vec<f64> = squares
        .iter()
        .map(|value| (value / rows.len() as f64).sqrt())
        .collect();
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
    ensure!(
        logits.iter().all(|value| value.is_finite()),
        "nonfinite predicted logits"
    );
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
    let stride = identity.stride();
    set_calibration(wide, stride, data, arm, rms)?;
    let wide: &[f32] = wide;
    let test_labels: Vec<u8> = split
        .test_rows
        .iter()
        .map(|&row| data.labels[row as usize])
        .collect();
    let weights: Vec<f64> = split
        .test_rows
        .iter()
        .map(|&row| f64::from(split.test_counts[usize::from(data.file_index[row as usize])]))
        .collect();
    let results: Vec<Result<(String, f64, usize)>> = models
        .par_iter()
        .map(|(name, columns)| {
            let (mean, scale) = standardize(wide, stride, split.train_rows, columns)?;
            let fit = fit_irls(
                wide,
                stride,
                columns,
                split.train_rows,
                &data.labels,
                &mean,
                &scale,
                RIDGE,
            )?;
            ensure!(
                fit.converged,
                "{arm} model {name} exhausted the Newton budget"
            );
            let logits: Vec<f64> = split
                .test_rows
                .par_iter()
                .map(|&row| {
                    let offset = row as usize * stride;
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
            Ok((
                name.clone(),
                weighted_roc_auc(&logits, &test_labels, &weights)?,
                fit.iterations,
            ))
        })
        .collect();
    let mut auc = serde_json::Map::new();
    let mut iterations = serde_json::Map::new();
    for result in results {
        let (name, value, steps) = result?;
        auc.insert(name.clone(), json!(value));
        iterations.insert(name, json!(steps));
    }
    let mut record = json!({
        "arm": arm,
        "control_family": identity.control.label(),
        "control_seeds": identity.ids(),
        "training_rms": rms,
        "auc": auc,
        "newton_iterations": iterations,
    });
    if let Some(class) = identity.channel_class {
        record["channel_class"] = json!(class);
    }
    Ok(record)
}

/// Control family, channel class, control count and two-control models a record was computed
/// under. The ids of the controls follow from the family, the class and the count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RunIdentity {
    control: Control,
    channel_class: Option<usize>,
    controls: usize,
    pairs: bool,
}

impl RunIdentity {
    /// An identity the family admits: the channel class names the enumerated family alone,
    /// the control count lies in the family's range and two-control models stay with the
    /// seeded families.
    fn new(
        control: Control,
        channel_class: Option<usize>,
        controls: usize,
        pairs: bool,
    ) -> Result<Self> {
        match (control, channel_class) {
            (Control::RelabeledEnumerated, Some(class)) => ensure!(
                class < CHANNEL_CLASS_COUNT,
                "--channel-class {class} is outside 0..{CHANNEL_CLASS_COUNT}"
            ),
            (Control::RelabeledEnumerated, None) => {
                anyhow::bail!("the relabeled-enumerated family requires --channel-class")
            }
            (_, Some(_)) => anyhow::bail!("--channel-class applies to relabeled-enumerated only"),
            (_, None) => {}
        }
        ensure!(
            control.admitted_controls().contains(&controls),
            "the {} family admits {:?} controls, not {controls}",
            control.label(),
            control.admitted_controls()
        );
        ensure!(
            !pairs
                || (controls > 1
                    && !matches!(
                        control,
                        Control::RelabeledEnumerated | Control::Curvature | Control::Wedge
                    )),
            "two-control models apply to the seeded families with at least two controls"
        );
        Ok(Self {
            control,
            channel_class,
            controls,
            pairs,
        })
    }

    /// The identity a run requests: the family's full control list unless --controls cuts it.
    fn requested(args: &Args) -> Result<Self> {
        let all = args.control.admitted_controls();
        Self::new(
            args.control,
            args.channel_class,
            args.controls.unwrap_or(*all.end()),
            args.control_pairs,
        )
    }

    /// Ids of the controls, in column order.
    fn ids(&self) -> Vec<u64> {
        let mut ids = self.control.family_ids(self.channel_class.unwrap_or(0));
        ids.truncate(self.controls);
        ids
    }

    /// Columns of one row of the wide feature matrix: the fixed columns, then the controls.
    fn stride(&self) -> usize {
        RANDOM_START + self.controls
    }

    fn models(&self) -> Vec<(String, Vec<usize>)> {
        let ids = self.ids();
        let mut models = model_list(&ids);
        if self.pairs {
            models.extend((0..ids.len().saturating_sub(1)).map(|first| pair_model(&ids, first)));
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

/// Run identity a record declares through its model names: its control ids are the leading
/// ids of the family that have a B+R_id model.
fn declared_identity(
    record: &Value,
    control: Control,
    channel_class: Option<usize>,
) -> Result<RunIdentity> {
    let table = record["auc"]
        .as_object()
        .context("record holds no ROC-AUC table")?;
    let family = control.family_ids(channel_class.unwrap_or(0));
    let controls = family
        .iter()
        .take_while(|id| table.contains_key(&format!("B+R{id}")))
        .count();
    ensure!(controls > 0, "record holds no control ids");
    let pairs = controls > 1 && table.contains_key(&pair_model(&family, 0).0);
    RunIdentity::new(control, channel_class, controls, pairs)
}

/// Response of each control to a steady field. A tensor control gives T(w, s, s), normalized,
/// with s the staple of the steady field STEADY_FIELD and w a fixed vector off the steady
/// subspace: zero for a control whose score is second order in the departure from a steady
/// field. A curvature or wedge control gives its statistic on six rows of the steady field. A
/// form of a trend-blind family gives the first-order response of its family's condition.
fn steady_responses(columns: &[ControlColumn]) -> Vec<f64> {
    let steady = staple_embedding(&[STEADY_FIELD; 4])[0];
    let probe: [f64; STAPLE_DIM] = std::array::from_fn(|n| 1.0 - 0.07 * ((n * n) % 11) as f64);
    let rows = [STEADY_FIELD; 6];
    let staples = staple_embedding(&rows);
    columns
        .iter()
        .map(|column| match column {
            ControlColumn::Tensor(tensor) => tensor.normalized_score(&probe, &steady, &steady),
            ControlColumn::Form { tensor, order } => first_order_response(tensor, *order),
            ControlColumn::ParityCurvature
            | ControlColumn::SecondDifferenceEnergy
            | ControlColumn::IncrementWedge => column.scores(&rows, &staples)[0],
        })
        .collect()
}

/// Trend response and coefficient digest of each form of a trend-blind family, in column
/// order; none when a column is no such form.
fn family_fields(columns: &[ControlColumn]) -> Option<(Vec<f64>, Vec<String>)> {
    columns
        .iter()
        .map(|column| match column {
            ControlColumn::Form { tensor, .. } => {
                Some((trend_response(tensor), tensor.coefficient_sha256()))
            }
            _ => None,
        })
        .collect()
}

/// A response of a control of a trend-blind family is admitted when it is a number in
/// [0, FAMILY_RESPONSE_CEILING].
fn within_ceiling(value: f64) -> bool {
    value.is_finite() && (0.0..=FAMILY_RESPONSE_CEILING).contains(&value)
}

/// The fields a record of a trend-blind family adds, the trend response and the coefficient
/// digest of each control, and the ceiling on its first-order and trend responses.
fn check_family_fields(record: &Value, controls: usize) -> Result<()> {
    let responses = record
        .get("control_trend_response")
        .and_then(Value::as_array)
        .context("record of a trend-blind family holds no trend responses")?;
    ensure!(
        responses.len() == controls,
        "record holds {} trend responses",
        responses.len()
    );
    let steady = record
        .get("control_steady_response")
        .and_then(Value::as_array)
        .context("record of a trend-blind family holds no first-order responses")?;
    for value in responses.iter().chain(steady) {
        let value = value.as_f64().context("response is not numeric")?;
        ensure!(
            within_ceiling(value),
            "response {value:e} of a trend-blind control is outside \
             [0, {FAMILY_RESPONSE_CEILING:e}]"
        );
    }
    let digests = record
        .get("control_coefficient_sha256")
        .and_then(Value::as_array)
        .context("record of a trend-blind family holds no coefficient digests")?;
    ensure!(
        digests.len() == controls,
        "record holds {} coefficient digests",
        digests.len()
    );
    let mut distinct = BTreeSet::new();
    for digest in digests {
        let digest = digest
            .as_str()
            .context("coefficient digest is not a string")?;
        ensure!(
            digest.len() == 64
                && digest
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
            "coefficient digest {digest} is no lowercase sha256"
        );
        ensure!(
            distinct.insert(digest),
            "coefficient digest {digest} repeats within a record"
        );
    }
    Ok(())
}

/// A record is admitted when its arm, control family and listed seeds match the identity
/// and its ROC-AUC table holds exactly the identity's models, each a number in [0, 1].
fn check_record(record: &Value, arm: &str, identity: &RunIdentity) -> Result<()> {
    ensure!(record["arm"] == arm, "record holds another arm");
    let family = record_family(record)?;
    ensure!(
        family == identity.control.label(),
        "record was computed with the {family} control"
    );
    match record.get("control_seeds") {
        Some(seeds) => {
            ensure!(
                *seeds == json!(identity.ids()),
                "record lists another control id set"
            );
        }
        // The free and tied-sign records on file predate the field.
        None => ensure!(
            identity.control.second_order().is_none(),
            "record of the {family} family lists no control ids"
        ),
    }
    ensure!(
        record.get("channel_class").cloned().unwrap_or(Value::Null)
            == json!(identity.channel_class),
        "record was computed under another channel class"
    );
    let table = record["auc"]
        .as_object()
        .context("record holds no ROC-AUC table")?;
    let expected: BTreeSet<String> = identity
        .models()
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    ensure!(
        table.len() == expected.len() && table.keys().all(|name| expected.contains(name)),
        "record holds {} models where its run identity has {}",
        table.len(),
        expected.len()
    );
    for (name, value) in table {
        let auc = value
            .as_f64()
            .with_context(|| format!("model {name} has no numeric ROC-AUC"))?;
        ensure!(
            (0.0..=1.0).contains(&auc),
            "model {name} has ROC-AUC {auc} outside [0, 1]"
        );
    }
    match record.get("control_steady_response") {
        Some(response) => {
            let response = response
                .as_array()
                .context("steady response is not an array")?;
            ensure!(
                response.len() == identity.controls,
                "record holds {} steady responses for {} controls",
                response.len(),
                identity.controls
            );
            for value in response {
                let value = value.as_f64().context("steady response is not numeric")?;
                ensure!(
                    value.is_finite() && value >= 0.0,
                    "steady response {value} is no norm"
                );
            }
        }
        // The free and tied-sign records on file predate the field.
        None => ensure!(
            matches!(identity.control, Control::Free | Control::Flexible),
            "record of the {} family holds no steady response",
            identity.control.label()
        ),
    }
    if identity.control.second_order().is_some() {
        check_family_fields(record, identity.controls)?;
        check_fit_fields(record, table)?;
    }
    Ok(())
}

/// The fit fields a record of a trend-blind family adds to its ROC-AUC table: the training
/// scale is a finite non-negative number and each model holds a whole number of Newton
/// iterations.
fn check_fit_fields(record: &Value, table: &serde_json::Map<String, Value>) -> Result<()> {
    let rms = record
        .get("training_rms")
        .and_then(Value::as_f64)
        .context("record of a trend-blind family holds no numeric training scale")?;
    ensure!(
        rms.is_finite() && rms >= 0.0,
        "training scale {rms} is no finite non-negative number"
    );
    let steps = record
        .get("newton_iterations")
        .and_then(Value::as_object)
        .context("record of a trend-blind family holds no Newton iteration counts")?;
    ensure!(
        steps.len() == table.len() && table.keys().all(|name| steps.contains_key(name)),
        "record holds {} iteration counts for {} models",
        steps.len(),
        table.len()
    );
    for (name, count) in steps {
        ensure!(count.is_u64(), "model {name} has no whole iteration count");
    }
    Ok(())
}

/// Admit a record under the identity its model names declare; every record of one stage
/// shares that identity.
fn admit(
    record: &Value,
    arm: &str,
    family: (Control, Option<usize>),
    stage: &mut Option<RunIdentity>,
) -> Result<RunIdentity> {
    let identity = declared_identity(record, family.0, family.1)?;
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

/// The coefficient digests of a record equal the digests of the forms this run draws.
fn check_digests(record: &Value, digests: &[String]) -> Result<()> {
    ensure!(
        record.get("control_coefficient_sha256") == Some(&json!(digests)),
        "record was computed with other forms than this run draws"
    );
    Ok(())
}

/// A resumed run skips an existing record only when the record is admitted under the
/// run's own identity and, for a trend-blind family, holds the digests of the run's forms.
/// The scores of the record are trusted as the earlier run of the same output directory wrote
/// them, as for the free controls; no manifest binds them.
fn check_existing(
    path: &Path,
    arm: &str,
    identity: &RunIdentity,
    digests: Option<&[String]>,
) -> Result<()> {
    let record = read_record(path)?;
    check_record(&record, arm, identity)
        .and_then(|()| digests.map_or(Ok(()), |digests| check_digests(&record, digests)))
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
    statistics[name]
        .as_f64()
        .with_context(|| format!("missing statistic {name}"))
}

/// Bootstrap records of one arm: none, or exactly draws 0..expected. A partial run declares
/// its length through --end; any other set of draws holds a lost or a stray record.
fn bootstrap_records(out_dir: &Path, arm: &str, expected: usize) -> Result<Vec<Value>> {
    let path = |index: usize| out_dir.join(format!("bootstrap-{index:03}-{arm}.json"));
    let mut present = Vec::new();
    for index in 0..REPLICATES {
        let candidate = path(index);
        if candidate
            .try_exists()
            .with_context(|| format!("stat {}", candidate.display()))?
        {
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
    present
        .iter()
        .map(|&index| read_record(&path(index)))
        .collect()
}

fn auc_of(record: &Value, name: &str) -> Result<f64> {
    record["auc"][name]
        .as_f64()
        .with_context(|| format!("missing model {name}"))
}

/// Statistics of one admitted record over the control seeds of its identity.
fn statistics(record: &Value, identity: &RunIdentity) -> Result<Value> {
    let base = auc_of(record, "B")?;
    let delta_a = auc_of(record, "B+A")? - base;
    let delta_s = auc_of(record, "B+S")? - base;
    let delta_sa = auc_of(record, "B+S+A")? - auc_of(record, "B+S")?;
    let seeds = identity.ids();
    ensure!(!seeds.is_empty(), "record holds no control ids");
    let mut random = Vec::new();
    let mut primary = Vec::new();
    let mut head_to_head = Vec::new();
    let mut over_random = Vec::new();
    let mut over_bispectrum = Vec::new();
    for seed in &seeds {
        let key = format!("B+R{seed}");
        random.push(auc_of(record, &key)? - base);
        over_bispectrum.push(auc_of(record, &format!("B+S+R{seed}"))? - auc_of(record, "B+S")?);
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
    let delta_rr = if pairs.is_empty() {
        Value::Null
    } else {
        json!(mean(&pairs))
    };
    let steady_maximum = match record
        .get("control_steady_response")
        .and_then(Value::as_array)
    {
        Some(values) => json!(
            values
                .iter()
                .filter_map(Value::as_f64)
                .fold(0.0_f64, f64::max)
        ),
        None => Value::Null,
    };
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
        "control_ids": &seeds,
        "d_r_by_control": &random,
        "d_ra_by_control": &over_random,
        "d_sr_by_control": &over_bispectrum,
        "d_primary_by_control": &primary,
        "auc_b_plus_a": auc_of(record, "B+A")?,
        "max_steady_response": steady_maximum,
    }))
}

/// Bootstrap contrasts of each control of one arm, from the per-draw statistics: the interval
/// of its gain over B (d_r), of the associator beside it over B (d_ra), of its gain over B+S
/// (d_sr) and of the associator beside it over B+S (d_primary); the draws in which it gains at
/// least the associator over B; and, for each pair of controls, the draws in which the second
/// gains more than the first over B and over B+S.
fn by_control_bootstrap(draws: &[Value]) -> Result<Value> {
    let head = draws
        .first()
        .context("by-control contrasts of an empty bootstrap")?;
    let ids: Vec<u64> =
        serde_json::from_value(head["control_ids"].clone()).context("missing control ids")?;
    let names = [
        "d_r_by_control",
        "d_ra_by_control",
        "d_sr_by_control",
        "d_primary_by_control",
    ];
    let mut table: Vec<Vec<Vec<f64>>> = Vec::new();
    for name in names {
        let mut rows = Vec::with_capacity(draws.len());
        for draw in draws {
            let row: Vec<f64> = serde_json::from_value(draw[name].clone())
                .with_context(|| format!("missing statistic {name}"))?;
            ensure!(
                row.len() == ids.len(),
                "{name} holds {} of {} controls",
                row.len(),
                ids.len()
            );
            rows.push(row);
        }
        table.push(rows);
    }
    let associator = draws
        .iter()
        .map(|draw| field(draw, "d_a"))
        .collect::<Result<Vec<f64>>>()?;
    let series = |statistic: usize, control: usize| -> Vec<f64> {
        table[statistic].iter().map(|row| row[control]).collect()
    };
    let mut controls = Vec::new();
    for (control, id) in ids.iter().enumerate() {
        let gain = series(0, control);
        let at_least = gain
            .iter()
            .zip(&associator)
            .filter(|(value, d_a)| value >= d_a)
            .count();
        controls.push(json!({
            "id": id,
            "d_r": interval(gain)?,
            "d_ra": interval(series(1, control))?,
            "d_sr": interval(series(2, control))?,
            "d_primary": interval(series(3, control))?,
            "draws_d_r_at_least_d_a": at_least,
        }));
    }
    let mut pairs = Vec::new();
    for (first, first_id) in ids.iter().enumerate() {
        for (second, second_id) in ids.iter().enumerate().skip(first + 1) {
            let above = |statistic: usize| {
                table[statistic]
                    .iter()
                    .filter(|row| row[second] > row[first])
                    .count()
            };
            pairs.push(json!({
                "first": first_id,
                "second": second_id,
                "draws_second_above_first_over_b": above(0),
                "draws_second_above_first_over_bs": above(2),
            }));
        }
    }
    Ok(json!({"controls": controls, "pairs": pairs}))
}

/// The control family and channel class a run names, refused when the pair is inconsistent.
fn family_of(args: &Args) -> Result<(Control, Option<usize>)> {
    let controls = *args.control.admitted_controls().end();
    RunIdentity::new(args.control, args.channel_class, controls, false)?;
    Ok((args.control, args.channel_class))
}

/// The summary of the records under --out-dir: per arm the point statistics and the bootstrap
/// intervals, the minimum over arms of each draw and, under --retained, the reproduction check.
fn summary_of(args: &Args) -> Result<Value> {
    ensure!(
        args.start == 0,
        "the summary reads draws 0..end; --end declares a partial run"
    );
    let arms = arms_requested(args)?;
    let mut summary = serde_json::Map::new();
    summary.insert("control_family".to_owned(), json!(args.control.label()));
    summary.insert("channel_class".to_owned(), json!(args.channel_class));
    let family = family_of(args)?;
    let mut per_draw: Vec<(usize, Vec<Value>)> = Vec::new();
    let mut point_stage = None;
    let mut bootstrap_stage = None;
    for arm in &arms {
        let records = bootstrap_records(&args.out_dir, arm, args.end)?;
        let mut draws = Vec::with_capacity(records.len());
        for (index, record) in records.iter().enumerate() {
            let identity = admit(record, arm, family, &mut bootstrap_stage)
                .with_context(|| format!("{arm} bootstrap draw {index}"))?;
            ensure!(
                !identity.pairs,
                "{arm} bootstrap draw {index} holds two-control models"
            );
            draws.push(statistics(record, &identity)?);
        }
        let key =
            |name: &str| -> Result<Vec<f64>> { draws.iter().map(|d| field(d, name)).collect() };
        let point_path = args.out_dir.join(format!("point-{arm}.json"));
        let point = if point_path
            .try_exists()
            .with_context(|| format!("stat {}", point_path.display()))?
        {
            let record = read_record(&point_path)?;
            let identity = admit(&record, arm, family, &mut point_stage)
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
                        "by_control": by_control_bootstrap(&draws)?,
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
                        .try_fold(f64::INFINITY, |low, value| {
                            Ok::<f64, anyhow::Error>(low.min(value?))
                        })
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
        summary.insert(
            "reproduction".to_owned(),
            reproduction(args, retained, &arms)?,
        );
    }
    Ok(Value::Object(summary))
}

fn summarize(args: &Args) -> Result<()> {
    write_atomic(&args.out_dir.join("summary.json"), &summary_of(args)?)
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
                read(
                    args.out_dir
                        .join(format!("bootstrap-{index:03}-{arm}.json")),
                )?,
                read(retained.join(format!("bootstrap-{index:03}.json")))?["payload"]["arms"][slot]
                    .clone(),
            ));
        }
        for (stage, ours, theirs) in pairs {
            ensure!(
                ours["arm"] == *arm,
                "{stage} record of {arm} holds another arm"
            );
            ensure!(
                theirs["arm"] == *arm,
                "retained {stage} entry {slot} is not arm {arm}"
            );
            for (model, field) in [("B", "baseline"), ("B+A", "augmented")] {
                let expected = theirs[field]["roc_auc"]
                    .as_f64()
                    .with_context(|| format!("retained {stage} {arm} {field} roc_auc"))?;
                let difference = (auc_of(&ours, model)? - expected).abs();
                worst = worst.max(difference);
                rows.push(
                    json!({"arm":arm,"stage":stage,"model":model,"abs_difference":difference}),
                );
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
    Ok(
        json!({"maximum_abs_difference": worst, "tolerance": REPRODUCTION_TOLERANCE, "comparisons": rows}),
    )
}

/// The columns of a run's controls, in id order.
fn control_columns(identity: &RunIdentity) -> Result<Vec<ControlColumn>> {
    let ids = identity.ids();
    Ok(match identity.control {
        Control::Free => tensor_columns(random_cubic_tensors(&ids)),
        Control::Flexible => tensor_columns(flexible_cubic_tensors(&ids)?),
        Control::Relabeled => tensor_columns(relabeled_cubic_tensors(&ids)),
        Control::Twist => tensor_columns(alternative_twist_tensors(&ids)),
        Control::RelabeledEnumerated => tensor_columns(enumerated_relabeled_tensors(
            identity
                .channel_class
                .context("the enumerated family names a channel class")?,
        )?),
        Control::Curvature => {
            vec![
                ControlColumn::ParityCurvature,
                ControlColumn::SecondDifferenceEnergy,
            ]
        }
        Control::Wedge => vec![ControlColumn::IncrementWedge],
        Control::TrendBlindWindow => trend_blind_columns(SecondOrder::Window, &ids)?,
        Control::TrendBlindSlot => trend_blind_columns(SecondOrder::Slot, &ids)?,
    })
}

/// Strings of the lag blocks of an order: 0123 is the identity.
fn order_string(order: &[usize; 4]) -> String {
    order.iter().map(|block| block.to_string()).collect()
}

fn median(values: &[f64]) -> Result<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    linear_percentile(&sorted, 0.5)
}

/// Pairs (order above, order below, class) with the first value larger, and the count of
/// all pairs. `above` and `below` hold one vector of per-class values for each order.
fn count_ordered_pairs(above: &[Vec<f64>], below: &[Vec<f64>]) -> (usize, usize) {
    let (mut held, mut total) = (0, 0);
    for high in above {
        for low in below {
            for (first, second) in high.iter().zip(low) {
                total += 1;
                held += usize::from(first > second);
            }
        }
    }
    (held, total)
}

/// Ranks 1..=n with tied values sharing the mean of their ranks.
fn average_ranks(values: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|&left, &right| values[left].total_cmp(&values[right]));
    let mut ranks = vec![0.0; values.len()];
    let mut start = 0;
    while start < order.len() {
        let mut end = start;
        while end + 1 < order.len() && values[order[end + 1]] == values[order[start]] {
            end += 1;
        }
        let rank = (start + end) as f64 / 2.0 + 1.0;
        for &index in &order[start..=end] {
            ranks[index] = rank;
        }
        start = end + 1;
    }
    ranks
}

/// Pearson correlation of the average ranks.
fn spearman(first: &[f64], second: &[f64]) -> Result<f64> {
    ensure!(
        first.len() == second.len() && first.len() >= 2,
        "Spearman correlation needs two samples of one length of at least 2"
    );
    ensure!(
        first.iter().chain(second).all(|value| value.is_finite()),
        "Spearman correlation of a non-finite sample"
    );
    let (left, right) = (average_ranks(first), average_ranks(second));
    let count = left.len() as f64;
    let (left_mean, right_mean) = (
        left.iter().sum::<f64>() / count,
        right.iter().sum::<f64>() / count,
    );
    let (mut cross, mut left_square, mut right_square) = (0.0, 0.0, 0.0);
    for (a, b) in left.iter().zip(&right) {
        cross += (a - left_mean) * (b - right_mean);
        left_square += (a - left_mean).powi(2);
        right_square += (b - right_mean).powi(2);
    }
    ensure!(
        left_square > 0.0 && right_square > 0.0,
        "Spearman correlation of a constant sample"
    );
    Ok(cross / (left_square * right_square).sqrt())
}

/// A summary written by the summarize stage for the named family and channel class.
fn read_summary(path: &Path, family: &str, channel_class: Option<usize>) -> Result<Value> {
    let summary = read_record(path)?;
    ensure!(
        summary["control_family"] == family,
        "{} is not a {family} summary",
        path.display()
    );
    ensure!(
        summary["channel_class"] == json!(channel_class),
        "{} was computed under another channel class than {channel_class:?}",
        path.display()
    );
    Ok(summary)
}

fn point_field<'a>(summary: &'a Value, arm: &str, field: &str) -> Result<&'a Value> {
    let point = &summary[arm]["point"];
    ensure!(
        !point.is_null(),
        "summary holds no point statistics for {arm}"
    );
    point
        .get(field)
        .with_context(|| format!("point statistics of {arm} hold no {field}"))
}

fn point_number(summary: &Value, arm: &str, field: &str) -> Result<f64> {
    point_field(summary, arm, field)?
        .as_f64()
        .with_context(|| format!("{arm} point statistic {field} is no number"))
}

fn point_numbers(summary: &Value, arm: &str, field: &str, count: usize) -> Result<Vec<f64>> {
    let values = point_field(summary, arm, field)?
        .as_array()
        .with_context(|| format!("{arm} point statistic {field} is no array"))?;
    ensure!(
        values.len() == count,
        "{arm} {field} holds {} values where {count} are due",
        values.len()
    );
    values
        .iter()
        .map(|value| {
            value
                .as_f64()
                .with_context(|| format!("{arm} {field} holds a non-number"))
        })
        .collect()
}

/// The numbers the lag-order and curvature predictions read, per arm, from the eight
/// summaries of the enumerated family (indexed by channel class) and the optional summary of
/// the curvature family. The table states values and counts; it states no verdict.
fn lag_order_table(classes: &[Value], curvature: Option<&Value>, arms: &[&str]) -> Result<Value> {
    ensure!(
        classes.len() == CHANNEL_CLASS_COUNT,
        "{} class summaries given",
        classes.len()
    );
    let orders = lag_orders();
    let unsampled: BTreeSet<[usize; 4]> = UNSAMPLED_LAG_ORDERS.iter().copied().collect();
    let mut by_arm = serde_json::Map::new();
    for &arm in arms {
        let d_a = point_number(&classes[0], arm, "d_a")?;
        let (mut d_a_low, mut d_a_high) = (d_a, d_a);
        let mut per_class = Vec::new();
        let (mut auc_b, mut auc_b_plus_a, mut steady) = (Vec::new(), Vec::new(), Vec::new());
        for (class, summary) in classes.iter().enumerate() {
            let class_d_a = point_number(summary, arm, "d_a")?;
            (d_a_low, d_a_high) = (d_a_low.min(class_d_a), d_a_high.max(class_d_a));
            let expected = Control::RelabeledEnumerated.family_ids(class);
            ensure!(
                *point_field(summary, arm, "control_ids")? == json!(expected),
                "{arm} class {class} summary lists other control ids"
            );
            per_class.push(point_numbers(
                summary,
                arm,
                "d_r_by_control",
                LAG_ORDER_COUNT,
            )?);
            auc_b.push(point_number(summary, arm, "baseline_auc")?);
            auc_b_plus_a.push(point_number(summary, arm, "auc_b_plus_a")?);
            steady.push(point_number(summary, arm, "max_steady_response")?);
        }
        let d_a_spread = d_a_high - d_a_low;
        ensure!(
            d_a_spread <= REPRODUCTION_TOLERANCE,
            "{arm} class summaries differ in d_a by {d_a_spread}"
        );
        let by_order: Vec<Vec<f64>> = (0..LAG_ORDER_COUNT)
            .map(|lag| per_class.iter().map(|values| values[lag]).collect())
            .collect();
        let medians = by_order
            .iter()
            .map(|values| median(values))
            .collect::<Result<Vec<_>>>()?;
        let entries: Vec<Value> = orders
            .iter()
            .enumerate()
            .map(|(lag, order)| {
                json!({
                    "lag_index": lag,
                    "order": order_string(order),
                    "lag_parity": trend_parity(order),
                    "order_parity": lag_parity(order),
                    "unsampled": unsampled.contains(order),
                    "d_r_by_class": by_order[lag],
                    "median": medians[lag],
                })
            })
            .collect();
        let fresh: Vec<usize> = (0..LAG_ORDER_COUNT)
            .filter(|&lag| unsampled.contains(&orders[lag]))
            .collect();
        let fresh_with = |parity: i32| -> Vec<Vec<f64>> {
            fresh
                .iter()
                .filter(|&&lag| trend_parity(&orders[lag]).abs() == parity)
                .map(|&lag| by_order[lag].clone())
                .collect()
        };
        let (held, total) = count_ordered_pairs(&fresh_with(0), &fresh_with(4));
        let magnitudes: Vec<f64> = fresh
            .iter()
            .map(|&lag| f64::from(trend_parity(&orders[lag]).abs()))
            .collect();
        let fresh_medians: Vec<f64> = fresh.iter().map(|&lag| medians[lag]).collect();
        let member = by_order[0][0];
        let curvature_block = match curvature {
            None => Value::Null,
            Some(summary) => {
                ensure!(
                    *point_field(summary, arm, "control_ids")? == json!(CURVATURE_IDS),
                    "{arm} curvature summary lists other control ids"
                );
                let gain = point_numbers(summary, arm, "d_r_by_control", CURVATURE_IDS.len())?;
                let given = point_numbers(summary, arm, "d_ra_by_control", CURVATURE_IDS.len())?;
                let curvature_d_a = point_number(summary, arm, "d_a")?;
                ensure!(
                    (curvature_d_a - d_a).abs() <= REPRODUCTION_TOLERANCE,
                    "{arm} curvature summary holds another d_a than the class summaries"
                );
                json!({
                    "d_cp": gain[0],
                    "d_c2": gain[1],
                    "d_c2_minus_d_cp": gain[1] - gain[0],
                    "d_a_given_cp": given[0],
                    "d_a_given_c2": given[1],
                    "d_a": curvature_d_a,
                    "auc_b": point_number(summary, arm, "baseline_auc")?,
                    "auc_b_plus_a": point_number(summary, arm, "auc_b_plus_a")?,
                    "max_steady_response": point_number(summary, arm, "max_steady_response")?,
                })
            }
        };
        by_arm.insert(
            arm.to_owned(),
            json!({
                "d_a": d_a,
                "d_a_class_spread": d_a_spread,
                "orders": entries,
                "instrument": {
                    "auc_b_by_class": auc_b,
                    "auc_b_plus_a_by_class": auc_b_plus_a,
                    "max_steady_response_by_class": steady,
                },
                "fresh_zero_above_four": {"held": held, "of": total},
                "spearman_fresh_abs_parity_vs_median": spearman(&magnitudes, &fresh_medians)?,
                "identity_member": {
                    "order": order_string(&orders[0]),
                    "channel_class": 0,
                    "d_r": member,
                    "minus_d_a": member - d_a,
                },
                "curvature": curvature_block,
            }),
        );
    }
    let representatives: Vec<String> = channel_class_representatives()
        .iter()
        .map(order_string)
        .collect();
    Ok(json!({"channel_class_representatives": representatives, "arms": by_arm}))
}

fn lag_table(args: &Args) -> Result<()> {
    let arms = arms_requested(args)?;
    let classes = (0..CHANNEL_CLASS_COUNT)
        .map(|class| {
            let path = args
                .out_dir
                .join(format!("class-{class}"))
                .join("summary.json");
            read_summary(&path, Control::RelabeledEnumerated.label(), Some(class))
        })
        .collect::<Result<Vec<_>>>()?;
    let curvature = args
        .curvature
        .as_deref()
        .map(|path| read_summary(path, Control::Curvature.label(), None))
        .transpose()?;
    let table = lag_order_table(&classes, curvature.as_ref(), &arms)?;
    write_atomic(&args.out_dir.join("lag_order_table.json"), &table)
}

fn main() -> Result<()> {
    let args = Args::parse();
    ensure!(
        args.start < args.end && args.end <= REPLICATES,
        "bootstrap range outside the planned draws"
    );
    if matches!(args.stage, Stage::LagTable) {
        return lag_table(&args);
    }
    fs::create_dir_all(&args.out_dir)?;
    if matches!(args.stage, Stage::Summarize) {
        return summarize(&args);
    }
    let identity = RunIdentity::requested(&args)?;
    ensure!(
        !identity.pairs || matches!(args.stage, Stage::Point),
        "--control-pairs applies to the point stage"
    );
    let arms = arms_requested(&args)?;
    let data = prepare(
        &args.input_root,
        &args.scores,
        &args.file_map,
        &args.catalog,
        WARMUP,
    )
    .context("prepare the admitted E-281 dataset")?;
    eprintln!(
        "prepared {} rows, {} files",
        data.labels.len(),
        data.files.len()
    );
    let controls = control_columns(&identity)?;
    let steady_response = steady_responses(&controls);
    let family = match identity.control.second_order() {
        Some(_) => {
            Some(family_fields(&controls).context("a trend-blind family holds another column")?)
        }
        None => None,
    };
    if let Some((trend, _)) = &family {
        ensure!(
            steady_response
                .iter()
                .chain(trend)
                .all(|&value| within_ceiling(value)),
            "a control of the {} family has a response outside [0, {FAMILY_RESPONSE_CEILING:e}]: \
             first order {steady_response:?}, trend {trend:?}",
            identity.control.label()
        );
    }
    let digests = family.as_ref().map(|(_, digests)| digests.as_slice());
    let stamp = |record: &mut Value| {
        record["control_steady_response"] = json!(steady_response);
        if let Some((trend, digests)) = &family {
            record["control_trend_response"] = json!(trend);
            record["control_coefficient_sha256"] = json!(digests);
        }
    };
    let extra = extra_columns(&args.input_root, &data, &controls, WARMUP)?;
    eprintln!("extra columns built");
    let rows = data.labels.len();
    let stride = identity.stride();
    let mut wide = vec![0.0_f32; rows * stride];
    wide.par_chunks_mut(stride)
        .enumerate()
        .for_each(|(row, values)| {
            values[..ORIGINAL_STRIDE].copy_from_slice(
                &data.features[row * ORIGINAL_STRIDE..(row + 1) * ORIGINAL_STRIDE],
            );
            values[BISPECTRUM_START..RANDOM_START].copy_from_slice(
                &extra.bispectrum[row * BISPECTRUM_FEATURES..(row + 1) * BISPECTRUM_FEATURES],
            );
            values[RANDOM_START..].copy_from_slice(
                &extra.random[row * identity.controls..(row + 1) * identity.controls],
            );
        });
    drop(extra);
    let file_ids: Vec<u16> = data.files.iter().map(|file| file.id).collect();
    let primary_folds = folds(&file_ids, PARTITION_SEED);
    let test_ids = &primary_folds[0];
    let test_set: BTreeSet<u16> = test_ids.iter().copied().collect();
    let train_ids: Vec<u16> = file_ids
        .iter()
        .copied()
        .filter(|id| !test_set.contains(id))
        .collect();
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
                    check_existing(&path, arm, &identity, digests)?;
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
                stamp(&mut record);
                write_atomic(&path, &record)?;
            }
        }
        Stage::Bootstrap => {
            for index in args.start..args.end {
                let mut pending: Vec<&str> = Vec::new();
                for &arm in &arms {
                    let path = args
                        .out_dir
                        .join(format!("bootstrap-{index:03}-{arm}.json"));
                    if path.exists() {
                        check_existing(&path, arm, &identity, digests)?;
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
                    stamp(&mut record);
                    write_atomic(
                        &args
                            .out_dir
                            .join(format!("bootstrap-{index:03}-{arm}.json")),
                        &record,
                    )?;
                }
            }
        }
        Stage::Summarize | Stage::LagTable => {
            unreachable!("these stages return before data preparation")
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_list_has_four_models_per_seed_and_unique_names() {
        let models = model_list(&CONTROL_SEEDS[..3]);
        assert_eq!(models.len(), 4 + 3 * 4);
        let names: BTreeSet<&str> = models.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names.len(), models.len());
        let full = models
            .iter()
            .find(|(name, _)| name == "B+S+R1001+A")
            .unwrap();
        assert_eq!(full.1.len(), 6 + BISPECTRUM_FEATURES + 2);
        assert!(full.1.iter().all(|&column| column < RANDOM_START + 3));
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
        let auc: serde_json::Map<String, Value> = identity
            .models()
            .into_iter()
            .map(|(name, _)| (name, json!(0.8)))
            .collect();
        let mut record = json!({
            "arm": arm,
            "control_family": identity.control.label(),
            "control_seeds": identity.ids(),
            "auc": auc,
        });
        if let Some(class) = identity.channel_class {
            record["channel_class"] = json!(class);
        }
        record
    }

    #[test]
    fn bootstrap_records_admit_none_or_exactly_the_declared_draws() {
        let dir =
            std::env::temp_dir().join(format!("cubic-baselines-draws-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let free = RunIdentity {
            control: Control::Free,
            channel_class: None,
            controls: 1,
            pairs: false,
        };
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
        assert!(check_existing(&path(0), "daily_file", &free, None).is_ok());
        assert!(check_existing(&path(0), "frozen_training", &free, None).is_err());
        // A record without the digests of the run's forms is refused on resume.
        assert!(check_existing(&path(0), "daily_file", &free, Some(&["00".repeat(32)])).is_err());
        for index in 0..3 {
            fs::remove_file(path(index)).unwrap();
        }
        fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn a_record_is_admitted_only_under_its_own_identity() {
        let free = RunIdentity {
            control: Control::Free,
            channel_class: None,
            controls: 2,
            pairs: false,
        };
        let record = record_for("daily_file", &free);
        assert!(check_record(&record, "daily_file", &free).is_ok());
        assert!(check_record(&record, "frozen_training", &free).is_err());
        let flexible = RunIdentity {
            control: Control::Flexible,
            ..free
        };
        assert!(check_record(&record, "daily_file", &flexible).is_err());
        assert!(
            check_record(
                &record,
                "daily_file",
                &RunIdentity {
                    controls: 1,
                    ..free
                }
            )
            .is_err()
        );
        assert!(
            check_record(
                &record,
                "daily_file",
                &RunIdentity {
                    pairs: true,
                    ..free
                }
            )
            .is_err()
        );
        let mut legacy = record.clone();
        legacy.as_object_mut().unwrap().remove("control_family");
        legacy.as_object_mut().unwrap().remove("control_seeds");
        assert!(check_record(&legacy, "daily_file", &free).is_ok());
        assert!(check_record(&legacy, "daily_file", &flexible).is_err());
        let mut null_family = record.clone();
        null_family["control_family"] = Value::Null;
        assert!(check_record(&null_family, "daily_file", &free).is_err());
        let mut missing = record.clone();
        missing["auc"]
            .as_object_mut()
            .unwrap()
            .remove("B+S+R1001+A");
        assert!(check_record(&missing, "daily_file", &free).is_err());
        let mut out_of_range = record.clone();
        out_of_range["auc"]["B"] = json!(1.5);
        assert!(check_record(&out_of_range, "daily_file", &free).is_err());
        let mut listed = record.clone();
        listed["control_seeds"] = json!([1000]);
        assert!(check_record(&listed, "daily_file", &free).is_err());
        let relabeled = RunIdentity {
            control: Control::Relabeled,
            ..free
        };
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
        let dir = std::env::temp_dir().join(format!(
            "cubic-baselines-reproduction-{}",
            std::process::id()
        ));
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
        assert_eq!(
            report["comparisons"].as_array().unwrap().len(),
            2 * (1 + REPRODUCED_DRAWS)
        );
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
        let two = RunIdentity {
            control: Control::Free,
            channel_class: None,
            controls: 2,
            pairs: false,
        };
        let three = RunIdentity { controls: 3, ..two };
        let with_pairs = RunIdentity { pairs: true, ..two };
        let mut stage = None;
        let first = admit(
            &record_for("daily_file", &two),
            "daily_file",
            (Control::Free, None),
            &mut stage,
        );
        assert_eq!(first.unwrap(), two);
        for (record, arm) in [
            (record_for("daily_file", &three), "daily_file"),
            (record_for("daily_file", &with_pairs), "daily_file"),
            (record_for("frozen_training", &two), "daily_file"),
        ] {
            assert!(admit(&record, arm, (Control::Free, None), &mut stage).is_err());
        }
        let other_arm = record_for("frozen_training", &two);
        assert!(
            admit(
                &other_arm,
                "frozen_training",
                (Control::Free, None),
                &mut stage
            )
            .is_ok()
        );
        let mut pair_stage = None;
        let paired = record_for("daily_file", &with_pairs);
        let admitted = admit(
            &paired,
            "daily_file",
            (Control::Free, None),
            &mut pair_stage,
        );
        assert_eq!(admitted.unwrap(), with_pairs);
        let mut partial = record_for(
            "daily_file",
            &RunIdentity {
                pairs: true,
                ..three
            },
        );
        partial["auc"]
            .as_object_mut()
            .unwrap()
            .remove("B+R1001+R1002");
        let mut fresh = None;
        assert!(admit(&partial, "daily_file", (Control::Free, None), &mut fresh).is_err());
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
                    admit(record, arm, (control, None), &mut bootstrap_stage).unwrap();
                }
                let point = read_record(&out_dir.join(format!("point-{arm}.json"))).unwrap();
                admit(&point, arm, (control, None), &mut point_stage).unwrap();
                let (second_order, generated) = match control {
                    Control::Relabeled => (
                        true,
                        tensor_columns(relabeled_cubic_tensors(&CONTROL_SEEDS)),
                    ),
                    Control::Twist => (
                        false,
                        tensor_columns(alternative_twist_tensors(&CONTROL_SEEDS)),
                    ),
                    _ => continue,
                };
                let response: Vec<f64> =
                    serde_json::from_value(point["control_steady_response"].clone()).unwrap();
                let generated = steady_responses(&generated);
                assert_eq!(response.len(), generated.len(), "{directory} {arm}");
                for (value, expected) in response.into_iter().zip(generated) {
                    assert!(
                        (value - expected).abs() < 1e-12,
                        "{directory} {arm}: {value}"
                    );
                    assert_eq!(value < 1e-9, second_order, "{directory} {arm}: {value}");
                    assert!(second_order || value > 1e-3, "{directory} {arm}: {value}");
                }
            }
            assert_eq!(
                point_stage,
                Some(RunIdentity {
                    control,
                    channel_class: None,
                    controls: 19,
                    pairs
                })
            );
            if draws > 0 {
                let protocol = RunIdentity {
                    control,
                    channel_class: None,
                    controls: 3,
                    pairs: false,
                };
                assert_eq!(bootstrap_stage, Some(protocol));
            }
        }
    }

    /// The responses a record holds under field equal the ones its columns regenerate to a
    /// relative 1e-9, so a record whose responses of order 1e-15 were replaced by zeros or by
    /// other values under the ceiling fails, where an absolute tolerance near the ceiling would
    /// admit it.
    fn assert_regenerated(record: &Value, field: &str, expected: &[f64], label: &str) {
        let held: Vec<f64> = serde_json::from_value(record[field].clone()).unwrap();
        assert_eq!(held.len(), expected.len(), "{label} {field}");
        for (value, generated) in held.into_iter().zip(expected) {
            let scale = value.abs().max(generated.abs());
            assert!(
                value == *generated || (value - generated).abs() <= 1e-9 * scale,
                "{label} {field}: {value} vs {generated}"
            );
        }
    }

    #[test]
    #[should_panic(expected = "control_trend_response")]
    fn regenerated_responses_refuse_values_replaced_under_the_ceiling() {
        let record = json!({"control_trend_response": [0.0, 1.2e-15]});
        assert_regenerated(
            &record,
            "control_trend_response",
            &[1.2e-15, 3.4e-16],
            "zeroed",
        );
    }

    /// The steady responses a record holds equal the ones its columns generate, and both lie
    /// under the ceiling 1e-12 of the instrument check of the lag-order predictions.
    fn assert_steady_response(record: &Value, expected: &[f64], label: &str) {
        let response: Vec<f64> =
            serde_json::from_value(record["control_steady_response"].clone()).unwrap();
        assert_eq!(response.len(), expected.len(), "{label}");
        for (value, generated) in response.into_iter().zip(expected) {
            assert!(
                (value - generated).abs() < 1e-12,
                "{label}: {value} vs {generated}"
            );
            assert!(
                value < 1e-12 && *generated < 1e-12,
                "{label}: {value}, {generated}"
            );
        }
    }

    /// Equal JSON, each number within 1e-12.
    fn assert_same(ours: &Value, theirs: &Value, label: &str) {
        match (ours, theirs) {
            (Value::Number(a), Value::Number(b)) => {
                let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
                assert!((a - b).abs() <= 1e-12, "{label}: {a} vs {b}");
            }
            (Value::Array(a), Value::Array(b)) => {
                assert_eq!(a.len(), b.len(), "{label}");
                for (index, (x, y)) in a.iter().zip(b).enumerate() {
                    assert_same(x, y, &format!("{label}[{index}]"));
                }
            }
            (Value::Object(a), Value::Object(b)) => {
                let keys = |map: &serde_json::Map<String, Value>| -> BTreeSet<String> {
                    map.keys().cloned().collect()
                };
                assert_eq!(keys(a), keys(b), "{label}");
                for (key, x) in a {
                    assert_same(x, &b[key.as_str()], &format!("{label}.{key}"));
                }
            }
            _ => assert_eq!(ours, theirs, "{label}"),
        }
    }

    /// Each committed summary equals the summary the stage computes from the committed
    /// records beside it, and the committed lag table equals the table of those summaries.
    #[test]
    fn committed_lag_order_summaries_and_table_follow_their_records() {
        let root = repo_root::path!("data/output/audit/associator-lag-order");
        let family = |directory: &str, control: Control, channel_class: Option<usize>| {
            let mut args = parsed(&[]);
            args.out_dir = root.join(directory);
            args.stage = Stage::Summarize;
            args.control = control;
            args.channel_class = channel_class;
            let summary = summary_of(&args).unwrap();
            let committed = read_record(&args.out_dir.join("summary.json")).unwrap();
            assert_same(&summary, &committed, directory);
            summary
        };
        let classes: Vec<Value> = (0..CHANNEL_CLASS_COUNT)
            .map(|class| {
                family(
                    &format!("class-{class}"),
                    Control::RelabeledEnumerated,
                    Some(class),
                )
            })
            .collect();
        let curvature = family("curvature", Control::Curvature, None);
        family("wedge", Control::Wedge, None);
        let table = lag_order_table(&classes, Some(&curvature), &ARMS).unwrap();
        let committed = read_record(&root.join("lag_order_table.json")).unwrap();
        assert_same(&table, &committed, "lag_order_table");
    }

    /// Draw n of the curvature bootstrap agrees with draw n of the earlier free-control
    /// bootstrap on the four models the two runs share, bit for bit, and the 100 draws of an
    /// arm hold 100 distinct (B, B+A) pairs, so a swapped or duplicated draw file fails. The
    /// point records of every family share those four models with the earlier point record.
    /// A record holds no digest of its resample; the agreement is of outputs.
    #[test]
    fn committed_curvature_draws_pair_with_the_earlier_bootstrap() {
        let earlier = repo_root::path!("data/output/audit/associator-cubic-baselines/results");
        let root = repo_root::path!("data/output/audit/associator-lag-order");
        let shared = ["B", "B+A", "B+S", "B+S+A"];
        let directories: Vec<String> = (0..CHANNEL_CLASS_COUNT)
            .map(|class| format!("class-{class}"))
            .chain(["curvature".to_owned(), "wedge".to_owned()])
            .collect();
        let same = |ours: &Value, theirs: &Value, label: &str| {
            for model in shared {
                let (a, b) = (auc_of(ours, model).unwrap(), auc_of(theirs, model).unwrap());
                assert!(a.to_bits() == b.to_bits(), "{label} {model}: {a} vs {b}");
            }
        };
        for arm in ARMS {
            let name = format!("point-{arm}.json");
            let point = read_record(&earlier.join(&name)).unwrap();
            for directory in &directories {
                let ours = read_record(&root.join(directory).join(&name)).unwrap();
                same(&ours, &point, &format!("{directory} {arm} point"));
            }
            let ours = bootstrap_records(&root.join("curvature"), arm, REPLICATES).unwrap();
            let theirs = bootstrap_records(&earlier, arm, REPLICATES).unwrap();
            assert_eq!(
                (ours.len(), theirs.len()),
                (REPLICATES, REPLICATES),
                "{arm}"
            );
            let mut resamples = BTreeSet::new();
            for (index, (draw, reference)) in ours.iter().zip(&theirs).enumerate() {
                same(draw, reference, &format!("{arm} draw {index}"));
                let pair = (auc_of(draw, "B").unwrap(), auc_of(draw, "B+A").unwrap());
                resamples.insert((pair.0.to_bits(), pair.1.to_bits()));
            }
            assert_eq!(resamples.len(), REPLICATES, "{arm}");
        }
    }

    /// The counts the results file reads off the 192 point gains of each arm: every control of
    /// trend class 0 gains more than every control of class 4, the lag translations of class 0
    /// lie below its bit-exchange coset, and 47 / 44 / 48 controls gain more than the canonical
    /// assignment.
    #[test]
    fn committed_lag_table_carries_the_counts_of_the_reading() {
        let root = repo_root::path!("data/output/audit/associator-lag-order");
        let table = read_record(&root.join("lag_order_table.json")).unwrap();
        let translations = ["0123", "1032", "2301", "3210"];
        let exchanged = ["0213", "1302", "2031", "3120"];
        let lowest = |values: &[f64]| values.iter().copied().fold(f64::INFINITY, f64::min);
        let highest = |values: &[f64]| values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mut ranks = Vec::new();
        for arm in ARMS {
            let orders = table["arms"][arm]["orders"].as_array().unwrap();
            let gains = |keep: &dyn Fn(&Value) -> bool| -> Vec<f64> {
                orders
                    .iter()
                    .filter(|&entry| keep(entry))
                    .flat_map(|entry| entry["d_r_by_class"].as_array().unwrap())
                    .map(|value| value.as_f64().unwrap())
                    .collect()
            };
            let of_class = |parity: i64| {
                gains(&|entry: &Value| entry["lag_parity"].as_i64().unwrap().abs() == parity)
            };
            let of_orders = |names: &[&str]| {
                gains(&|entry: &Value| names.contains(&entry["order"].as_str().unwrap()))
            };
            let (blind, half, full) = (of_class(0), of_class(2), of_class(4));
            assert_eq!((blind.len(), half.len(), full.len()), (64, 64, 64), "{arm}");
            assert!(
                lowest(&blind) > highest(&full),
                "{arm}: classes 0 and 4 overlap"
            );
            for entry in orders {
                let order = entry["order"].as_str().unwrap();
                let named = translations.contains(&order) || exchanged.contains(&order);
                assert_eq!(
                    named,
                    entry["lag_parity"].as_i64().unwrap() == 0,
                    "{arm}: {order}"
                );
            }
            let (near, far) = (of_orders(&translations), of_orders(&exchanged));
            assert_eq!((near.len(), far.len()), (32, 32), "{arm}");
            assert!(
                highest(&near) < lowest(&far),
                "{arm}: the two cosets of class 0 overlap"
            );
            let canonical = table["arms"][arm]["identity_member"]["d_r"]
                .as_f64()
                .unwrap();
            let all = gains(&|_: &Value| true);
            assert_eq!(all.len(), 192, "{arm}");
            ranks.push(all.iter().filter(|&&gain| gain > canonical).count());
        }
        assert_eq!(ranks, [47, 44, 48]);
    }

    #[test]
    fn committed_lag_order_records_are_admitted() {
        let root = repo_root::path!("data/output/audit/associator-lag-order");
        let mut families: Vec<(String, Control, Option<usize>, usize)> = (0..CHANNEL_CLASS_COUNT)
            .map(|class| {
                (
                    format!("class-{class}"),
                    Control::RelabeledEnumerated,
                    Some(class),
                    0,
                )
            })
            .collect();
        families.push(("curvature".to_owned(), Control::Curvature, None, REPLICATES));
        families.push(("wedge".to_owned(), Control::Wedge, None, 0));
        for (directory, control, channel_class, draws) in families {
            let out_dir = root.join(&directory);
            let controls = *control.admitted_controls().end();
            let identity = RunIdentity {
                control,
                channel_class,
                controls,
                pairs: false,
            };
            let expected = steady_responses(&control_columns(&identity).unwrap());
            let mut point_stage = None;
            let mut bootstrap_stage = None;
            for arm in ARMS {
                let records = bootstrap_records(&out_dir, arm, REPLICATES).unwrap();
                assert_eq!(records.len(), draws, "{directory} {arm}");
                for (index, record) in records.iter().enumerate() {
                    admit(record, arm, (control, channel_class), &mut bootstrap_stage).unwrap();
                    let label = format!("{directory} {arm} draw {index}");
                    assert_steady_response(record, &expected, &label);
                }
                let point = read_record(&out_dir.join(format!("point-{arm}.json"))).unwrap();
                admit(&point, arm, (control, channel_class), &mut point_stage).unwrap();
                assert_steady_response(&point, &expected, &format!("{directory} {arm} point"));
            }
            assert_eq!(point_stage, Some(identity), "{directory}");
            if draws > 0 {
                assert_eq!(bootstrap_stage, Some(identity), "{directory}");
            }
        }
    }

    /// The committed records of the two trend-blind families: every record is admitted, the
    /// point stage holds the 19 forms and each draw the first three of them by coefficient
    /// digest, the digests and both response arrays regenerate from the family seeds (the
    /// responses to a relative 1e-9), the draws of an arm hold distinct
    /// output tables (the records carry no resample multiplicities), the two families hold
    /// different forms, the point record and draw n agree with the earlier free-control point
    /// record and draw n on the four shared models bit for bit, and each committed summary
    /// equals the summary of the records beside it.
    #[test]
    fn committed_trend_blind_records_are_admitted_paired_and_summarized() {
        let earlier = repo_root::path!("data/output/audit/associator-cubic-baselines/results");
        let root = repo_root::path!("data/output/audit/associator-trend-blind-families");
        let same = |ours: &Value, theirs: &Value, label: &str| {
            for model in ["B", "B+A", "B+S", "B+S+A"] {
                let (a, b) = (auc_of(ours, model).unwrap(), auc_of(theirs, model).unwrap());
                assert!(a.to_bits() == b.to_bits(), "{label} {model}: {a} vs {b}");
            }
        };
        let mut forms = Vec::new();
        let mut above = Vec::new();
        for (directory, control) in [
            ("window", Control::TrendBlindWindow),
            ("slot", Control::TrendBlindSlot),
        ] {
            let out_dir = root.join(directory);
            let mut point_stage = None;
            let mut bootstrap_stage = None;
            let mut digests: Option<Value> = None;
            // The digests regenerate from the seeds of the family, in order.
            let order = control.second_order().unwrap();
            let columns = trend_blind_columns(order, &CONTROL_SEEDS).unwrap();
            let (trend, digest_list) = family_fields(&columns).unwrap();
            let steady = steady_responses(&columns);
            let regenerated = json!(digest_list);
            assert_eq!(
                regenerated
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(Value::to_string)
                    .collect::<BTreeSet<_>>()
                    .len(),
                CONTROL_SEEDS.len()
            );
            for arm in ARMS {
                let name = format!("point-{arm}.json");
                let point = read_record(&out_dir.join(&name)).unwrap();
                admit(&point, arm, (control, None), &mut point_stage).unwrap();
                let reference = read_record(&earlier.join(&name)).unwrap();
                same(&point, &reference, &format!("{directory} {arm} point"));
                let held = point["control_coefficient_sha256"].clone();
                assert_eq!(
                    *digests.get_or_insert_with(|| held.clone()),
                    held,
                    "{directory} {arm}"
                );
                assert_eq!(held, regenerated, "{directory} {arm}");
                let label = format!("{directory} {arm} point");
                assert_regenerated(&point, "control_steady_response", &steady, &label);
                assert_regenerated(&point, "control_trend_response", &trend, &label);
                let leading = json!(held.as_array().unwrap()[..3]);
                let associator = auc_of(&point, "B+A").unwrap();
                above.push(
                    CONTROL_SEEDS
                        .iter()
                        .filter(|seed| auc_of(&point, &format!("B+R{seed}")).unwrap() > associator)
                        .count(),
                );
                let ours = bootstrap_records(&out_dir, arm, REPLICATES).unwrap();
                let theirs = bootstrap_records(&earlier, arm, REPLICATES).unwrap();
                assert_eq!(
                    (ours.len(), theirs.len()),
                    (REPLICATES, REPLICATES),
                    "{directory}"
                );
                // Output distinctness: a record carries no resample multiplicities, so the check
                // requires distinct AUC tables; equal resamples give equal tables and fail it,
                // while distinct tables leave the resamples themselves unverified.
                let scores: BTreeSet<String> =
                    ours.iter().map(|draw| draw["auc"].to_string()).collect();
                assert_eq!(
                    scores.len(),
                    REPLICATES,
                    "{directory} {arm} draw outputs repeat"
                );
                for (index, (draw, reference)) in ours.iter().zip(&theirs).enumerate() {
                    let label = format!("{directory} {arm} draw {index}");
                    admit(draw, arm, (control, None), &mut bootstrap_stage).unwrap();
                    same(draw, reference, &label);
                    assert_eq!(draw["control_coefficient_sha256"], leading, "{label}");
                    assert_regenerated(draw, "control_steady_response", &steady[..3], &label);
                    assert_regenerated(draw, "control_trend_response", &trend[..3], &label);
                }
            }
            let identity = |controls| {
                Some(RunIdentity {
                    control,
                    channel_class: None,
                    controls,
                    pairs: false,
                })
            };
            assert_eq!(point_stage, identity(CONTROL_SEEDS.len()), "{directory}");
            assert_eq!(bootstrap_stage, identity(3), "{directory}");
            let mut args = parsed(&[]);
            args.out_dir = out_dir.clone();
            args.stage = Stage::Summarize;
            args.control = control;
            let committed = read_record(&out_dir.join("summary.json")).unwrap();
            assert_same(&summary_of(&args).unwrap(), &committed, directory);
            forms.push(digests.unwrap());
        }
        assert_ne!(forms[0], forms[1]);
        // Members that gain more than the canonical associator, of 19, per arm: none of the
        // window family and one of the slot family.
        assert_eq!(above, [0, 0, 0, 1, 1, 1]);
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
        let one = RunIdentity {
            control: Control::Free,
            channel_class: None,
            controls: 1,
            pairs: false,
        };
        let stats = statistics(&json!({ "auc": auc.clone() }), &one).unwrap();
        let close = |field: &str, expected: f64| {
            assert!(
                (stats[field].as_f64().unwrap() - expected).abs() < 1e-12,
                "{field}"
            );
        };
        close("d_a", 0.002);
        close("d_s", 0.03);
        close("d_sa", 0.0005);
        close("d_r", 0.001);
        close("d_r_over_d_a", 0.5);
        close("d_primary", 0.0006);
        close("a_minus_r", 0.001);
        close("d_ra", -0.801);
        let by_control = |field: &str, expected: f64| {
            let values = stats[field].as_array().unwrap();
            assert_eq!(values.len(), 1, "{field}");
            assert!(
                (values[0].as_f64().unwrap() - expected).abs() < 1e-12,
                "{field}"
            );
        };
        by_control("d_r_by_control", 0.001);
        by_control("d_ra_by_control", -0.801);
        by_control("d_sr_by_control", 0.001);
        by_control("d_primary_by_control", 0.0006);
        assert!(stats["d_rr"].is_null());
        let (name, columns) = pair_model(&CONTROL_SEEDS, 0);
        assert_eq!(name, "B+R1000+R1001");
        assert_eq!(
            columns,
            vec![0, 1, 2, 3, 4, 5, RANDOM_START, RANDOM_START + 1]
        );
        for (name, value) in [
            ("B+R1001", 0.8015),
            ("B+R1001+A", 0.0),
            ("B+S+R1001", 0.0),
            ("B+S+R1001+A", 0.0),
            ("B+R1000+R1001", 0.8013),
        ] {
            auc.insert(name.to_owned(), json!(value));
        }
        let two = RunIdentity {
            controls: 2,
            pairs: true,
            ..one
        };
        let paired = statistics(&json!({ "auc": auc }), &two).unwrap();
        assert!((paired["d_rr"].as_f64().unwrap() - 0.0003).abs() < 1e-12);
        assert_eq!(paired["control_pairs"], 1);
    }

    #[test]
    fn by_control_bootstrap_reads_each_control_and_each_pair() {
        let draw = |d_r: [f64; 2], d_ra: [f64; 2], d_sr: [f64; 2], d_primary: [f64; 2]| {
            json!({
                "control_ids": [7, 9],
                "d_a": 0.5,
                "d_r_by_control": d_r,
                "d_ra_by_control": d_ra,
                "d_sr_by_control": d_sr,
                "d_primary_by_control": d_primary,
            })
        };
        let draws = vec![
            draw([0.4, 0.9], [0.1, 0.0], [0.3, 0.2], [0.05, 0.01]),
            draw([0.5, 0.8], [0.2, 0.1], [0.1, 0.2], [0.06, 0.02]),
            draw([0.6, 0.7], [0.3, 0.2], [0.2, 0.4], [0.07, 0.03]),
        ];
        let report = by_control_bootstrap(&draws).unwrap();
        let median = |control: usize, field: &str, expected: f64| {
            let value = report["controls"][control][field]["median"]
                .as_f64()
                .unwrap();
            assert!((value - expected).abs() < 1e-12, "{control} {field}");
        };
        assert_eq!(report["controls"].as_array().unwrap().len(), 2);
        assert_eq!(report["controls"][0]["id"], 7);
        assert_eq!(report["controls"][1]["id"], 9);
        median(0, "d_r", 0.5);
        median(1, "d_r", 0.8);
        median(0, "d_ra", 0.2);
        median(1, "d_sr", 0.2);
        median(1, "d_primary", 0.02);
        assert_eq!(report["controls"][0]["d_r"]["draws"], 3);
        assert_eq!(report["controls"][0]["draws_d_r_at_least_d_a"], 2);
        assert_eq!(report["controls"][1]["draws_d_r_at_least_d_a"], 3);
        let pairs = report["pairs"].as_array().unwrap();
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0]["first"], 7);
        assert_eq!(pairs[0]["second"], 9);
        assert_eq!(pairs[0]["draws_second_above_first_over_b"], 3);
        assert_eq!(pairs[0]["draws_second_above_first_over_bs"], 2);
        let mut short = draws.clone();
        short[1]["d_sr_by_control"] = json!([0.1]);
        assert!(by_control_bootstrap(&short).is_err());
        assert!(by_control_bootstrap(&[]).is_err());
    }

    #[test]
    fn weighted_auc_ranks_a_separable_sample() {
        let logits = [3.0, 2.0, 1.0, 0.0];
        assert_eq!(
            weighted_roc_auc(&logits, &[1, 1, 0, 0], &[1.0; 4]).unwrap(),
            1.0
        );
        assert_eq!(
            weighted_roc_auc(&logits, &[0, 0, 1, 1], &[1.0; 4]).unwrap(),
            0.0
        );
        assert_eq!(
            weighted_roc_auc(&logits, &[1, 0, 1, 0], &[1.0; 4]).unwrap(),
            0.75
        );
    }
    fn parsed(extra: &[&str]) -> Args {
        let mut words = vec![
            "staples-cubic-baselines",
            "--input-root",
            "unused",
            "--scores",
            "unused",
            "--file-map",
            "unused",
            "--catalog",
            "unused",
            "--out-dir",
            "unused",
            "--stage",
            "point",
        ];
        words.extend_from_slice(extra);
        Args::parse_from(words)
    }

    #[test]
    fn families_name_their_control_ids_and_models() {
        let enumerated = Control::RelabeledEnumerated.family_ids(3);
        assert_eq!(enumerated.len(), 24);
        assert_eq!((enumerated[0], enumerated[23]), (2072, 2095));
        assert_eq!(Control::RelabeledEnumerated.family_ids(7)[23], 2191);
        assert_eq!(Control::Curvature.family_ids(0), vec![3000, 3001]);
        assert_eq!(Control::Wedge.family_ids(0), vec![3100]);
        assert_eq!(Control::Free.family_ids(5), CONTROL_SEEDS.to_vec());
        let identity = RunIdentity::new(Control::RelabeledEnumerated, Some(3), 24, false).unwrap();
        assert_eq!(identity.ids(), enumerated);
        assert_eq!(identity.stride(), RANDOM_START + 24);
        let models = identity.models();
        assert_eq!(models.len(), 4 + 24 * 4);
        let names: BTreeSet<&str> = models.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names.len(), models.len());
        assert!(names.contains("B+R2072+A") && names.contains("B+S+R2095+A"));
        let curvature = RunIdentity::new(Control::Curvature, None, 2, false).unwrap();
        let curvature_models = curvature.models();
        let curvature_names: BTreeSet<&str> = curvature_models
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        assert!(curvature_names.contains("B+R3000") && curvature_names.contains("B+S+R3001+A"));
        let seeded = RunIdentity::new(Control::Free, None, 5, false).unwrap();
        assert_eq!(seeded.stride(), RANDOM_START + 5);
        assert_eq!(seeded.ids(), &CONTROL_SEEDS[..5]);
    }

    #[test]
    fn identities_refuse_what_the_family_does_not_admit() {
        let enumerated = Control::RelabeledEnumerated;
        assert!(RunIdentity::new(enumerated, None, 24, false).is_err());
        assert!(RunIdentity::new(enumerated, Some(8), 24, false).is_err());
        assert!(RunIdentity::new(enumerated, Some(0), 23, false).is_err());
        assert!(RunIdentity::new(enumerated, Some(0), 24, true).is_err());
        assert!(RunIdentity::new(Control::Free, Some(0), 19, false).is_err());
        assert!(RunIdentity::new(Control::Free, None, 0, false).is_err());
        assert!(RunIdentity::new(Control::Free, None, 20, false).is_err());
        assert!(RunIdentity::new(Control::Free, None, 19, false).is_ok());
        assert!(RunIdentity::new(Control::Curvature, None, 1, false).is_err());
        assert!(RunIdentity::new(Control::Curvature, None, 3, false).is_err());
        assert!(RunIdentity::new(Control::Curvature, None, 2, true).is_err());
        assert!(RunIdentity::new(Control::Curvature, None, 2, false).is_ok());
        assert!(RunIdentity::new(Control::Wedge, None, 2, false).is_err());
        assert!(RunIdentity::new(Control::Wedge, None, 1, true).is_err());
        assert!(RunIdentity::new(Control::Wedge, None, 1, false).is_ok());
        assert_eq!(
            RunIdentity::requested(&parsed(&["--control", "wedge"]))
                .unwrap()
                .controls,
            1
        );
        assert!(RunIdentity::requested(&parsed(&["--control", "relabeled-enumerated"])).is_err());
        let flags = ["--control", "relabeled-enumerated", "--channel-class", "4"];
        let requested = RunIdentity::requested(&parsed(&flags)).unwrap();
        assert_eq!((requested.controls, requested.channel_class), (24, Some(4)));
        let mut cut = flags.to_vec();
        cut.extend(["--controls", "12"]);
        assert!(RunIdentity::requested(&parsed(&cut)).is_err());
        assert!(
            RunIdentity::requested(&parsed(&["--control", "twist", "--channel-class", "1"]))
                .is_err()
        );
        assert!(
            RunIdentity::requested(&parsed(&["--control", "curvature", "--controls", "1"]))
                .is_err()
        );
        assert_eq!(
            RunIdentity::requested(&parsed(&["--control", "curvature"]))
                .unwrap()
                .controls,
            2
        );
        let default = RunIdentity::requested(&parsed(&[])).unwrap();
        assert_eq!((default.controls, default.channel_class), (19, None));
    }

    #[test]
    fn a_record_of_one_channel_class_is_refused_under_another() {
        let three = RunIdentity::new(Control::RelabeledEnumerated, Some(3), 24, false).unwrap();
        let four = RunIdentity {
            channel_class: Some(4),
            ..three
        };
        let family = |class| (Control::RelabeledEnumerated, Some(class));
        let with_response = |identity: &RunIdentity| {
            let mut record = record_for("daily_file", identity);
            record["control_steady_response"] = json!(vec![0.0; 24]);
            record
        };
        let record = with_response(&three);
        assert!(check_record(&record, "daily_file", &three).is_ok());
        assert!(check_record(&record, "daily_file", &four).is_err());
        assert_eq!(
            declared_identity(&record, family(3).0, family(3).1).unwrap(),
            three
        );
        assert!(declared_identity(&record, family(4).0, family(4).1).is_err());
        let mut stage = None;
        admit(&record, "daily_file", family(3), &mut stage).unwrap();
        assert!(admit(&with_response(&four), "daily_file", family(4), &mut stage).is_err());
        assert!(admit(&record, "daily_file", family(4), &mut None).is_err());
        let mut stripped = record.clone();
        stripped.as_object_mut().unwrap().remove("channel_class");
        assert!(check_record(&stripped, "daily_file", &three).is_err());
    }

    #[test]
    fn a_curvature_record_holds_two_steady_responses() {
        let identity = RunIdentity::new(Control::Curvature, None, 2, false).unwrap();
        let mut record = record_for("daily_file", &identity);
        assert!(check_record(&record, "daily_file", &identity).is_err());
        record["control_steady_response"] = json!([0.0, 0.0]);
        assert!(check_record(&record, "daily_file", &identity).is_ok());
        record["control_steady_response"] = json!([0.0]);
        assert!(check_record(&record, "daily_file", &identity).is_err());
    }

    #[test]
    fn trend_blind_families_are_seeded_and_their_records_hold_the_family_fields() {
        for (control, name) in [
            (Control::TrendBlindWindow, "trend-blind-window"),
            (Control::TrendBlindSlot, "trend-blind-slot"),
        ] {
            assert_eq!(parsed(&["--control", name]).control, control);
            assert_eq!(control.label(), name);
            assert_eq!(control.family_ids(0), CONTROL_SEEDS.to_vec());
            assert!(RunIdentity::new(control, Some(0), 19, false).is_err());
            let identity = RunIdentity::new(control, None, 2, false).unwrap();
            let columns = control_columns(&identity).unwrap();
            let steady = steady_responses(&columns);
            let (trend, digests) = family_fields(&columns).unwrap();
            assert_eq!((steady.len(), trend.len(), digests.len()), (2, 2, 2));
            assert!(
                steady
                    .iter()
                    .chain(&trend)
                    .all(|&value| value <= FAMILY_RESPONSE_CEILING)
            );
            assert_ne!(digests[0], digests[1]);
            let mut record = record_for("daily_file", &identity);
            record["control_steady_response"] = json!(steady);
            assert!(check_record(&record, "daily_file", &identity).is_err());
            record["control_trend_response"] = json!(trend);
            assert!(check_record(&record, "daily_file", &identity).is_err());
            record["control_coefficient_sha256"] = json!(digests);
            // The fit fields are required of the family and malformed values are refused.
            assert!(check_record(&record, "daily_file", &identity).is_err());
            let names: Vec<String> = record["auc"].as_object().unwrap().keys().cloned().collect();
            record["training_rms"] = json!(1.5);
            let steps: serde_json::Map<String, Value> =
                names.iter().map(|name| (name.clone(), json!(7))).collect();
            record["newton_iterations"] = Value::Object(steps);
            assert!(check_record(&record, "daily_file", &identity).is_ok());
            let sound = record.clone();
            for (field, bad) in [
                ("training_rms", json!(-1.0)),
                ("training_rms", json!("1.5")),
                ("training_rms", Value::Null),
                ("newton_iterations", json!([7])),
                ("newton_iterations", json!({})),
            ] {
                let mut altered = sound.clone();
                altered[field] = bad;
                assert!(
                    check_record(&altered, "daily_file", &identity).is_err(),
                    "{field}"
                );
            }
            for bad in [json!(7.5), json!(-1), json!("7")] {
                let mut altered = sound.clone();
                altered["newton_iterations"][&names[0]] = bad;
                assert!(check_record(&altered, "daily_file", &identity).is_err());
            }
            let mut stray = sound.clone();
            stray["newton_iterations"]["stray"] = json!(7);
            assert!(check_record(&stray, "daily_file", &identity).is_err());
            // A record lists its control ids, and its digests are distinct.
            let mut unlisted = sound.clone();
            unlisted.as_object_mut().unwrap().remove("control_seeds");
            assert!(check_record(&unlisted, "daily_file", &identity).is_err());
            let mut repeated = sound.clone();
            repeated["control_coefficient_sha256"] = json!([digests[0], digests[0]]);
            assert!(check_record(&repeated, "daily_file", &identity).is_err());
            record["control_coefficient_sha256"] = json!([digests[0].clone()]);
            assert!(check_record(&record, "daily_file", &identity).is_err());
            record["control_coefficient_sha256"] = json!(["zz", "zz"]);
            assert!(check_record(&record, "daily_file", &identity).is_err());
            // A response above the ceiling is refused in either field, and a record of
            // other forms is refused on resume.
            record["control_coefficient_sha256"] = json!(digests);
            assert!(check_digests(&record, &digests).is_ok());
            let other = vec![digests[1].clone(), digests[0].clone()];
            assert!(check_digests(&record, &other).is_err());
            record["control_trend_response"] = json!([0.0, 1e-6]);
            assert!(check_record(&record, "daily_file", &identity).is_err());
            record["control_trend_response"] = json!(trend);
            record["control_steady_response"] = json!([1e-6, 0.0]);
            assert!(check_record(&record, "daily_file", &identity).is_err());
            record["control_steady_response"] = json!([f64::NAN, 0.0]);
            assert!(check_record(&record, "daily_file", &identity).is_err());
            record["control_steady_response"] = json!(steady);
            record["control_coefficient_sha256"] = json!(digests);
            assert!(check_record(&record, "daily_file", &identity).is_ok());
        }
        assert!(within_ceiling(0.0) && within_ceiling(FAMILY_RESPONSE_CEILING));
        assert!(!within_ceiling(f64::NAN) && !within_ceiling(-1e-300) && !within_ceiling(1e-11));
        // The two families draw different forms from one seed, and no other family holds forms.
        let digest = |control| {
            let identity = RunIdentity::new(control, None, 1, false).unwrap();
            family_fields(&control_columns(&identity).unwrap())
                .unwrap()
                .1
                .remove(0)
        };
        assert_ne!(
            digest(Control::TrendBlindWindow),
            digest(Control::TrendBlindSlot)
        );
        let free = RunIdentity::new(Control::Free, None, 1, false).unwrap();
        assert!(family_fields(&control_columns(&free).unwrap()).is_none());
        // A window member breaks the slot condition: under the slot order its response is
        // far above the ceiling, so a column filed under the wrong family is refused.
        let window = trend_blind_columns(SecondOrder::Window, &[1000]).unwrap();
        let ControlColumn::Form { tensor, .. } = &window[0] else {
            panic!("no form")
        };
        assert!(first_order_response(tensor, SecondOrder::Slot) > 1e-3);
    }

    #[test]
    fn steady_responses_cover_tensor_and_curvature_columns() {
        let enumerated = tensor_columns(enumerated_relabeled_tensors(5).unwrap());
        assert!(
            steady_responses(&enumerated)
                .iter()
                .all(|&value| value < 1e-12)
        );
        let curvature = [
            ControlColumn::ParityCurvature,
            ControlColumn::SecondDifferenceEnergy,
        ];
        assert_eq!(steady_responses(&curvature), vec![0.0, 0.0]);
        assert_eq!(
            steady_responses(&[ControlColumn::IncrementWedge]),
            vec![0.0]
        );
        let twists = tensor_columns(alternative_twist_tensors(&[1000]));
        assert!(steady_responses(&twists)[0] > 1e-3);
    }

    #[test]
    fn the_median_averages_the_middle_pair() {
        assert_eq!(
            median(&[5.0, 1.0, 4.0, 2.0, 8.0, 7.0, 3.0, 6.0]).unwrap(),
            4.5
        );
        assert!(median(&[]).is_err());
    }

    #[test]
    fn ordered_pairs_compare_each_class_of_each_order_pair() {
        let above = vec![vec![3.0, 2.0], vec![5.0, 0.0]];
        let below = vec![vec![1.0, 2.0], vec![4.0, 4.0]];
        assert_eq!(count_ordered_pairs(&above, &below), (3, 8));
    }

    #[test]
    fn spearman_gives_tied_values_the_mean_rank() {
        assert_eq!(
            average_ranks(&[3.0, 1.0, 3.0, 2.0]),
            vec![3.5, 1.0, 3.5, 2.0]
        );
        let magnitude = [0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 4.0, 4.0, 4.0];
        let median = [9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0];
        assert!((spearman(&magnitude, &median).unwrap() + 0.9486833).abs() < 1e-6);
        assert!((spearman(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.0]).unwrap() - 1.0).abs() < 1e-12);
        assert!(spearman(&[1.0, 1.0, 1.0], &[1.0, 2.0, 3.0]).is_err());
        assert!(spearman(&[1.0], &[1.0]).is_err());
        assert!(spearman(&[1.0, f64::NAN, 3.0], &[1.0, 2.0, 3.0]).is_err());
    }

    fn synthetic_point(ids: Value, d_r: Vec<f64>, d_ra: Vec<f64>) -> Value {
        json!({
            "d_a": 0.0025,
            "baseline_auc": 0.80,
            "auc_b_plus_a": 0.8025,
            "max_steady_response": 1e-17,
            "control_ids": ids,
            "d_r_by_control": d_r,
            "d_ra_by_control": d_ra,
        })
    }

    fn synthetic_class_summary(class: usize) -> Value {
        let mut summary = json!({"control_family": "relabeled-enumerated", "channel_class": class});
        for arm in ARMS {
            let d_r: Vec<f64> = lag_orders()
                .iter()
                .enumerate()
                .map(|(lag, order)| {
                    0.003 - 0.0005 * f64::from(trend_parity(order).abs()) - 1e-6 * lag as f64
                        + 1e-7 * class as f64
                })
                .collect();
            let ids = json!(Control::RelabeledEnumerated.family_ids(class));
            summary[arm] =
                json!({"point": synthetic_point(ids, d_r, Vec::new()), "bootstrap": null});
        }
        summary
    }

    fn synthetic_curvature_summary() -> Value {
        let mut summary = json!({"control_family": "curvature", "channel_class": null});
        for arm in ARMS {
            let point = synthetic_point(
                json!([3000, 3001]),
                vec![0.0031, 0.0028],
                vec![0.0004, 0.0005],
            );
            summary[arm] = json!({"point": point, "bootstrap": null});
        }
        summary
    }

    fn close(value: &Value, expected: f64) {
        let value = value.as_f64().unwrap();
        assert!((value - expected).abs() < 1e-9, "{value} vs {expected}");
    }

    fn check_table(table: &Value) {
        let representatives: Vec<&str> = table["channel_class_representatives"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap())
            .collect();
        assert_eq!(
            representatives,
            [
                "0123", "0132", "1023", "1032", "1203", "1230", "1302", "1320"
            ]
        );
        for arm in ARMS {
            let arm = &table["arms"][arm];
            let orders = arm["orders"].as_array().unwrap();
            assert_eq!(orders.len(), 24);
            assert_eq!(
                orders
                    .iter()
                    .filter(|entry| entry["unsampled"] == true)
                    .count(),
                9
            );
            let entry = &orders[4];
            assert_eq!(entry["order"], "0312");
            assert_eq!(entry["lag_parity"], -4);
            assert_eq!(entry["order_parity"], -2);
            assert_eq!(entry["unsampled"], true);
            assert_eq!(entry["d_r_by_class"].as_array().unwrap().len(), 8);
            assert_eq!(
                (
                    orders[0]["order"].as_str(),
                    orders[0]["unsampled"].as_bool()
                ),
                (Some("0123"), Some(false))
            );
            assert_eq!(arm["fresh_zero_above_four"], json!({"held": 72, "of": 72}));
            let rho = arm["spearman_fresh_abs_parity_vs_median"].as_f64().unwrap();
            assert!((rho + 0.9486833).abs() < 1e-6, "{rho}");
            close(
                &arm["identity_member"]["minus_d_a"],
                arm["identity_member"]["d_r"].as_f64().unwrap() - 0.0025,
            );
            close(&arm["curvature"]["d_c2_minus_d_cp"], -0.0003);
            close(&arm["curvature"]["d_a_given_cp"], 0.0004);
            close(&arm["d_a_class_spread"], 0.0);
        }
        close(
            &table["arms"]["daily_file"]["identity_member"]["d_r"],
            0.003,
        );
        close(
            &table["arms"]["daily_file"]["orders"][4]["median"],
            0.003 - 0.002 - 4e-6 + 3.5e-7,
        );
    }

    #[test]
    fn the_lag_table_states_the_numbers_the_predictions_read() {
        let classes: Vec<Value> = (0..CHANNEL_CLASS_COUNT)
            .map(synthetic_class_summary)
            .collect();
        let curvature = synthetic_curvature_summary();
        check_table(&lag_order_table(&classes, Some(&curvature), &ARMS).unwrap());
        let without = lag_order_table(&classes, None, &ARMS).unwrap();
        assert!(without["arms"]["daily_file"]["curvature"].is_null());
        let mut misfiled = classes.clone();
        misfiled[2]["daily_file"]["point"]["control_ids"] = json!([1]);
        assert!(lag_order_table(&misfiled, None, &ARMS).is_err());
        let mut shifted = classes.clone();
        shifted[5]["frozen_training"]["point"]["d_a"] = json!(0.0026);
        assert!(lag_order_table(&shifted, None, &ARMS).is_err());
        let mut straddling = classes.clone();
        straddling[3]["daily_file"]["point"]["d_a"] = json!(0.0025 - 9e-8);
        straddling[6]["daily_file"]["point"]["d_a"] = json!(0.0025 + 9e-8);
        assert!(lag_order_table(&straddling, None, &ARMS).is_err());
        let mut other = curvature.clone();
        other["daily_file"]["point"]["d_a"] = json!(0.0026);
        assert!(lag_order_table(&classes, Some(&other), &ARMS).is_err());
        assert!(lag_order_table(&classes[..7], None, &ARMS).is_err());
    }

    #[test]
    fn the_lag_table_stage_reads_the_class_summaries_it_is_given() {
        let dir =
            std::env::temp_dir().join(format!("cubic-baselines-lag-table-{}", std::process::id()));
        let out = dir.to_str().unwrap();
        for class in 0..CHANNEL_CLASS_COUNT {
            let path = dir.join(format!("class-{class}"));
            fs::create_dir_all(&path).unwrap();
            write_atomic(&path.join("summary.json"), &synthetic_class_summary(class)).unwrap();
        }
        let curvature = dir.join("curvature.json");
        write_atomic(&curvature, &synthetic_curvature_summary()).unwrap();
        let curvature = curvature.to_str().unwrap();
        let mut words = vec![
            "staples-cubic-baselines",
            "--input-root",
            "unused",
            "--scores",
            "unused",
            "--file-map",
            "unused",
            "--catalog",
            "unused",
            "--out-dir",
            out,
            "--stage",
            "lag-table",
            "--curvature",
            curvature,
        ];
        lag_table(&Args::parse_from(words.clone())).unwrap();
        check_table(&read_record(&dir.join("lag_order_table.json")).unwrap());
        let swapped = dir.join("class-1").join("summary.json");
        write_atomic(&swapped, &synthetic_class_summary(2)).unwrap();
        assert!(lag_table(&Args::parse_from(words.clone())).is_err());
        write_atomic(&swapped, &synthetic_class_summary(1)).unwrap();
        words.truncate(words.len() - 2);
        lag_table(&Args::parse_from(words)).unwrap();
        fs::remove_dir_all(&dir).unwrap();
    }
}
