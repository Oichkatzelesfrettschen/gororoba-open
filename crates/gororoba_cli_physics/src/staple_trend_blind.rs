// SPDX-License-Identifier: MIT
//! Linear families of cubic forms on the support of the staple associator.
//!
//! A cubic form on the support gives one real coefficient to each of the 1848 basis triples
//! (i, j, k) on which the sedenion associator is nonzero; its output component is
//! i XOR j XOR k. Three sets of linear conditions on the coefficients are built as exact
//! integer rows, one row per output component and monomial of the condition:
//!
//! - trend: the form vanishes on the three staples of every window that is linear in time
//!   in all four channels;
//! - window: at every steady window the first-order term of the form vanishes for every
//!   departure of the six samples;
//! - slot: the form vanishes with a steady staple in any two of its slots, the identities
//!   [x, s, s] = [s, x, s] = [s, s, x] = 0 that a steady staple s gives the associator.
//!
//! The slot condition implies the window condition. A row couples coefficients of one output
//! component, so each family is a direct sum over the components and each block is solved by
//! itself. The rank of a block is computed modulo the prime 2^61 - 1, which bounds the rational
//! rank from below; the null vectors are reconstructed as rationals and checked against every
//! integer row in exact arithmetic, which bounds the nullity from below. The two bounds meet,
//! so rank and dimension are exact.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use cd_kernel::mult_table::CdMultTable;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use rand_distr::{Distribution, StandardNormal};
use sha2::{Digest, Sha256};

use crate::{
    staple_associator::STAPLE_DIM,
    staple_controls::{CHANNEL_CLASS_COUNT, LAG_ORDER_COUNT, SparseCubicTensor},
};

/// Prime modulus of the rank computation: 2^61 - 1.
const MODULUS: u64 = (1 << 61) - 1;
/// Largest numerator and denominator a rational reconstruction accepts:
/// floor(sqrt(MODULUS / 2)) = 2^30 - 1.
const RECONSTRUCTION_BOUND: i128 = (1 << 30) - 1;
/// Field of the steady window and intercept of the linear window of the response probes,
/// in the four channels.
const PROBE_FIELD: [f64; 4] = [3.1, -4.2, 5.3, 7.4];
/// Slope per sample of the linear window of the trend probe.
const PROBE_SLOPE: [f64; 4] = [0.37, -0.23, 0.11, 0.29];

/// One set of linear conditions on the coefficients of a cubic form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    /// The form vanishes on every window linear in time.
    Trend,
    /// The first-order term at every steady window vanishes for every departure of the window.
    Window,
    /// The form vanishes with a steady staple in any two slots.
    Slot,
}

/// The first-order condition of a sampled family: how its score is second order in the
/// departure from a steady field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecondOrder {
    /// Second order in the departure of the six-sample window.
    Window,
    /// Second order in each slot separately, as the associator is.
    Slot,
}

impl SecondOrder {
    fn condition(self) -> Condition {
        match self {
            Self::Window => Condition::Window,
            Self::Slot => Condition::Slot,
        }
    }
}

/// One integer condition: column of the support to coefficient.
type Row = BTreeMap<usize, i64>;
/// Output component, condition tag and monomial of a row.
type RowKey = (u8, u8, [u8; 3]);

fn add(rows: &mut BTreeMap<RowKey, Row>, key: RowKey, column: usize, value: i64) {
    if value == 0 {
        return;
    }
    let row = rows.entry(key).or_default();
    let entry = row.entry(column).or_insert(0);
    *entry += value;
    if *entry == 0 {
        row.remove(&column);
    }
}

/// Channels of the two slots other than `slot`, in increasing order.
fn other_channels(channel: [u8; 3], slot: usize) -> (u8, u8) {
    let (first, second) = (channel[(slot + 1) % 3], channel[(slot + 2) % 3]);
    (first.min(second), first.max(second))
}

