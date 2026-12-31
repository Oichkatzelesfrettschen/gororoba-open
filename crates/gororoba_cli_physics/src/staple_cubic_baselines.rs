// SPDX-License-Identifier: MIT
//! Bispectrum and random-cubic feature columns beside the six-sample staple window.
//!
//! The staple associator at score index k consumes rows k..k+5 of a daily file. The
//! columns built here read the same six rows: a bispectrum of the four staple channels
//! (Bx, By, Bz, |B|) and the exact-support sign scrambles of the canonical sparse
//! associator tensor (a random cubic form of the associator's degree and receptive field).
//! The sampled families of `staple_trend_blind` give columns of real-coefficient forms on
//! the same support.

use std::{fs, path::Path};

use anyhow::{Context, Result, ensure};
use cd_kernel::mult_table::CdMultTable;
use chrono::{DateTime, Utc};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use rayon::prelude::*;

use crate::{
    staple_associator::{STAPLE_DIM, staple_embedding},
    staple_calibration::PreparedDataset,
    staple_controls::{
        CHANNEL_CLASS_COUNT, LAG_ORDER_COUNT, SparseCubicTensor, pg32_lines,
        random_alternative_twist,
    },
    staple_trend_blind::{CubicFormFamily, RealCubicTensor, SecondOrder},
};

/// Samples in one associator window (three overlapping four-lag staples).
pub const WINDOW: usize = 6;
/// Channels per sample in the staple embedding: Bx, By, Bz and |B|.
pub const CHANNELS: usize = 4;
/// Real bispectrum numbers per channel: b01, b02, Re/Im b11, Re/Im b12.
pub const BISPECTRUM_PER_CHANNEL: usize = 6;
/// Bispectrum features per window.
pub const BISPECTRUM_FEATURES: usize = CHANNELS * BISPECTRUM_PER_CHANNEL;
const EPSILON: f64 = 1e-12;

/// Cosine and sine of 2 pi f t / WINDOW for f = 0..=3 and t = 0..WINDOW.
pub struct DftTable {
    cos: [[f64; WINDOW]; 4],
    sin: [[f64; WINDOW]; 4],
}

impl Default for DftTable {
    fn default() -> Self {
        let mut cos = [[0.0; WINDOW]; 4];
        let mut sin = [[0.0; WINDOW]; 4];
        for f in 0..4 {
            for t in 0..WINDOW {
                let angle = std::f64::consts::TAU * (f * t) as f64 / WINDOW as f64;
                cos[f][t] = angle.cos();
                sin[f][t] = angle.sin();
            }
        }
        Self { cos, sin }
    }
}

type Complex = (f64, f64);

