// SPDX-License-Identifier: GPL-2.0-or-later
//! Exact root multiplicities of `E_N` and its decomposition under the gravity line `gl(N)`.
//!
//! Deleting the node of the short arm of the `E_N` diagram leaves `A_(N-1)`, the gravity line. A root of
//! level `l` (its coefficient at the deleted node) is an integer vector `x` of length `N` with
//! `sum x = 3 l`, the inner product is `(x, y) = sum x_i y_i - l_x l_y`, and the deleted simple root is
//! `(0, ..., 0, 1, 1, 1)`. The symmetric group permutes the coordinates, so every invariant is a function
//! of the sorted vector.
//!
//! Multiplicities come from the recursion of Peterson (Kac, Infinite-Dimensional Lie Algebras, exercise
//! 11.11), `(b, b - 2 rho) c(b) = sum over b' + b'' = b of (b', b'') c(b') c(b'')` with
//! `c(b) = sum over d | b of mult(b / d) / d`. A root has norm at most 2, so the left factor vanishes at
//! simple roots alone. The `gl(N)` content of a level follows by removing Kostka numbers, the weight
//! multiplicities of the larger Young diagrams.

use num_rational::Ratio;
use std::collections::{BTreeMap, HashMap, HashSet};

type Rational = Ratio<i128>;

/// One Young diagram with `3 l` boxes at level `l`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelEntry {
    /// Column heights of the diagram: `[3]` is a 3-form, `[8, 1]` the dual graviton of `E_11`.
    pub columns: Vec<usize>,
    /// Norm of the lowest weight as a root.
    pub norm: i64,
    /// Multiplicity of that root.
    pub root_multiplicity: i128,
    /// Number of copies of the `gl(N)` representation at this level.
    pub outer_multiplicity: i128,
    /// Dimension of the `gl(N)` representation.
    pub dimension: i128,
}

/// Roots of `E_N` in the coordinates of the gravity line, with memoized multiplicities.
#[derive(Debug, Clone)]
pub struct GravityLine {
    n: usize,
    coefficients: HashMap<(i64, Vec<i64>), Rational>,
    supports: HashMap<i64, Vec<Vec<i64>>>,
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn sorted(mut x: Vec<i64>) -> Vec<i64> {
    x.sort_unstable();
    x
}

impl GravityLine {
    /// The gravity line of `E_N`. `N >= 4` leaves the three arms of the diagram nonnegative.
    pub fn new(n: usize) -> Self {
        assert!(n >= 4, "the gravity line needs N >= 4");
        Self {
            n,
            coefficients: HashMap::new(),
            supports: HashMap::new(),
        }
    }

    /// Norm `sum x_i^2 - l^2`.
    pub fn norm(level: i64, x: &[i64]) -> i64 {
        x.iter().map(|v| v * v).sum::<i64>() - level * level
    }

    /// Coefficients of the ascending vector at the `N - 1` gravity-line nodes.
    fn line_coefficients(&self, level: i64, x: &[i64]) -> Vec<i64> {
        let mut total = 0;
        (0..self.n - 1)
            .map(|i| {
                total += x[i];
                total - level * (i as i64 + 4 - self.n as i64).max(0)
            })
            .collect()
    }

    fn is_positive(&self, level: i64, x: &[i64]) -> bool {
        self.line_coefficients(level, x).iter().all(|&m| m >= 0)
    }

    fn extend(
        &self,
        level: i64,
        left: i64,
        square: i64,
        low: i64,
        head: &mut Vec<i64>,
        out: &mut HashSet<Vec<i64>>,
    ) {
        let remaining = (self.n - head.len()) as i64;
        if remaining == 0 {
            if left == 0 && self.is_positive(level, head) {
                out.insert(head.clone());
            }
            return;
        }
        for value in low..=left / remaining {
            if value * value * remaining > square {
                break;
            }
            head.push(value);
            self.extend(
                level,
                left - value,
                square - value * value,
                value,
                head,
                out,
            );
            head.pop();
        }
    }

    /// Ascending vectors of a level that are roots or multiples of roots, with candidates of multiplicity 0.
    fn support(&mut self, level: i64) -> Vec<Vec<i64>> {
        if let Some(known) = self.supports.get(&level) {
            return known.clone();
        }
        let mut out = HashSet::new();
        self.extend(
            level,
            3 * level,
            level * level + 2,
            0,
            &mut Vec::new(),
            &mut out,
        );
        for d in (2..=level).filter(|d| level % d == 0) {
            for y in self.support(level / d) {
                out.insert(y.iter().map(|v| d * v).collect());
            }
        }
        let mut list: Vec<_> = out.into_iter().collect();
        list.sort();
        self.supports.insert(level, list.clone());
        list
    }

