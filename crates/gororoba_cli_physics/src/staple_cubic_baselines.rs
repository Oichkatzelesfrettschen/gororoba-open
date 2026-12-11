// SPDX-License-Identifier: MIT
//! Bispectrum and random-cubic feature columns beside the six-sample staple window.
//!
//! The staple associator at score index k consumes rows k..k+5 of a daily file. The
//! columns built here read the same six rows: a bispectrum of the four staple channels
//! (Bx, By, Bz, |B|) and the exact-support sign scrambles of the canonical sparse
//! associator tensor (a random cubic form of the associator's degree and receptive field).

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
    staple_controls::{SparseCubicTensor, pg32_lines, random_alternative_twist},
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
    seeds.iter().map(|&seed| canonical.sign_scrambled(seed)).collect()
}

/// Sign scrambles of the canonical tensor that keep the flexible law: the
/// sign of (k, j, i) is minus the sign of (i, j, k), so each form vanishes on
/// a steady field as the associator does.
pub fn flexible_cubic_tensors(seeds: &[u64]) -> Result<Vec<SparseCubicTensor>> {
    let table = CdMultTable::generate(STAPLE_DIM);
    let canonical = SparseCubicTensor::from_associator(&table);
    seeds.iter().map(|&seed| canonical.sign_scrambled_flexible(seed)).collect()
}

/// The canonical associator read through packing-admitted relabelings of the staple
/// coordinates, one per seed: sedenion associators of the same second-order response
/// to a departure from a steady field, under another assignment of lags and channels.
pub fn relabeled_cubic_tensors(seeds: &[u64]) -> Vec<SparseCubicTensor> {
    let table = CdMultTable::generate(STAPLE_DIM);
    let canonical = SparseCubicTensor::from_associator(&table);
    seeds.iter().map(|&seed| canonical.relabeled(seed)).collect()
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
    tensors: &[SparseCubicTensor],
    table: &DftTable,
) -> FileColumns {
    let windows = rows.len().saturating_sub(WINDOW - 1);
    let skip = warmup.min(windows);
    let staples = staple_embedding(rows);
    let scores: Vec<Vec<f64>> = tensors.iter().map(|tensor| tensor.scores(&staples)).collect();
    let magnitude: Vec<f64> = rows
        .iter()
        .map(|row| (row[0] * row[0] + row[1] * row[1] + row[2] * row[2]).sqrt())
        .collect();
    let retained = windows - skip;
    let mut bispectrum = Vec::with_capacity(retained * BISPECTRUM_FEATURES);
    let mut random = Vec::with_capacity(retained * tensors.len());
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
    tensors: &[SparseCubicTensor],
    warmup: usize,
) -> Result<ExtraColumns> {
    let rows_total = data.labels.len();
    let width = tensors.len();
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
    jobs.into_par_iter().try_for_each(|(file, offset, bis, rnd)| {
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
        let columns = file_columns(&rows, warmup, tensors, &table);
        for (position, &value) in columns.dbdt.iter().enumerate() {
            ensure!(
                value == data.dbdt[offset + position],
                "file {} row {position} dbdt misaligned with the prepared dataset",
                file.id
            );
        }
        ensure!(
            columns.bispectrum.iter().chain(&columns.random).all(|value| value.is_finite()),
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
        out.into_iter()
            .map(|v| f64::from(signed_log(v)))
            .collect()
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
                assert!((a[index] - b[index]).abs() < 1e-3, "channel {channel} entry {entry}");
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
        assert_eq!(relabeled[0].terms(), relabeled_cubic_tensors(&[1000])[0].terms());
        let twists = alternative_twist_tensors(&[1000, 1001]);
        assert_ne!(twists[0].terms(), twists[1].terms());
        assert_eq!(twists[1].terms(), alternative_twist_tensors(&[1001])[0].terms());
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
        let table = DftTable::default();
        let columns = file_columns(&rows, 10, &tensors, &table);
        let windows = rows.len() - 5;
        assert_eq!(columns.dbdt.len(), windows - 10);
        assert_eq!(columns.random.len(), windows - 10);
        let direct = bispectrum_window(&rows[12..12 + WINDOW], &table);
        let position = 12 - 10;
        assert_eq!(
            &columns.bispectrum[position * BISPECTRUM_FEATURES..(position + 1) * BISPECTRUM_FEATURES],
            &direct
        );
        let staples = staple_embedding(&rows);
        let expected = (tensors[0].scores(&staples)[12] + EPSILON).ln() as f32;
        assert_eq!(columns.random[position], expected);
    }
}