/// Add the rows of one condition. Staple n of a window holds sample n + lag at coordinate
/// 4 lag + channel, so slot n of a term reads sample n + lag of its coordinate.
fn condition_rows(
    support: &[(u8, u8, u8)],
    condition: Condition,
    rows: &mut BTreeMap<RowKey, Row>,
) {
    for (column, &(i, j, k)) in support.iter().enumerate() {
        let output = i ^ j ^ k;
        let index = [i, j, k];
        let channel = index.map(|coordinate| coordinate % 4);
        let sample: [u8; 3] = std::array::from_fn(|slot| index[slot] / 4 + slot as u8);
        match condition {
            // On the window a + b t the term is the product over its slots of
            // a_channel + sample b_channel: one monomial per choice of a or b in each slot.
            Condition::Trend => {
                for mask in 0..8_u8 {
                    let mut coefficient = 1_i64;
                    let mut monomial = [0_u8; 3];
                    for slot in 0..3 {
                        if (mask >> slot) & 1 == 1 {
                            coefficient *= i64::from(sample[slot]);
                            monomial[slot] = 4 + channel[slot];
                        } else {
                            monomial[slot] = channel[slot];
                        }
                    }
                    monomial.sort_unstable();
                    add(rows, (output, 0, monomial), column, coefficient);
                }
            }
            // With the departure y in one slot and the steady field q in the other two, the
            // term is y at (sample, channel) of that slot times two components of q.
            Condition::Window => {
                for slot in 0..3 {
                    let (low, high) = other_channels(channel, slot);
                    let departure = 4 * sample[slot] + channel[slot];
                    add(rows, (output, 1, [departure, low, high]), column, 1);
                }
            }
            // The same with a free staple x in the slot: x at the coordinate of the slot.
            Condition::Slot => {
                for (slot, &coordinate) in index.iter().enumerate() {
                    let (low, high) = other_channels(channel, slot);
                    add(
                        rows,
                        (output, 2 + slot as u8, [coordinate, low, high]),
                        column,
                        1,
                    );
                }
            }
        }
    }
}

fn reduce(value: i64) -> u64 {
    value.rem_euclid(MODULUS as i64) as u64
}

fn multiply_mod(a: u64, b: u64) -> u64 {
    ((u128::from(a) * u128::from(b)) % u128::from(MODULUS)) as u64
}

/// Inverse of a nonzero residue: a^(MODULUS - 2).
fn inverse_mod(a: u64) -> u64 {
    let (mut base, mut exponent, mut result) = (a, MODULUS - 2, 1_u64);
    while exponent > 0 {
        if exponent & 1 == 1 {
            result = multiply_mod(result, base);
        }
        base = multiply_mod(base, base);
        exponent >>= 1;
    }
    result
}

/// Reduced row echelon form modulo MODULUS: the pivot columns and the pivot rows.
fn reduce_rows(mut matrix: Vec<Vec<u64>>, width: usize) -> (Vec<usize>, Vec<Vec<u64>>) {
    let mut pivots = Vec::new();
    for column in 0..width {
        let rank = pivots.len();
        let Some(found) = (rank..matrix.len()).find(|&row| matrix[row][column] != 0) else {
            continue;
        };
        matrix.swap(rank, found);
        let inverse = inverse_mod(matrix[rank][column]);
        for value in &mut matrix[rank] {
            *value = multiply_mod(*value, inverse);
        }
        let pivot_row = matrix[rank].clone();
        for (row, values) in matrix.iter_mut().enumerate() {
            let factor = values[column];
            if row == rank || factor == 0 {
                continue;
            }
            for (value, &pivot) in values.iter_mut().zip(&pivot_row) {
                *value = (*value + MODULUS - multiply_mod(factor, pivot)) % MODULUS;
            }
        }
        pivots.push(column);
    }
    matrix.truncate(pivots.len());
    (pivots, matrix)
}

/// The rational n / d congruent to `value` with |n| and d at most RECONSTRUCTION_BOUND,
/// which is unique when it exists.
fn reconstruct(value: u64) -> Option<(i128, i128)> {
    let (mut previous, mut current) = (i128::from(MODULUS), i128::from(value));
    let (mut previous_factor, mut factor) = (0_i128, 1_i128);
    while current > RECONSTRUCTION_BOUND {
        let quotient = previous / current;
        (previous, current) = (current, previous - quotient * current);
        (previous_factor, factor) = (factor, previous_factor - quotient * factor);
    }
    if factor == 0 || factor.abs() > RECONSTRUCTION_BOUND {
        return None;
    }
    Some(if factor > 0 {
        (current, factor)
    } else {
        (-current, -factor)
    })
}