    fn divisor_sum(&mut self, level: i64, x: &[i64]) -> Rational {
        let content = x.iter().fold(level, |g, &v| gcd(g, v));
        let mut total = Rational::from_integer(0);
        for d in (2..=content).filter(|d| content % d == 0) {
            let y: Vec<i64> = x.iter().map(|v| v / d).collect();
            total += Rational::new(self.multiplicity(level / d, &y), i128::from(d));
        }
        total
    }

    fn coefficient(&mut self, level: i64, x: Vec<i64>) -> Rational {
        let x = sorted(x);
        let zero = Rational::from_integer(0);
        if x[0] < 0 || !self.is_positive(level, &x) {
            return zero;
        }
        if let Some(known) = self.coefficients.get(&(level, x.clone())) {
            return *known;
        }
        let norm = Self::norm(level, &x);
        let value = if norm > 2 {
            self.divisor_sum(level, &x)
        } else if level == 1 && x[self.n - 4] == 0 {
            Rational::from_integer(1)
        } else {
            let height = self.line_coefficients(level, &x).iter().sum::<i64>() + level;
            let total = self.pair_sum(level, &x) + self.line_sum(level, &x);
            total / Rational::from_integer(i128::from(norm - 2 * height))
        };
        self.coefficients.insert((level, x), value);
        value
    }

    /// Pairs whose two members have positive level.
    fn pair_sum(&mut self, level: i64, x: &[i64]) -> Rational {
        let mut total = Rational::from_integer(0);
        for a in 1..level {
            for y in self.support(a) {
                let first = self.coefficient(a, y.clone());
                if first == Rational::from_integer(0) {
                    continue;
                }
                let mut arrangement = y;
                loop {
                    let rest: Vec<i64> = x.iter().zip(&arrangement).map(|(p, q)| p - q).collect();
                    if rest.iter().all(|&v| v >= 0) {
                        let pairing = arrangement
                            .iter()
                            .zip(&rest)
                            .map(|(p, q)| p * q)
                            .sum::<i64>()
                            - a * (level - a);
                        let second = self.coefficient(level - a, rest);
                        total += first * second * Rational::from_integer(i128::from(pairing));
                    }
                    if !next_arrangement(&mut arrangement) {
                        break;
                    }
                }
            }
        }
        total
    }

    /// Pairs with a multiple `k (e_i - e_j)` of a gravity-line root, whose coefficient is `1 / k`.
    fn line_sum(&mut self, level: i64, x: &[i64]) -> Rational {
        let mut total = Rational::from_integer(0);
        for i in 0..self.n {
            for j in i + 1..self.n {
                for k in 1..=x[i] {
                    let mut rest = x.to_vec();
                    rest[i] -= k;
                    rest[j] += k;
                    let pairing = rest[i] - rest[j];
                    total += self.coefficient(level, rest)
                        * Rational::from_integer(2 * i128::from(pairing));
                }
            }
        }
        total
    }

    /// Multiplicity of the vector `x` of positive level as a root, 0 when it is none.
    pub fn multiplicity(&mut self, level: i64, x: &[i64]) -> i128 {
        assert!(
            level >= 1 && x.len() == self.n && x.iter().sum::<i64>() == 3 * level,
            "a vector of the level"
        );
        let value = self.coefficient(level, x.to_vec()) - self.divisor_sum(level, x);
        assert!(value.is_integer(), "a multiplicity is an integer");
        value.to_integer()
    }

    /// The Young diagrams at a positive level, larger diagrams first, those of outer multiplicity 0 included.
    pub fn level(&mut self, level: i64) -> Vec<LevelEntry> {
        let mut diagrams: Vec<Vec<i64>> = self.support(level);
        diagrams.retain(|x| Self::norm(level, x) <= 2);
        for x in &mut diagrams {
            x.reverse();
        }
        diagrams.sort_by(|a, b| b.cmp(a));
        let mut outer: Vec<(Vec<i64>, i128)> = Vec::new();
        let mut entries = Vec::new();
        for shape in diagrams {
            let root_multiplicity = self.multiplicity(level, &shape);
            let covered: i128 = outer
                .iter()
                .map(|(larger, copies)| copies * kostka(larger, &shape))
                .sum();
            let copies = root_multiplicity - covered;
            entries.push(LevelEntry {
                columns: (0..shape[0])
                    .map(|k| shape.iter().filter(|&&v| v > k).count())
                    .collect(),
                norm: Self::norm(level, &shape),
                root_multiplicity,
                outer_multiplicity: copies,
                dimension: gl_dimension(&shape),
            });
            outer.push((shape, copies));
        }
        entries
    }

