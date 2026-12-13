// SPDX-License-Identifier: MIT
//! Shared timestamp-local geometry and exact-support cubic controls.

use anyhow::{Result, ensure};
use gororoba_cli_physics::staple_cubic_baselines::{ControlColumn, DftTable, bispectrum_window};
use gororoba_cli_physics::{
    staple_associator::staple_embedding, staple_controls::SparseCubicTensor,
};
pub(super) struct Ensemble {
    pub(super) tensors: Vec<SparseCubicTensor>,
    pub(super) table: DftTable,
}
impl Ensemble {
    pub(super) fn new() -> Result<Self> {
        let a = gororoba_cli_physics::staple_cubic_baselines::enumerated_relabeled_tensors(0)?
            .remove(0);
        let r = a.relabeled_enumerated(2, 0)?;
        Ok(Self {
            tensors: vec![a, r],
            table: DftTable::default(),
        })
    }
}
pub(super) struct Sample {
    pub(super) nanos: i64,
    pub(super) raw_index: u64,
    pub(super) vector: [f64; 3],
}

pub(super) struct Features {
    pub(super) geometry: [f32; 5],
    pub(super) pvi: [f32; 3],
    pub(super) tensors: [f32; 2],
    pub(super) extra: [f32; 26],
    pub(super) geometric_capacity: [f32; 3],
}

fn norm(vector: &[f64; 3]) -> f64 {
    vector.iter().map(|value| value * value).sum::<f64>().sqrt()
}

fn increment(left: &[f64; 3], right: &[f64; 3]) -> [f64; 3] {
    std::array::from_fn(|axis| right[axis] - left[axis])
}

fn angle(left: &[f64; 3], right: &[f64; 3]) -> f64 {
    let denominator = norm(left) * norm(right);
    if denominator == 0.0 {
        return 0.0;
    }
    (left
        .iter()
        .zip(right)
        .map(|(left, right)| left * right)
        .sum::<f64>()
        / denominator)
        .clamp(-1.0, 1.0)
        .acos()
}

pub(super) fn construct(
    history: &[Sample],
    widths: &[usize; 3],
    epsilon: f64,
    ensemble: &Ensemble,
) -> Result<Features> {
    let start = *widths.iter().max().unwrap() + 1;
    ensure!(
        history.len() == start + 6,
        "feature history differs from common support"
    );
    let vectors: Vec<[f64; 3]> = history[start..]
        .iter()
        .map(|sample| sample.vector)
        .collect();
    let increments: Vec<[f64; 3]> = vectors
        .windows(2)
        .map(|pair| increment(&pair[0], &pair[1]))
        .collect();
    let angles: Vec<f64> = vectors
        .windows(2)
        .map(|pair| angle(&pair[0], &pair[1]))
        .collect();
    let numerator = increments.iter().map(norm).fold(0.0_f64, f64::max);
    let mut maximum_volume = 0.0_f64;
    for triple in increments.windows(3) {
        let [first, second, third] = [triple[0], triple[1], triple[2]];
        let volume = first[0] * (second[1] * third[2] - second[2] * third[1])
            - first[1] * (second[0] * third[2] - second[2] * third[0])
            + first[2] * (second[0] * third[1] - second[1] * third[0]);
        maximum_volume = maximum_volume.max(volume.abs());
    }
    let seconds = (history[start + 5].nanos - history[start + 4].nanos) as f64 * 1e-9;
    ensure!(
        seconds > 0.0,
        "last pair lacks strictly increasing timestamps"
    );
    let raw_geometry = [
        (norm(&vectors[5]) - norm(&vectors[4])).abs() / seconds,
        angles[4],
        angles.iter().sum(),
        angles.iter().copied().fold(0.0_f64, f64::max),
        maximum_volume,
    ];
    let log = |value: f64| -> Result<f32> {
        ensure!(value.is_finite() && value >= 0.0, "invalid local feature");
        let value = (value + epsilon).ln() as f32;
        ensure!(value.is_finite(), "invalid logged feature");
        Ok(value)
    };
    let mut geometry = [0.0; 5];
    for (output, value) in geometry.iter_mut().zip(raw_geometry) {
        *output = log(value)?;
    }
    let mut pvi = [0.0; 3];
    let mut geometric_capacity = [0.0; 3];
    let geometric_numerator = (increments
        .iter()
        .map(|delta| delta.iter().map(|v| v * v).sum::<f64>())
        .sum::<f64>()
        / 5.0)
        .sqrt();
    for (index, (output, &width)) in pvi.iter_mut().zip(widths).enumerate() {
        let rms = preceding_rms(history, start, width)?;
        *output = log(numerator / rms)?;
        geometric_capacity[index] = log(geometric_numerator / rms)?;
    }
    let staples = staple_embedding(&vectors);
    let denominator = staples
        .iter()
        .map(|vector| vector.iter().map(|value| value * value).sum::<f64>().sqrt())
        .product::<f64>()
        + 1e-30;
    ensure!(
        denominator.is_finite() && denominator > 0.0,
        "invalid tensor normalization"
    );
    ensure!(
        ensemble.tensors.len() == 2,
        "control ensemble must contain exactly two tensors"
    );
    let mut tensors = [0.0; 2];
    for (output, tensor) in tensors.iter_mut().zip(&ensemble.tensors) {
        *output = log(tensor.score_triple_precomputed(
            &staples[0],
            &staples[1],
            &staples[2],
            denominator.recip(),
        ))?;
    }
    let mut extra = [0.0; 26];
    extra[0] = log(ControlColumn::ParityCurvature.scores(&vectors, &staples)[0])?;
    extra[1] = log(ControlColumn::SecondDifferenceEnergy.scores(&vectors, &staples)[0])?;
    extra[2..].copy_from_slice(&bispectrum_window(&vectors, &ensemble.table));
    Ok(Features {
        extra,
        geometry,
        pvi,
        tensors,
        geometric_capacity,
    })
}

fn preceding_rms(history: &[Sample], feature_start: usize, width: usize) -> Result<f64> {
    let squares = history[feature_start - width - 1..feature_start]
        .windows(2)
        .map(|pair| {
            let delta = increment(&pair[0].vector, &pair[1].vector);
            delta.iter().map(|value| value * value).sum::<f64>()
        })
        .sum::<f64>();
    let rms = (squares / width as f64).sqrt();
    ensure!(
        rms.is_finite() && rms > 0.0,
        "zero or nonfinite preceding calibration RMS"
    );
    Ok(rms)
}