fn greatest_common_divisor(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

/// Rank and integer null vectors of the rows of one output component, on its columns.
struct Block {
    columns: Vec<usize>,
    rank: usize,
    null_vectors: Vec<Vec<i128>>,
}

fn solve_block(columns: Vec<usize>, rows: &[Row]) -> Result<Block> {
    let position: BTreeMap<usize, usize> = columns
        .iter()
        .enumerate()
        .map(|(place, &column)| (column, place))
        .collect();
    let width = columns.len();
    let matrix: Vec<Vec<u64>> = rows
        .iter()
        .map(|row| {
            let mut dense = vec![0_u64; width];
            for (column, &value) in row {
                dense[position[column]] = reduce(value);
            }
            dense
        })
        .collect();
    let (pivots, reduced) = reduce_rows(matrix, width);
    let mut is_pivot = vec![false; width];
    for &pivot in &pivots {
        is_pivot[pivot] = true;
    }
    let mut null_vectors = Vec::with_capacity(width - pivots.len());
    for free in (0..width).filter(|&place| !is_pivot[place]) {
        // The null vector with 1 at the free column has minus the reduced entry at each pivot.
        let mut entries = Vec::with_capacity(pivots.len());
        let mut scale = 1_i128;
        for row in &reduced {
            let (numerator, denominator) = reconstruct((MODULUS - row[free]) % MODULUS)
                .context("a null-vector entry has no rational of bounded height")?;
            scale = (scale / greatest_common_divisor(scale, denominator))
                .checked_mul(denominator)
                .context("the common denominator of a null vector overflows")?;
            entries.push((numerator, denominator));
        }
        let mut vector = vec![0_i128; width];
        vector[free] = scale;
        for (&pivot, (numerator, denominator)) in pivots.iter().zip(entries) {
            vector[pivot] = numerator
                .checked_mul(scale / denominator)
                .context("a null-vector entry overflows")?;
        }
        for row in rows {
            let mut total = 0_i128;
            for (column, &value) in row {
                total = i128::from(value)
                    .checked_mul(vector[position[column]])
                    .and_then(|product| total.checked_add(product))
                    .context("an exact row check overflows")?;
            }
            ensure!(
                total == 0,
                "a reconstructed null vector fails an integer row"
            );
        }
        null_vectors.push(vector);
    }
    Ok(Block {
        columns,
        rank: pivots.len(),
        null_vectors,
    })
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn norm(a: &[f64]) -> f64 {
    dot(a, a).sqrt()
}

/// Remove from `vector` its components along the orthonormal `basis`, twice.
fn remove_components(vector: &mut [f64], basis: &[Vec<f64>]) {
    for _ in 0..2 {
        for direction in basis {
            let overlap = dot(vector, direction);
            for (value, &component) in vector.iter_mut().zip(direction) {
                *value -= overlap * component;
            }
        }
    }
}

/// Orthonormal basis of the span of independent integer vectors, by Gram-Schmidt.
fn orthonormalize(vectors: &[Vec<i128>]) -> Result<Vec<Vec<f64>>> {
    let mut basis: Vec<Vec<f64>> = Vec::with_capacity(vectors.len());
    for vector in vectors {
        let mut current: Vec<f64> = vector.iter().map(|&value| value as f64).collect();
        let original = norm(&current);
        remove_components(&mut current, &basis);
        let length = norm(&current);
        ensure!(
            length > 1e-9 * original,
            "a null vector depends on the earlier ones"
        );
        for value in &mut current {
            *value /= length;
        }
        basis.push(current);
    }
    Ok(basis)
}

fn canonical_tensor() -> SparseCubicTensor {
    SparseCubicTensor::from_associator(&CdMultTable::generate(STAPLE_DIM))
}

/// A cubic form with real coefficients: terms (i, j, k, coefficient), output component
/// i XOR j XOR k.
pub struct RealCubicTensor {
    terms: Vec<(u8, u8, u8, f64)>,
}

impl From<&SparseCubicTensor> for RealCubicTensor {
    fn from(tensor: &SparseCubicTensor) -> Self {
        Self {
            terms: tensor
                .terms()
                .iter()
                .map(|&(i, j, k, c)| (i, j, k, f64::from(c)))
                .collect(),
        }
    }
}

impl RealCubicTensor {
    /// The terms (i, j, k, coefficient).
    pub fn terms(&self) -> &[(u8, u8, u8, f64)] {
        &self.terms
    }

    /// The contraction of the form with three staples.
    pub fn contraction(
        &self,
        a: &[f64; STAPLE_DIM],
        b: &[f64; STAPLE_DIM],
        c: &[f64; STAPLE_DIM],
    ) -> [f64; STAPLE_DIM] {
        let mut out = [0.0_f64; STAPLE_DIM];
        for &(i, j, k, coefficient) in &self.terms {
            out[(i ^ j ^ k) as usize] +=
                coefficient * a[i as usize] * b[j as usize] * c[k as usize];
        }
        out
    }

    /// Norm of the contraction over one staple triple, divided by |a||b||c| + 1e-30: the
    /// normalization of `SparseCubicTensor::normalized_score`.
    pub fn normalized_score(
        &self,
        a: &[f64; STAPLE_DIM],
        b: &[f64; STAPLE_DIM],
        c: &[f64; STAPLE_DIM],
    ) -> f64 {
        norm(&self.contraction(a, b, c)) / (norm(a) * norm(b) * norm(c) + 1e-30)
    }

    /// Scores over consecutive staple triples, aligned with `SparseCubicTensor::scores`.
    pub fn scores(&self, staples: &[[f64; STAPLE_DIM]]) -> Vec<f64> {
        if staples.len() < 3 {
            return Vec::new();
        }
        (0..staples.len() - 2)
            .map(|k| self.normalized_score(&staples[k], &staples[k + 1], &staples[k + 2]))
            .collect()
    }

    /// sha256 of the coefficients in term order, each as its eight little-endian bytes.
    pub fn coefficient_sha256(&self) -> String {
        let mut hasher = Sha256::new();
        for term in &self.terms {
            hasher.update(term.3.to_le_bytes());
        }
        hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

/// The cubic forms on the associator support that satisfy a set of conditions, as an
/// orthonormal basis per output component.
pub struct CubicFormFamily {
    support: Vec<(u8, u8, u8)>,
    rank: usize,
    blocks: Vec<(Vec<usize>, Vec<Vec<f64>>)>,
    excluded: Vec<Vec<f64>>,
}

impl CubicFormFamily {
    /// The family of the forms that satisfy every listed condition.
    pub fn with_conditions(conditions: &[Condition]) -> Result<Self> {
        let support: Vec<(u8, u8, u8)> = canonical_tensor()
            .terms()
            .iter()
            .map(|&(i, j, k, _)| (i, j, k))
            .collect();
        let mut keyed = BTreeMap::new();
        for &condition in conditions {
            condition_rows(&support, condition, &mut keyed);
        }
        let mut by_output: Vec<Vec<Row>> = vec![Vec::new(); STAPLE_DIM];
        for ((output, _, _), row) in keyed {
            if !row.is_empty() {
                by_output[usize::from(output)].push(row);
            }
        }
        let mut blocks = Vec::new();
        let mut rank = 0;
        for (output, rows) in by_output.iter().enumerate() {
            let columns: Vec<usize> = (0..support.len())
                .filter(|&column| {
                    let (i, j, k) = support[column];
                    usize::from(i ^ j ^ k) == output
                })
                .collect();
            if columns.is_empty() {
                ensure!(rows.is_empty(), "output {output} holds rows and no column");
                continue;
            }
            let block = solve_block(columns, rows)?;
            rank += block.rank;
            blocks.push((block.columns, orthonormalize(&block.null_vectors)?));
        }
        Ok(Self {
            support,
            rank,
            blocks,
            excluded: Vec::new(),
        })
    }

    /// The trend-blind family of one first-order condition, without the span of the relabeled
    /// associators that keep the canonical support.
    pub fn trend_blind(order: SecondOrder) -> Result<Self> {
        let mut family = Self::with_conditions(&[Condition::Trend, order.condition()])?;
        family.exclude_associators()?;
        Ok(family)
    }

    /// Remove from the sampled space the relabeled associators of the enumerated family whose
    /// support is the canonical support; each lies in the family.
    fn exclude_associators(&mut self) -> Result<()> {
        let canonical = canonical_tensor();
        let mut span: Vec<Vec<f64>> = Vec::new();
        for class in 0..CHANNEL_CLASS_COUNT {
            for lag in 0..LAG_ORDER_COUNT {
                let tensor = canonical.relabeled_enumerated(lag, class)?;
                let same_support = tensor.terms().len() == self.support.len()
                    && tensor
                        .terms()
                        .iter()
                        .zip(&self.support)
                        .all(|(&(i, j, k, _), &triple)| (i, j, k) == triple);
                if !same_support {
                    continue;
                }
                let mut current: Vec<f64> = tensor
                    .terms()
                    .iter()
                    .map(|term| f64::from(term.3))
                    .collect();
                let original = norm(&current);
                ensure!(
                    self.distance(&current) <= 1e-9,
                    "the relabeled associator of lag order {lag} and channel class {class} keeps \
                     the support and lies outside the family"
                );
                remove_components(&mut current, &span);
                let length = norm(&current);
                if length > 1e-9 * original {
                    for value in &mut current {
                        *value /= length;
                    }
                    span.push(current);
                }
            }
        }
        self.excluded = span;
        Ok(())
    }

    /// Number of terms of the support.
    pub fn support_len(&self) -> usize {
        self.support.len()
    }

    /// Exact rank of the conditions.
    pub fn rank(&self) -> usize {
        self.rank
    }

    /// Exact dimension of the family: support minus rank.
    pub fn dimension(&self) -> usize {
        self.blocks.iter().map(|(_, vectors)| vectors.len()).sum()
    }

    /// Dimension of the excluded span of relabeled associators.
    pub fn excluded_dimension(&self) -> usize {
        self.excluded.len()
    }

    /// Dimension of the family per output component that holds terms, in component order.
    pub fn block_dimensions(&self) -> Vec<usize> {
        self.blocks
            .iter()
            .map(|(_, vectors)| vectors.len())
            .collect()
    }

    /// Distance of a coefficient vector from the family, relative to its norm.
    pub fn distance(&self, coefficients: &[f64]) -> f64 {
        let mut remainder = coefficients.to_vec();
        for (columns, vectors) in &self.blocks {
            let mut part: Vec<f64> = columns.iter().map(|&column| coefficients[column]).collect();
            remove_components(&mut part, vectors);
            for (&column, &value) in columns.iter().zip(&part) {
                remainder[column] = value;
            }
        }
        norm(&remainder) / norm(coefficients)
    }

    /// Overlap of a coefficient vector with the excluded span, relative to its norm.
    pub fn excluded_overlap(&self, coefficients: &[f64]) -> f64 {
        let squared: f64 = self
            .excluded
            .iter()
            .map(|direction| dot(coefficients, direction).powi(2))
            .sum();
        squared.sqrt() / norm(coefficients)
    }

    /// The member of a seed: standard normal weights from ChaCha8(seed) on the orthonormal
    /// basis, in component order, with the excluded span removed and the coefficient norm of
    /// the associator (2 sqrt(terms)). The draw is isotropic in the family without the
    /// excluded span, whatever basis carries it.
    pub fn member(&self, seed: u64) -> RealCubicTensor {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut coefficients = vec![0.0_f64; self.support.len()];
        for (columns, vectors) in &self.blocks {
            for vector in vectors {
                let weight: f64 = StandardNormal.sample(&mut rng);
                for (&column, &value) in columns.iter().zip(vector) {
                    coefficients[column] += weight * value;
                }
            }
        }
        remove_components(&mut coefficients, &self.excluded);
        let scale = 2.0 * (self.support.len() as f64).sqrt() / norm(&coefficients);
        RealCubicTensor {
            terms: self
                .support
                .iter()
                .zip(&coefficients)
                .map(|(&(i, j, k), &coefficient)| (i, j, k, coefficient * scale))
                .collect(),
        }
    }
}

/// The larger of two responses; a response that is no number stays in the result, where
/// f64::max drops it.
pub fn largest(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// The three staples of a six-sample window given in all four channels.
pub fn window_staples(window: &[[f64; 4]; 6]) -> [[f64; STAPLE_DIM]; 3] {
    std::array::from_fn(|staple| {
        std::array::from_fn(|coordinate| window[staple + coordinate / 4][coordinate % 4])
    })
}

/// Normalized score of a form on the window PROBE_FIELD + t PROBE_SLOPE: zero for a form
/// that is blind to a linear trend.
pub fn trend_response(tensor: &RealCubicTensor) -> f64 {
    let window: [[f64; 4]; 6] = std::array::from_fn(|sample| {
        std::array::from_fn(|channel| PROBE_FIELD[channel] + PROBE_SLOPE[channel] * sample as f64)
    });
    let [a, b, c] = window_staples(&window);
    tensor.normalized_score(&a, &b, &c)
}

/// First-order response of a form at the steady window of PROBE_FIELD, relative to the
/// departure and the squared steady staple: zero for a form whose score is second order
/// there. The window order sums the first-order terms of one departure of the six samples
/// over the three slots; the slot order takes the largest of the three slots for one free
/// staple.
pub fn first_order_response(tensor: &RealCubicTensor, order: SecondOrder) -> f64 {
    let steady: [f64; STAPLE_DIM] = std::array::from_fn(|coordinate| PROBE_FIELD[coordinate % 4]);
    let steady_squared = dot(&steady, &steady);
    match order {
        SecondOrder::Window => {
            let departure: [[f64; 4]; 6] = std::array::from_fn(|sample| {
                std::array::from_fn(|channel| {
                    let place = 4 * sample + channel;
                    1.0 - 0.07 * ((place * place) % 11) as f64
                })
            });
            let [d0, d1, d2] = window_staples(&departure);
            let terms = [
                tensor.contraction(&d0, &steady, &steady),
                tensor.contraction(&steady, &d1, &steady),
                tensor.contraction(&steady, &steady, &d2),
            ];
            let total: [f64; STAPLE_DIM] =
                std::array::from_fn(|n| terms[0][n] + terms[1][n] + terms[2][n]);
            let size = ((dot(&d0, &d0) + dot(&d1, &d1) + dot(&d2, &d2)) / 3.0).sqrt();
            norm(&total) / (size * steady_squared)
        }
        SecondOrder::Slot => {
            let probe: [f64; STAPLE_DIM] =
                std::array::from_fn(|n| 1.0 - 0.07 * ((n * n) % 11) as f64);
            let scale = norm(&probe) * steady_squared;
            [
                tensor.contraction(&probe, &steady, &steady),
                tensor.contraction(&steady, &probe, &steady),
                tensor.contraction(&steady, &steady, &probe),
            ]
            .iter()
            .map(|value| norm(value) / scale)
            .fold(0.0_f64, largest)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn coefficients(tensor: &RealCubicTensor) -> Vec<f64> {
        tensor.terms().iter().map(|term| term.3).collect()
    }

    #[test]
    fn ranks_and_dimensions_of_the_families_are_exact() {
        let trend = CubicFormFamily::with_conditions(&[Condition::Trend]).unwrap();
        let window = CubicFormFamily::with_conditions(&[Condition::Window]).unwrap();
        let slot = CubicFormFamily::with_conditions(&[Condition::Slot]).unwrap();
        let trend_window = CubicFormFamily::trend_blind(SecondOrder::Window).unwrap();
        let trend_slot = CubicFormFamily::trend_blind(SecondOrder::Slot).unwrap();
        for family in [&trend, &window, &slot, &trend_window, &trend_slot] {
            assert_eq!(family.support_len(), 1848);
            assert_eq!(family.rank() + family.dimension(), 1848);
        }
        let measured = [
            (trend.rank(), trend.dimension()),
            (window.rank(), window.dimension()),
            (slot.rank(), slot.dimension()),
            (trend_window.rank(), trend_window.dimension()),
            (trend_slot.rank(), trend_slot.dimension()),
        ];
        assert_eq!(
            measured,
            [
                (423, 1425),
                (729, 1119),
                (1168, 680),
                (900, 948),
                (1262, 586)
            ]
        );
        // Output component 0 holds no term, component 8 holds 168 and every other one 120.
        assert_eq!(trend_window.block_dimensions().len(), 15);
        assert_eq!(
            trend_window.block_dimensions(),
            [63, 63, 63, 67, 56, 56, 56, 112, 57, 57, 57, 64, 59, 59, 59]
        );
        assert_eq!(
            trend_slot.block_dimensions(),
            [36, 36, 36, 44, 33, 33, 33, 84, 33, 33, 33, 47, 35, 35, 35]
        );
    }

    #[test]
    fn the_slot_family_lies_inside_the_window_family() {
        let window = CubicFormFamily::trend_blind(SecondOrder::Window).unwrap();
        let slot = CubicFormFamily::trend_blind(SecondOrder::Slot).unwrap();
        for seed in [1000, 1001, 1002] {
            let member = slot.member(seed);
            assert!(window.distance(&coefficients(&member)) < 1e-12);
            assert!(slot.distance(&coefficients(&member)) < 1e-12);
        }
        // A member of the window family leaves the slot family.
        assert!(slot.distance(&coefficients(&window.member(1000))) > 0.1);
    }

    #[test]
    fn two_relabeled_associators_keep_the_support_and_are_excluded() {
        let canonical = RealCubicTensor::from(&canonical_tensor());
        for order in [SecondOrder::Window, SecondOrder::Slot] {
            let family = CubicFormFamily::trend_blind(order).unwrap();
            assert_eq!(family.excluded_dimension(), 2);
            assert!(family.distance(&coefficients(&canonical)) < 1e-12);
            assert!((family.excluded_overlap(&coefficients(&canonical)) - 1.0).abs() < 1e-12);
            for seed in [1000, 1001, 1018] {
                assert!(family.excluded_overlap(&coefficients(&family.member(seed))) < 1e-12);
            }
        }
    }

    #[test]
    fn members_are_seeded_and_carry_the_coefficient_norm_of_the_associator() {
        let family = CubicFormFamily::trend_blind(SecondOrder::Window).unwrap();
        let first = family.member(1000);
        let again = family.member(1000);
        let other = family.member(1001);
        assert_eq!(first.coefficient_sha256(), again.coefficient_sha256());
        assert_ne!(first.coefficient_sha256(), other.coefficient_sha256());
        assert_eq!(first.terms().len(), 1848);
        let canonical = RealCubicTensor::from(&canonical_tensor());
        let expected = norm(&coefficients(&canonical));
        assert!((expected - 2.0 * 1848.0_f64.sqrt()).abs() < 1e-9);
        assert!((norm(&coefficients(&first)) - expected).abs() < 1e-9);
        // Two members of one family are close to orthogonal: 946 dimensions.
        let overlap = dot(&coefficients(&first), &coefficients(&other)) / (expected * expected);
        assert!(overlap.abs() < 0.2, "{overlap}");
    }

    #[test]
    fn the_real_tensor_of_the_associator_scores_as_the_sparse_tensor() {
        let sparse = canonical_tensor();
        let real = RealCubicTensor::from(&sparse);
        let staples: Vec<[f64; STAPLE_DIM]> = (0..5)
            .map(|n| std::array::from_fn(|c| ((7 * n + 3 * c) % 13) as f64 - 5.5 + 0.25 * c as f64))
            .collect();
        let (ours, theirs) = (real.scores(&staples), sparse.scores(&staples));
        assert_eq!(ours.len(), 3);
        for (a, b) in ours.iter().zip(&theirs) {
            assert!(*b > 1e-3 && (a - b).abs() <= 1e-12 * b, "{a} {b}");
        }
    }

    #[test]
    fn response_probes_pass_members_and_fail_forms_outside_each_family() {
        let window = CubicFormFamily::trend_blind(SecondOrder::Window).unwrap();
        let slot = CubicFormFamily::trend_blind(SecondOrder::Slot).unwrap();
        let mut worst = 0.0_f64;
        for seed in 1000..1019 {
            let member = window.member(seed);
            worst = largest(worst, trend_response(&member));
            worst = largest(worst, first_order_response(&member, SecondOrder::Window));
            let member = slot.member(seed);
            worst = largest(worst, trend_response(&member));
            worst = largest(worst, first_order_response(&member, SecondOrder::Slot));
            worst = largest(worst, first_order_response(&member, SecondOrder::Window));
        }
        eprintln!("largest response of a member over 19 seeds and both families: {worst:e}");
        assert!(worst < 1e-12, "largest response of a member: {worst:e}");
        assert!(largest(0.0, f64::NAN).is_nan() && largest(f64::NAN, 0.0).is_nan());
        assert_eq!(largest(1.0, 2.0), 2.0);
        // Known-bad forms. A window member is first order in a single slot.
        let member = window.member(1000);
        assert!(first_order_response(&member, SecondOrder::Slot) > 1e-3);
        // A trend-blind form without a first-order condition fails both first-order probes.
        let trend = CubicFormFamily::with_conditions(&[Condition::Trend])
            .unwrap()
            .member(1000);
        assert!(trend_response(&trend) < 1e-12);
        assert!(first_order_response(&trend, SecondOrder::Window) > 1e-3);
        assert!(first_order_response(&trend, SecondOrder::Slot) > 1e-3);
        // A form of the slot condition alone responds to a trend.
        let steady = CubicFormFamily::with_conditions(&[Condition::Slot])
            .unwrap()
            .member(1000);
        assert!(first_order_response(&steady, SecondOrder::Slot) < 1e-12);
        assert!(trend_response(&steady) > 1e-3);
        // The associator passes every probe; its free sign scramble fails every one.
        let canonical = canonical_tensor();
        let associator = RealCubicTensor::from(&canonical);
        assert!(trend_response(&associator) < 1e-12);
        assert!(first_order_response(&associator, SecondOrder::Slot) < 1e-12);
        let scramble = RealCubicTensor::from(&canonical.sign_scrambled(1000));
        assert!(trend_response(&scramble) > 1e-3);
        assert!(first_order_response(&scramble, SecondOrder::Window) > 1e-3);
        assert!(first_order_response(&scramble, SecondOrder::Slot) > 1e-3);
    }

    #[test]
    fn members_vanish_on_an_integer_trend_and_respond_to_curvature() {
        let family = CubicFormFamily::trend_blind(SecondOrder::Slot).unwrap();
        let member = family.member(1003);
        let linear: [[f64; 4]; 6] = std::array::from_fn(|t| {
            [
                3.0 + 2.0 * t as f64,
                -1.0,
                4.0 - t as f64,
                7.0 + 5.0 * t as f64,
            ]
        });
        let [a, b, c] = window_staples(&linear);
        assert!(member.normalized_score(&a, &b, &c) < 1e-12);
        let bent: [[f64; 4]; 6] = std::array::from_fn(|t| {
            [
                3.0 + 0.5 * (t * t) as f64,
                -1.0,
                4.0 - t as f64,
                7.0 + 5.0 * t as f64,
            ]
        });
        let [a, b, c] = window_staples(&bent);
        assert!(member.normalized_score(&a, &b, &c) > 1e-4);
    }

    #[test]
    fn rational_reconstruction_recovers_small_fractions() {
        for (numerator, denominator) in [(1_i128, 1_i128), (-73, 30), (134, 27), (0, 1), (-5, 6)] {
            let inverse = inverse_mod(denominator as u64);
            let residue = multiply_mod(reduce(numerator as i64), inverse);
            let (n, d) = reconstruct(residue).unwrap();
            assert_eq!(n * denominator, numerator * d, "{numerator}/{denominator}");
        }
        assert_eq!(multiply_mod(inverse_mod(12345), 12345), 1);
    }

    /// Exploratory measurement: the share of each member's norm in two spans. The first is the
    /// span of the associator restricted to each output component, which holds the per-block
    /// sign variants of the associator. The second is the span of the per-block restrictions of
    /// both excluded same-support associators. Members are isotropic in the family without the
    /// excluded span W, and each span V lies in the family and contains the excluded
    /// directions, so the squared share of a member has the expectation tr(P_V P_W) / dim W with
    /// tr(P_V P_W) = dim V - the squared norms of the projections of the excluded directions
    /// onto V. Prints one reference line per family and one line per member.
    #[test]
    #[ignore = "exploratory measurement, run by name"]
    fn associator_variant_projection() {
        let canonical = coefficients(&RealCubicTensor::from(&canonical_tensor()));
        for (order, name) in [(SecondOrder::Window, "window"), (SecondOrder::Slot, "slot")] {
            let family = CubicFormFamily::trend_blind(order).unwrap();
            let outputs: Vec<u8> = family.support.iter().map(|&(i, j, k)| i ^ j ^ k).collect();
            let block = |vector: &[f64], output: u8| -> Vec<f64> {
                vector
                    .iter()
                    .zip(&outputs)
                    .map(|(&value, &at)| if at == output { value } else { 0.0 })
                    .collect()
            };
            let mut canonical_span: Vec<Vec<f64>> = Vec::new();
            let mut excluded_span: Vec<Vec<f64>> = Vec::new();
            for output in outputs
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<u8>>()
            {
                let mut direction = block(&canonical, output);
                let length = norm(&direction);
                direction.iter_mut().for_each(|value| *value /= length);
                canonical_span.push(direction);
                let mut local: Vec<Vec<f64>> = Vec::new();
                for excluded in &family.excluded {
                    let mut restricted = block(excluded, output);
                    let original = norm(&restricted);
                    remove_components(&mut restricted, &local);
                    let length = norm(&restricted);
                    if length > 1e-9 * original.max(1e-300) {
                        restricted.iter_mut().for_each(|value| *value /= length);
                        local.push(restricted);
                    }
                }
                excluded_span.extend(local);
            }
            let projected = |span: &[Vec<f64>], vector: &[f64]| -> f64 {
                span.iter()
                    .map(|direction| dot(vector, direction).powi(2))
                    .sum::<f64>()
            };
            let reach = |span: &[Vec<f64>]| -> f64 {
                span.iter()
                    .map(|direction| family.distance(direction))
                    .fold(0.0_f64, f64::max)
            };
            let sampled = (family.dimension() - family.excluded.len()) as f64;
            let trace = |span: &[Vec<f64>]| -> f64 {
                span.len() as f64
                    - family
                        .excluded
                        .iter()
                        .map(|vector| projected(span, vector))
                        .sum::<f64>()
            };
            println!(
                "reference\t{name}\t{sampled}\t{}\t{:.6}\t{:.6}\t{:.2e}\t{}\t{:.6}\t{:.6}\t{:.2e}",
                canonical_span.len(),
                trace(&canonical_span),
                (trace(&canonical_span) / sampled).sqrt(),
                reach(&canonical_span),
                excluded_span.len(),
                trace(&excluded_span),
                (trace(&excluded_span) / sampled).sqrt(),
                reach(&excluded_span)
            );
            for seed in 1000..1019_u64 {
                let member = coefficients(&family.member(seed));
                let length = norm(&member);
                let largest = canonical_span.iter().fold(0.0_f64, |top, direction| {
                    top.max(dot(&member, direction).abs())
                });
                println!(
                    "{name}\t{seed}\t{:.6}\t{:.6}\t{:.6}",
                    projected(&canonical_span, &member).sqrt() / length,
                    largest / length,
                    projected(&excluded_span, &member).sqrt() / length
                );
            }
        }
    }
}