fn multiply(a: Complex, b: Complex) -> Complex {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn conjugate(a: Complex) -> Complex {
    (a.0, -a.1)
}

fn signed_log(value: f64) -> f32 {
    (value.signum() * value.abs().ln_1p()) as f32
}

/// Bispectrum features of one six-row window: per channel the numbers
/// X0 |X1|^2, X0 |X2|^2, X1 X1 conj(X2) (Re, Im) and X1 X2 conj(X3) (Re, Im),
/// each mapped by sign(v) ln(1 + |v|). `X[f]` is the six-point DFT of the channel.
pub fn bispectrum_window(window: &[[f64; 3]], table: &DftTable) -> [f32; BISPECTRUM_FEATURES] {
    debug_assert_eq!(window.len(), WINDOW);
    let mut out = [0.0_f32; BISPECTRUM_FEATURES];
    for channel in 0..CHANNELS {
        let mut series = [0.0_f64; WINDOW];
        for (t, sample) in window.iter().enumerate() {
            series[t] = if channel < 3 {
                sample[channel]
            } else {
                (sample[0] * sample[0] + sample[1] * sample[1] + sample[2] * sample[2]).sqrt()
            };
        }
        let mut spectrum = [(0.0_f64, 0.0_f64); 4];
        for (f, entry) in spectrum.iter_mut().enumerate() {
            for (t, &value) in series.iter().enumerate() {
                entry.0 += value * table.cos[f][t];
                entry.1 -= value * table.sin[f][t];
            }
        }
        let power = |c: Complex| c.0 * c.0 + c.1 * c.1;
        let b11 = multiply(multiply(spectrum[1], spectrum[1]), conjugate(spectrum[2]));
        let b12 = multiply(multiply(spectrum[1], spectrum[2]), conjugate(spectrum[3]));
        let base = channel * BISPECTRUM_PER_CHANNEL;
        out[base] = signed_log(spectrum[0].0 * power(spectrum[1]));
        out[base + 1] = signed_log(spectrum[0].0 * power(spectrum[2]));
        out[base + 2] = signed_log(b11.0);
        out[base + 3] = signed_log(b11.1);
        out[base + 4] = signed_log(b12.0);
        out[base + 5] = signed_log(b12.1);
    }
    out
}

/// Exact-support sign scrambles of the canonical sparse associator tensor, one per seed.
pub fn random_cubic_tensors(seeds: &[u64]) -> Vec<SparseCubicTensor> {
    let table = CdMultTable::generate(STAPLE_DIM);
    let canonical = SparseCubicTensor::from_associator(&table);
    seeds
        .iter()
        .map(|&seed| canonical.sign_scrambled(seed))
        .collect()
}

/// Sign scrambles of the canonical tensor that keep the flexible law: the
/// sign of (k, j, i) is minus the sign of (i, j, k), so each form vanishes on
/// a steady field as the associator does.
pub fn flexible_cubic_tensors(seeds: &[u64]) -> Result<Vec<SparseCubicTensor>> {
    let table = CdMultTable::generate(STAPLE_DIM);
    let canonical = SparseCubicTensor::from_associator(&table);
    seeds
        .iter()
        .map(|&seed| canonical.sign_scrambled_flexible(seed))
        .collect()
}

/// The canonical associator read through packing-admitted relabelings of the staple
/// coordinates, one per seed: sedenion associators of the same second-order response
/// to a departure from a steady field, under another assignment of lags and channels.
pub fn relabeled_cubic_tensors(seeds: &[u64]) -> Vec<SparseCubicTensor> {
    let table = CdMultTable::generate(STAPLE_DIM);
    let canonical = SparseCubicTensor::from_associator(&table);
    seeds
        .iter()
        .map(|&seed| canonical.relabeled(seed))
        .collect()
}

/// Associators of random basis-alternative twists, one per seed: algebras on the same
/// XOR grading, each with its own support.
pub fn alternative_twist_tensors(seeds: &[u64]) -> Vec<SparseCubicTensor> {
    let lines = pg32_lines();
    seeds
        .iter()
        .map(|&seed| {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            SparseCubicTensor::from_twist(&random_alternative_twist(&lines, &mut rng))
        })
        .collect()
}

/// The canonical associator under each of the 24 lag orders, in lag-order order, with the
/// channels permuted by the representative of one channel class.
pub fn enumerated_relabeled_tensors(class_index: usize) -> Result<Vec<SparseCubicTensor>> {
    ensure!(
        class_index < CHANNEL_CLASS_COUNT,
        "channel class {class_index} is outside 0..{CHANNEL_CLASS_COUNT}"
    );
    let table = CdMultTable::generate(STAPLE_DIM);
    let canonical = SparseCubicTensor::from_associator(&table);
    (0..LAG_ORDER_COUNT)
        .map(|lag_index| canonical.relabeled_enumerated(lag_index, class_index))
        .collect()
}

/// Parity stencil over four consecutive samples: y_t - y_{t+1} - y_{t+2} + y_{t+3}, which
/// annihilates a signal that is linear in t.
const PARITY_STENCIL: [f64; 4] = [1.0, -1.0, -1.0, 1.0];
/// Second difference over three consecutive samples.
const SECOND_DIFFERENCE_STENCIL: [f64; 3] = [1.0, -2.0, 1.0];

/// One feature column of a control family, scored on every window of a daily file.
pub enum ControlColumn {
    /// The norm of a sparse cubic form over the three staples of the window.
    Tensor(SparseCubicTensor),
    /// The norm of a real-coefficient cubic form of a sampled trend-blind family over the three
    /// staples of the window, with the first-order condition of its family.
    Form {
        /// The member of the family.
        tensor: RealCubicTensor,
        /// The first-order condition the family imposes at a steady field.
        order: SecondOrder,
    },
    /// Sum over the three staples of the window and the four channels of the squared
    /// parity stencil, divided by the mean squared staple norm.
    ParityCurvature,
    /// Sum over the four second differences of the window and the four channels of their
    /// squares, divided by the mean squared staple norm.
    SecondDifferenceEnergy,
    /// Sum over the four pairs of consecutive increments of the window of the area the pair
    /// spans in the four channels, divided by the mean squared staple norm.
    IncrementWedge,
}

impl From<SparseCubicTensor> for ControlColumn {
    fn from(tensor: SparseCubicTensor) -> Self {
        Self::Tensor(tensor)
    }
}

/// Wrap tensors as control columns, keeping their order.
pub fn tensor_columns(tensors: Vec<SparseCubicTensor>) -> Vec<ControlColumn> {
    tensors.into_iter().map(ControlColumn::Tensor).collect()
}

/// Members of the trend-blind family of one first-order condition, one per seed.
pub fn trend_blind_columns(order: SecondOrder, seeds: &[u64]) -> Result<Vec<ControlColumn>> {
    let family = CubicFormFamily::trend_blind(order)?;
    Ok(seeds
        .iter()
        .map(|&seed| ControlColumn::Form {
            tensor: family.member(seed),
            order,
        })
        .collect())
}

/// The four staple channels (Bx, By, Bz, |B|) of each row.
fn channel_rows(rows: &[[f64; 3]]) -> Vec<[f64; CHANNELS]> {
    rows.iter()
        .map(|row| {
            let magnitude = (row[0] * row[0] + row[1] * row[1] + row[2] * row[2]).sqrt();
            [row[0], row[1], row[2], magnitude]
        })
        .collect()
}

/// Squared stencil responses summed over `positions` placements starting at sample `start`
/// and over the four channels.
fn stencil_energy(
    channels: &[[f64; CHANNELS]],
    start: usize,
    stencil: &[f64],
    positions: usize,
) -> f64 {
    (0..positions)
        .map(|position| {
            (0..CHANNELS)
                .map(|channel| {
                    let response: f64 = stencil
                        .iter()
                        .enumerate()
                        .map(|(offset, weight)| {
                            weight * channels[start + position + offset][channel]
                        })
                        .sum();
                    response * response
                })
                .sum::<f64>()
        })
        .sum()
}

/// Area that the increments d_t = y_{t+1} - y_t and d_{t+1} span in the four channels, summed
/// over the four consecutive pairs of rows start..start+5. Each area is the root of the sum of
/// the squared 2 x 2 minors, which stays exact to rounding for parallel increments where the
/// Gram form |a|^2 |b|^2 - (a . b)^2 cancels.
fn increment_wedge(channels: &[[f64; CHANNELS]], start: usize) -> f64 {
    let increment = |t: usize| -> [f64; CHANNELS] {
        std::array::from_fn(|channel| channels[t + 1][channel] - channels[t][channel])
    };
    (0..4)
        .map(|pair| {
            let (first, second) = (increment(start + pair), increment(start + pair + 1));
            (0..CHANNELS)
                .flat_map(|a| ((a + 1)..CHANNELS).map(move |b| (a, b)))
                .map(|(a, b)| {
                    let minor = first[a] * second[b] - first[b] * second[a];
                    minor * minor
                })
                .sum::<f64>()
                .sqrt()
        })
        .sum()
}

/// Window statistic of each window k, aligned with `SparseCubicTensor::scores`: `statistic`
/// of the channel rows from row k, divided by the mean squared norm of the staples k, k+1, k+2.
fn window_scores(
    rows: &[[f64; 3]],
    staples: &[[f64; STAPLE_DIM]],
    statistic: impl Fn(&[[f64; CHANNELS]], usize) -> f64,
) -> Vec<f64> {
    if staples.len() < 3 {
        return Vec::new();
    }
    let channels = channel_rows(rows);
    let squared_norm = |staple: &[f64; STAPLE_DIM]| staple.iter().map(|x| x * x).sum::<f64>();
    (0..staples.len() - 2)
        .map(|k| {
            let mean = (squared_norm(&staples[k])
                + squared_norm(&staples[k + 1])
                + squared_norm(&staples[k + 2]))
                / 3.0;
            statistic(&channels, k) / (mean + 1e-30)
        })
        .collect()
}

impl ControlColumn {
    /// Score of each window k = 0..staples.len() - 2: the window reads rows k..k+5 and the
    /// staples k, k+1, k+2 that `staple_embedding(rows)` builds from them.
    pub fn scores(&self, rows: &[[f64; 3]], staples: &[[f64; STAPLE_DIM]]) -> Vec<f64> {
        match self {
            Self::Tensor(tensor) => tensor.scores(staples),
            Self::Form { tensor, .. } => tensor.scores(staples),
            Self::ParityCurvature => window_scores(rows, staples, |channels, k| {
                stencil_energy(channels, k, &PARITY_STENCIL, 3)
            }),
            Self::SecondDifferenceEnergy => window_scores(rows, staples, |channels, k| {
                stencil_energy(channels, k, &SECOND_DIFFERENCE_STENCIL, 4)
            }),
            Self::IncrementWedge => window_scores(rows, staples, increment_wedge),
        }
    }
}

fn timestamp(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .or_else(|_| DateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S%:z"))
        .map(|time| time.with_timezone(&Utc))
        .ok()
}

/// Finite field rows of a daily file under the admission rule of the prepared dataset:
/// a row needs a parsed timestamp and three finite components.
pub fn read_rows(path: &Path) -> Result<Vec<[f64; 3]>> {
    let bytes = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(bytes.as_slice());
    let mut rows = Vec::new();
    for record in reader.records() {
        let record = record?;
        let time = record.get(0).and_then(timestamp);
        let components: Option<Vec<f64>> = (1..4)
            .map(|index| record.get(index)?.parse::<f64>().ok())
            .collect();
        if let (Some(_), Some(components)) = (time, components)
            && components.iter().all(|value| value.is_finite())
        {
            rows.push([components[0], components[1], components[2]]);
        }
    }
    Ok(rows)
}

/// Feature columns of the retained rows of one file, in row order.
pub struct FileColumns {
    /// Row-major, BISPECTRUM_FEATURES per retained row.
    pub bispectrum: Vec<f32>,
    /// Row-major, one column per tensor per retained row: ln(score + 1e-12).
    pub random: Vec<f32>,
    /// dbdt of each retained row, for alignment against the prepared dataset.
    pub dbdt: Vec<f64>,
}

/// Columns for score indices skip..windows, where windows = rows - 5 and skip is the
/// warmup count clipped to the windows.
pub fn file_columns(
    rows: &[[f64; 3]],
    warmup: usize,
    columns: &[ControlColumn],
    table: &DftTable,
) -> FileColumns {
    let windows = rows.len().saturating_sub(WINDOW - 1);
    let skip = warmup.min(windows);
    let staples = staple_embedding(rows);
    let scores: Vec<Vec<f64>> = columns
        .iter()
        .map(|column| column.scores(rows, &staples))
        .collect();
    let magnitude: Vec<f64> = rows
        .iter()
        .map(|row| (row[0] * row[0] + row[1] * row[1] + row[2] * row[2]).sqrt())
        .collect();
    let retained = windows - skip;
    let mut bispectrum = Vec::with_capacity(retained * BISPECTRUM_FEATURES);
    let mut random = Vec::with_capacity(retained * columns.len());
    let mut dbdt = Vec::with_capacity(retained);
    for index in skip..windows {
        bispectrum.extend_from_slice(&bispectrum_window(&rows[index..index + WINDOW], table));
        for per_tensor in &scores {
            random.push((per_tensor[index] + EPSILON).ln() as f32);
        }
        dbdt.push((magnitude[index + 4] - magnitude[index + 3]).abs());
    }
    FileColumns {
        bispectrum,
        random,
        dbdt,
    }
}

/// Extra feature columns aligned row for row with a prepared dataset.
pub struct ExtraColumns {
    /// Row-major, BISPECTRUM_FEATURES per dataset row.
    pub bispectrum: Vec<f32>,
    /// Row-major, one column per tensor per dataset row.
    pub random: Vec<f32>,
}

/// Rebuild the six-row windows of every file of the prepared dataset and compute the
/// extra columns. Each file must retain exactly the warmup-filtered windows with every
/// score finite, and each retained row must reproduce the dataset's dbdt exactly.
pub fn extra_columns(
    input_root: &Path,
    data: &PreparedDataset,
    controls: &[ControlColumn],
    warmup: usize,
) -> Result<ExtraColumns> {
    let rows_total = data.labels.len();
    let width = controls.len();
    let retained: usize = data.files.iter().map(|file| file.retained_rows).sum();
    ensure!(
        retained == rows_total,
        "file retained rows {retained} differ from dataset rows {rows_total}"
    );
    let mut bispectrum = vec![0.0_f32; rows_total * BISPECTRUM_FEATURES];
    let mut random = vec![0.0_f32; rows_total * width];
    let mut jobs = Vec::with_capacity(data.files.len());
    let (mut bis_rest, mut rnd_rest) = (bispectrum.as_mut_slice(), random.as_mut_slice());
    let mut offset = 0;
    for file in &data.files {
        let (bis, bis_tail) = bis_rest.split_at_mut(file.retained_rows * BISPECTRUM_FEATURES);
        let (rnd, rnd_tail) = rnd_rest.split_at_mut(file.retained_rows * width);
        jobs.push((file, offset, bis, rnd));
        (bis_rest, rnd_rest) = (bis_tail, rnd_tail);
        offset += file.retained_rows;
    }
    let table = DftTable::default();
    jobs.into_par_iter()
        .try_for_each(|(file, offset, bis, rnd)| {
            let rows = read_rows(&input_root.join(&file.path))?;
            ensure!(
                rows.len() == file.finite_samples,
                "file {} finite rows {} differ from admitted {}",
                file.id,
                rows.len(),
                file.finite_samples
            );
            let windows = rows.len().saturating_sub(WINDOW - 1);
            ensure!(
                windows == file.scored_rows && windows - warmup.min(windows) == file.retained_rows,
                "file {} window count {windows} differs from scored {} and retained {}",
                file.id,
                file.scored_rows,
                file.retained_rows
            );
            let columns = file_columns(&rows, warmup, controls, &table);
            for (position, &value) in columns.dbdt.iter().enumerate() {
                ensure!(
                    value == data.dbdt[offset + position],
                    "file {} row {position} dbdt misaligned with the prepared dataset",
                    file.id
                );
            }
            ensure!(
                columns
                    .bispectrum
                    .iter()
                    .chain(&columns.random)
                    .all(|value| value.is_finite()),
                "file {} produced a nonfinite extra feature",
                file.id
            );
            bis.copy_from_slice(&columns.bispectrum);
            rnd.copy_from_slice(&columns.random);
            Ok(())
        })?;
    Ok(ExtraColumns { bispectrum, random })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(seed: u64) -> Vec<[f64; 3]> {
        let mut state = seed;
        (0..WINDOW)
            .map(|_| {
                let mut next = || {
                    state = state
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1_442_695_040_888_963_407);
                    (state >> 11) as f64 / (1_u64 << 53) as f64 * 20.0 - 10.0
                };
                [next(), next(), next()]
            })
            .collect()
    }

    /// Independent direct evaluation of the defined numbers with the naive DFT.
    fn reference(window: &[[f64; 3]]) -> Vec<f64> {
        let mut out = Vec::new();
        for channel in 0..CHANNELS {
            let x: Vec<f64> = window
                .iter()
                .map(|s| {
                    if channel < 3 {
                        s[channel]
                    } else {
                        s.iter().map(|v| v * v).sum::<f64>().sqrt()
                    }
                })
                .collect();
            let dft = |f: usize| {
                let (mut re, mut im) = (0.0, 0.0);
                for (t, v) in x.iter().enumerate() {
                    let a = -std::f64::consts::TAU * (f * t) as f64 / 6.0;
                    re += v * a.cos();
                    im += v * a.sin();
                }
                (re, im)
            };
            let (x0, x1, x2, x3) = (dft(0), dft(1), dft(2), dft(3));
            let b11 = (
                (x1.0 * x1.0 - x1.1 * x1.1) * x2.0 + 2.0 * x1.0 * x1.1 * x2.1,
                2.0 * x1.0 * x1.1 * x2.0 - (x1.0 * x1.0 - x1.1 * x1.1) * x2.1,
            );
            let p12 = (x1.0 * x2.0 - x1.1 * x2.1, x1.0 * x2.1 + x1.1 * x2.0);
            let b12 = (p12.0 * x3.0 + p12.1 * x3.1, p12.1 * x3.0 - p12.0 * x3.1);
            out.extend([
                x0.0 * (x1.0 * x1.0 + x1.1 * x1.1),
                x0.0 * (x2.0 * x2.0 + x2.1 * x2.1),
                b11.0,
                b11.1,
                b12.0,
                b12.1,
            ]);
        }
        out.into_iter().map(|v| f64::from(signed_log(v))).collect()
    }

    #[test]
    fn bispectrum_matches_naive_dft_reference() {
        let table = DftTable::default();
        let data = window(7);
        let fast = bispectrum_window(&data, &table);
        for (a, b) in fast.iter().zip(reference(&data)) {
            assert!((f64::from(*a) - b).abs() < 1e-4, "{a} vs {b}");
        }
    }

    #[test]
    fn complex_bispectrum_is_invariant_under_circular_shift() {
        let table = DftTable::default();
        let data = window(11);
        let mut shifted = data.clone();
        shifted.rotate_left(2);
        let (a, b) = (
            bispectrum_window(&data, &table),
            bispectrum_window(&shifted, &table),
        );
        for channel in 0..CHANNELS {
            for entry in 0..BISPECTRUM_PER_CHANNEL {
                let index = channel * BISPECTRUM_PER_CHANNEL + entry;
                // The mean-power terms are shift invariant too; every entry matches.
                assert!(
                    (a[index] - b[index]).abs() < 1e-3,
                    "channel {channel} entry {entry}"
                );
            }
        }
    }

    #[test]
    fn constant_window_has_no_bispectral_content() {
        let table = DftTable::default();
        let features = bispectrum_window(&[[3.0, -2.0, 5.0]; WINDOW], &table);
        assert!(features.iter().all(|v| v.abs() < 1e-3));
    }

    #[test]
    fn random_cubic_tensors_keep_canonical_support_and_differ_by_seed() {
        let tensors = random_cubic_tensors(&[1000, 1001]);
        assert_eq!(tensors[0].term_count(), 1848);
        assert!(tensors[0].terms().iter().all(|t| t.3.abs() == 2));
        assert_ne!(tensors[0].terms(), tensors[1].terms());
        let again = random_cubic_tensors(&[1000]);
        assert_eq!(tensors[0].terms(), again[0].terms());
    }

    #[test]
    fn relabeled_and_twist_controls_are_seeded_and_differ_by_seed() {
        let relabeled = relabeled_cubic_tensors(&[1000, 1001, 1002]);
        assert!(relabeled.iter().all(|tensor| tensor.term_count() == 1848));
        assert_eq!(
            relabeled[0].terms(),
            relabeled_cubic_tensors(&[1000])[0].terms()
        );
        let twists = alternative_twist_tensors(&[1000, 1001]);
        assert_ne!(twists[0].terms(), twists[1].terms());
        assert_eq!(
            twists[1].terms(),
            alternative_twist_tensors(&[1001])[0].terms()
        );
    }

    #[test]
    fn file_columns_align_with_window_indices() {
        let rows: Vec<[f64; 3]> = (0..40)
            .map(|i| {
                let t = f64::from(i);
                [3.0 + (0.3 * t).sin(), 1.0 + (0.7 * t).cos(), 0.5 + 0.01 * t]
            })
            .collect();
        let tensors = random_cubic_tensors(&[1000]);
        let controls = tensor_columns(random_cubic_tensors(&[1000]));
        let table = DftTable::default();
        let columns = file_columns(&rows, 10, &controls, &table);
        let windows = rows.len() - 5;
        assert_eq!(columns.dbdt.len(), windows - 10);
        assert_eq!(columns.random.len(), windows - 10);
        let direct = bispectrum_window(&rows[12..12 + WINDOW], &table);
        let position = 12 - 10;
        assert_eq!(
            &columns.bispectrum
                [position * BISPECTRUM_FEATURES..(position + 1) * BISPECTRUM_FEATURES],
            &direct
        );
        let staples = staple_embedding(&rows);
        let expected = (tensors[0].scores(&staples)[12] + EPSILON).ln() as f32;
        assert_eq!(columns.random[position], expected);
    }
    /// Rows of a field that moves along one direction with an amplitude linear in t, so each
    /// of Bx, By, Bz and |B| is linear in t.
    fn radial_rows(count: usize, scale: f64) -> Vec<[f64; 3]> {
        (0..count)
            .map(|t| {
                let amplitude = scale * (4.0 + t as f64);
                [0.5 * amplitude, -0.25 * amplitude, 0.75 * amplitude]
            })
            .collect()
    }

    fn statistics_of(column: &ControlColumn, rows: &[[f64; 3]]) -> Vec<f64> {
        column.scores(rows, &staple_embedding(rows))
    }

    #[test]
    fn curvature_statistics_vanish_on_windows_linear_in_every_channel() {
        let rows = radial_rows(12, 2.0);
        for column in [
            ControlColumn::ParityCurvature,
            ControlColumn::SecondDifferenceEnergy,
        ] {
            let scores = statistics_of(&column, &rows);
            assert_eq!(scores.len(), rows.len() - 5);
            assert!(
                scores.iter().all(|&score| score.abs() < 1e-20),
                "{scores:?}"
            );
        }
        let bent: Vec<[f64; 3]> = (0..12)
            .map(|t| [1.0 + 0.5 * (t * t) as f64, 2.0, -1.0 + 0.25 * t as f64])
            .collect();
        for column in [
            ControlColumn::ParityCurvature,
            ControlColumn::SecondDifferenceEnergy,
        ] {
            assert!(
                statistics_of(&column, &bent)
                    .iter()
                    .all(|&score| score > 1e-6)
            );
        }
    }

    #[test]
    fn curvature_statistics_are_invariant_under_scaling_the_rows() {
        let rows = window(5);
        let scaled: Vec<[f64; 3]> = rows
            .iter()
            .map(|row| [row[0] * 7.5, row[1] * 7.5, row[2] * 7.5])
            .collect();
        for column in [
            ControlColumn::ParityCurvature,
            ControlColumn::SecondDifferenceEnergy,
        ] {
            let (base, large) = (
                statistics_of(&column, &rows),
                statistics_of(&column, &scaled),
            );
            assert_eq!(base.len(), 1);
            assert!(
                (base[0] - large[0]).abs() <= 1e-12 * base[0],
                "{} vs {}",
                base[0],
                large[0]
            );
        }
    }

    #[test]
    fn curvature_statistics_equal_a_hand_computed_window() {
        let rows = [
            [3.0, 4.0, 0.0],
            [0.0, 0.0, 2.0],
            [2.0, 0.0, 0.0],
            [0.0, 3.0, 4.0],
            [0.0, 0.0, 5.0],
            [12.0, 0.0, 5.0],
        ];
        // The magnitudes are 5, 2, 2, 5, 5, 13. The parity stencil gives (1, 7, 2, 6),
        // (-2, -3, 3, 0), (14, -3, -4, 5) over the three placements: 90 + 22 + 246 = 358.
        // The second differences give 66 + 70 + 58 + 218 = 412. The squared staple norms are
        // 116, 116 and 446, so their mean is 226.
        let parity = statistics_of(&ControlColumn::ParityCurvature, &rows);
        let second = statistics_of(&ControlColumn::SecondDifferenceEnergy, &rows);
        assert!((parity[0] - 358.0 / 226.0).abs() < 1e-12, "{}", parity[0]);
        assert!((second[0] - 412.0 / 226.0).abs() < 1e-12, "{}", second[0]);
    }

    #[test]
    fn alternation_is_invisible_to_the_parity_stencil_and_visible_to_the_second_difference() {
        let channels: Vec<[f64; CHANNELS]> = (0..6)
            .map(|t| {
                let sign = if t % 2 == 0 { 1.0 } else { -1.0 };
                let time = f64::from(t);
                [
                    2.0 + 3.0 * time + sign,
                    -3.0 + 5.0 * time + 4.0 * sign,
                    5.0 - 2.0 * time - 6.0 * sign,
                    7.0 + 4.0 * time + 2.0 * sign,
                ]
            })
            .collect();
        assert_eq!(stencil_energy(&channels, 0, &PARITY_STENCIL, 3), 0.0);
        // A second difference of the alternation is 4 (1, 4, -6, 2) up to sign, of squared
        // norm 16 * 57, at each of the four placements.
        assert_eq!(
            stencil_energy(&channels, 0, &SECOND_DIFFERENCE_STENCIL, 4),
            4.0 * 912.0
        );
    }

    #[test]
    fn increment_wedge_vanishes_on_motion_along_one_direction() {
        let straight = radial_rows(12, 2.0);
        let accelerating: Vec<[f64; 3]> = (0..12)
            .map(|t| {
                let amplitude = 1.0 + 0.5 * (t * t) as f64;
                [0.5 * amplitude, -0.25 * amplitude, 0.75 * amplitude]
            })
            .collect();
        for rows in [&straight, &accelerating] {
            let scores = statistics_of(&ControlColumn::IncrementWedge, rows);
            assert_eq!(scores.len(), rows.len() - 5);
            assert!(
                scores.iter().all(|&score| score.abs() < 1e-12),
                "{scores:?}"
            );
        }
        let bent: Vec<[f64; 3]> = (0..12)
            .map(|t| [1.0 + 0.5 * (t * t) as f64, 2.0, -1.0 + 0.25 * t as f64])
            .collect();
        let scores = statistics_of(&ControlColumn::IncrementWedge, &bent);
        assert!(scores.iter().all(|&score| score > 1e-6), "{scores:?}");
    }

    #[test]
    fn increment_wedge_equals_a_hand_computed_window_and_scales_out() {
        let rows = [
            [3.0, 4.0, 0.0],
            [0.0, 0.0, 2.0],
            [2.0, 0.0, 0.0],
            [0.0, 3.0, 4.0],
            [0.0, 0.0, 5.0],
            [12.0, 0.0, 5.0],
        ];
        // With the magnitudes 5, 2, 2, 5, 5, 13 the increments are (-3, -4, 2, -3),
        // (2, 0, -2, 0), (-2, 3, 4, 3), (0, -3, 1, 0) and (12, 0, 0, 8). Consecutive pairs span
        // the squared areas 38 * 8 - 100 = 204, 8 * 38 - 144 = 160, 38 * 10 - 25 = 355 and
        // 10 * 208 - 0 = 2080. The mean squared staple norm is 226.
        let areas: f64 = [204.0_f64, 160.0, 355.0, 2080.0]
            .iter()
            .map(|area| area.sqrt())
            .sum();
        let expected = areas / 226.0;
        let wedge = statistics_of(&ControlColumn::IncrementWedge, &rows);
        assert_eq!(wedge.len(), 1);
        assert!(
            (wedge[0] - expected).abs() < 1e-12,
            "{} vs {expected}",
            wedge[0]
        );
        let scaled: Vec<[f64; 3]> = rows
            .iter()
            .map(|row| [row[0] * 7.5, row[1] * 7.5, row[2] * 7.5])
            .collect();
        let large = statistics_of(&ControlColumn::IncrementWedge, &scaled);
        assert!(
            (large[0] - wedge[0]).abs() <= 1e-12 * wedge[0],
            "{} vs {}",
            large[0],
            wedge[0]
        );
    }

    #[test]
    fn curvature_columns_hold_the_log_statistic_at_the_window_offset() {
        let rows: Vec<[f64; 3]> = (0..40)
            .map(|i| {
                let t = f64::from(i);
                [3.0 + (0.3 * t).sin(), 1.0 + (0.7 * t).cos(), 0.5 + 0.01 * t]
            })
            .collect();
        let controls = [
            ControlColumn::ParityCurvature,
            ControlColumn::SecondDifferenceEnergy,
        ];
        let table = DftTable::default();
        let columns = file_columns(&rows, 10, &controls, &table);
        let retained = rows.len() - 5 - 10;
        assert_eq!(columns.random.len(), retained * 2);
        let position = 12 - 10;
        for (slot, control) in controls.iter().enumerate() {
            let expected = (statistics_of(control, &rows)[12] + EPSILON).ln() as f32;
            assert_eq!(columns.random[position * 2 + slot], expected);
        }
    }

    #[test]
    fn trend_blind_columns_vanish_on_a_radial_ramp_and_read_a_bend() {
        let ramp = radial_rows(12, 2.0);
        let bent: Vec<[f64; 3]> = (0..12)
            .map(|t| [1.0 + 0.5 * (t * t) as f64, 2.0, -1.0 + 0.25 * t as f64])
            .collect();
        for order in [SecondOrder::Window, SecondOrder::Slot] {
            let columns = trend_blind_columns(order, &[1000, 1001]).unwrap();
            assert_eq!(columns.len(), 2);
            for column in &columns {
                let scores = statistics_of(column, &ramp);
                assert_eq!(scores.len(), ramp.len() - 5);
                assert!(scores.iter().all(|&score| score < 1e-12), "{scores:?}");
                assert!(
                    statistics_of(column, &bent)
                        .iter()
                        .all(|&score| score > 1e-6)
                );
            }
        }
    }

    #[test]
    fn enumerated_family_holds_one_tensor_per_lag_order() {
        let tensors = enumerated_relabeled_tensors(3).unwrap();
        assert_eq!(tensors.len(), LAG_ORDER_COUNT);
        assert!(tensors.iter().all(|tensor| tensor.term_count() == 1848));
        let first = enumerated_relabeled_tensors(0).unwrap();
        let canonical = SparseCubicTensor::from_associator(&CdMultTable::generate(STAPLE_DIM));
        assert_eq!(first[0].terms(), canonical.terms());
        assert!(enumerated_relabeled_tensors(CHANNEL_CLASS_COUNT).is_err());
    }
}