    /// Dimension of the whole level, `N^2` at level 0 for `gl(N)`.
    pub fn level_dimension(&mut self, level: i64) -> i128 {
        if level == 0 {
            return (self.n * self.n) as i128;
        }
        self.level(level)
            .iter()
            .map(|e| e.outer_multiplicity * e.dimension)
            .sum()
    }
}

/// Advances to the next arrangement in lexicographic order; false after the last one.
fn next_arrangement(x: &mut [i64]) -> bool {
    let Some(i) = (1..x.len()).rev().find(|&i| x[i - 1] < x[i]) else {
        return false;
    };
    let j = (i..x.len())
        .rev()
        .find(|&j| x[j] > x[i - 1])
        .expect("x[i] exceeds the pivot");
    x.swap(i - 1, j);
    x[i..].reverse();
    true
}

/// Dimension of the `gl(N)` representation of a Young diagram with `N` row lengths, by the Weyl formula.
fn gl_dimension(rows: &[i64]) -> i128 {
    let mut value = Rational::from_integer(1);
    for i in 0..rows.len() {
        for j in i + 1..rows.len() {
            let gap = (j - i) as i64;
            value *= Rational::new(i128::from(rows[i] - rows[j] + gap), i128::from(gap));
        }
    }
    value.to_integer()
}

/// Kostka number: semistandard tableaux of a shape and a content, both descending.
fn kostka(shape: &[i64], content: &[i64]) -> i128 {
    let mut shapes: BTreeMap<Vec<i64>, i128> = BTreeMap::from([(shape.to_vec(), 1)]);
    for &boxes in content.iter().rev() {
        let mut next = BTreeMap::new();
        for (current, count) in shapes {
            strip(&current, 0, boxes, &mut Vec::new(), count, &mut next);
        }
        shapes = next;
    }
    shapes.get(&vec![0; shape.len()]).copied().unwrap_or(0)
}

/// Removes every horizontal strip of `boxes` boxes.
fn strip(
    shape: &[i64],
    row: usize,
    boxes: i64,
    head: &mut Vec<i64>,
    count: i128,
    out: &mut BTreeMap<Vec<i64>, i128>,
) {
    if row == shape.len() {
        if boxes == 0 {
            *out.entry(head.clone()).or_insert(0) += count;
        }
        return;
    }
    let below = shape.get(row + 1).copied().unwrap_or(0);
    for removed in 0..=boxes.min(shape[row] - below) {
        head.push(shape[row] - removed);
        strip(shape, row + 1, boxes - removed, head, count, out);
        head.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn present(n: usize, level: i64) -> Vec<(Vec<usize>, i128)> {
        let entries = GravityLine::new(n).level(level);
        entries
            .into_iter()
            .filter(|e| e.outer_multiplicity != 0)
            .map(|e| (e.columns, e.outer_multiplicity))
            .collect()
    }

    #[test]
    fn finite_algebras_have_their_dimension() {
        for (n, dimension) in [(4, 24), (5, 45), (6, 78), (7, 133), (8, 248)] {
            let mut line = GravityLine::new(n);
            let positive: i128 = (1..=3).map(|l| line.level_dimension(l)).sum();
            assert_eq!(line.level_dimension(0) + 2 * positive, dimension, "E_{n}");
            assert_eq!(line.level_dimension(4), 0, "E_{n}");
        }
    }

    #[test]
    fn e9_levels_repeat_with_period_three() {
        let mut line = GravityLine::new(9);
        let dimensions: Vec<i128> = (1..=6).map(|l| line.level_dimension(l)).collect();
        assert_eq!(dimensions, [84, 84, 80, 84, 84, 80]);
        assert_eq!(line.multiplicity(3, &[1; 9]), 8);
        assert_eq!(line.multiplicity(6, &[2; 9]), 8);
    }

    #[test]
    fn e10_null_and_timelike_roots() {
        let mut line = GravityLine::new(10);
        assert_eq!(line.multiplicity(3, &[0, 1, 1, 1, 1, 1, 1, 1, 1, 1]), 8);
        // Norm -2 in the fundamental chamber: 44 = p_8(2), Kac, Moody and Wakimoto (1988).
        assert_eq!(GravityLine::norm(6, &[1, 1, 2, 2, 2, 2, 2, 2, 2, 2]), -2);
        assert_eq!(line.multiplicity(6, &[1, 1, 2, 2, 2, 2, 2, 2, 2, 2]), 44);
    }

    #[test]
    fn e11_low_levels_are_the_fields_of_eleven_dimensional_supergravity_and_their_duals() {
        assert_eq!(present(11, 1), [(vec![3], 1)]);
        assert_eq!(present(11, 2), [(vec![6], 1)]);
        assert_eq!(present(11, 3), [(vec![8, 1], 1)]);
        assert_eq!(
            present(11, 4),
            [(vec![10, 1, 1], 1), (vec![9, 3], 1), (vec![11, 1], 1)]
        );
    }

    #[test]
    fn a_sum_of_orthogonal_simple_roots_is_no_root() {
        // e_1 - e_2 plus the deleted simple root, disconnected in the diagram of E_8.
        assert_eq!(
            GravityLine::new(8).multiplicity(1, &[1, -1, 0, 0, 0, 1, 1, 1]),
            0
        );
    }
}
