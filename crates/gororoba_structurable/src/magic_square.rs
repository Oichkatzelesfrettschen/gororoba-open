// SPDX-License-Identifier: GPL-2.0-or-later
//! Tensor products of Cayley-Dickson algebras as structurable algebras, in exact integers.
//!
//! `A = A_i (x) A_j` has the basis `e_a (x) e_b`, indexed by `p = a * 2^j + b`, and the
//! involution `x*`, the product of the two conjugations. A product of basis elements is
//! `+-1` times the basis element of index `p ^ q`, so
//!
//! ```text
//! V(x, y) z = (x y*) z + (z y*) x - (z x*) y
//! ```
//!
//! on basis elements is an integer times the basis element of index `x ^ y ^ z`. A is
//! structurable (Allison 1978) when
//!
//! ```text
//! [V(x, y), V(z, w)] = V(V(x, y) z, w) - V(z, V(y, x) w).
//! ```
//!
//! Both sides are multilinear, so the equality on basis elements decides the identity.
//!
//! `KantorAlgebra` is the Lie algebra `K = S~ + A~ + span V + A + S` of Allison (1979)
//! with `S` the skew elements of `A`, graded from -2 to 2, with the brackets as De Medts
//! and Meulewaeter state them (Definition 2.11). For `i, j <= 3` Allison's theorem
//! makes it a real form of the Freudenthal-Tits magic square entry of the two composition
//! algebras. The tests decide the structurable identity, the dimension and the Jacobi
//! identity; the isomorphism type rests on the theorem.
//!
//! # References
//!
//! - Allison (1978), "A class of nonassociative algebras with involution containing the
//!   class of Jordan algebras", Math. Ann. 237
//! - Allison (1979), "Models of isotropic simple Lie algebras", Comm. Algebra 7
//! - google-deepmind/formal-papers, `isStructurable_tensorProduct_of_isCompositionAlgebra`: a
//!   Lean proof that the tensor product of two composition algebras is structurable
//! - De Medts, Meulewaeter (2020), "Inner ideals and structurable algebras: Moufang sets,
//!   triangles and hexagons", arXiv:2008.02700

use cd_kernel::cayley_dickson::cd_basis_mul_sign;

/// `A_i (x) A_j` with its product signs, its involution and the coefficients of `V`.
#[derive(Clone, Debug)]
pub struct TensorAlgebra {
    dim: usize,
    sign: Vec<i8>,
    conj: Vec<i8>,
    v: Vec<i8>,
}

impl TensorAlgebra {
    /// The tensor product of the Cayley-Dickson algebras of dimensions `2^i` and `2^j`.
    ///
    /// # Panics
    ///
    /// When `i + j` exceeds 8, where the table of `V` would pass 2^24 entries.
    pub fn new(i: u32, j: u32) -> Self {
        assert!(i + j <= 8, "tensor algebra of dimension 2^{}", i + j);
        let (di, dj) = (1usize << i, 1usize << j);
        let dim = di * dj;
        let mut sign = vec![0i8; dim * dim];
        for p in 0..dim {
            for q in 0..dim {
                let s =
                    cd_basis_mul_sign(di, p / dj, q / dj) * cd_basis_mul_sign(dj, p % dj, q % dj);
                sign[p * dim + q] = if s > 0 { 1 } else { -1 };
            }
        }
        let conj: Vec<i8> = (0..dim)
            .map(|p| {
                if (p / dj == 0) == (p % dj == 0) {
                    1
                } else {
                    -1
                }
            })
            .collect();
        let mut v = vec![0i8; dim * dim * dim];
        let s = |p: usize, q: usize| sign[p * dim + q];
        for x in 0..dim {
            for y in 0..dim {
                for z in 0..dim {
                    v[(x * dim + y) * dim + z] = conj[y] * s(x, y) * s(x ^ y, z)
                        + conj[y] * s(z, y) * s(z ^ y, x)
                        - conj[x] * s(z, x) * s(z ^ x, y);
                }
            }
        }
        Self { dim, sign, conj, v }
    }

    /// Dimension of the algebra.
    pub fn dim(&self) -> usize {
        self.dim
    }

    /// Indices of the skew basis elements, those with `x* = -x`.
    pub fn skew_indices(&self) -> Vec<usize> {
        (0..self.dim).filter(|&p| self.conj[p] < 0).collect()
    }

    fn s(&self, p: usize, q: usize) -> i64 {
        i64::from(self.sign[p * self.dim + q])
    }

    fn c(&self, p: usize) -> i64 {
        i64::from(self.conj[p])
    }

    /// The coefficient of `V(x, y) z` on the basis element of index `x ^ y ^ z`.
    pub fn v_coefficient(&self, x: usize, y: usize, z: usize) -> i64 {
        i64::from(self.v_row(x, y)[z])
    }

    fn v_row(&self, x: usize, y: usize) -> &[i8] {
        let start = (x * self.dim + y) * self.dim;
        &self.v[start..start + self.dim]
    }

    /// The first basis tuple `(x, y, z, w, u)` on which the structurable identity fails
    /// when both sides are applied to `u`; `None` when the algebra is structurable.
    pub fn structurable_defect(&self) -> Option<[usize; 5]> {
        for x in 0..self.dim {
            for y in 0..self.dim {
                let (xy, yx) = (self.v_row(x, y), self.v_row(y, x));
                let g = x ^ y;
                for z in 0..self.dim {
                    for (w, &b) in yx.iter().enumerate() {
                        let zw = self.v_row(z, w);
                        let h = z ^ w;
                        let first = self.v_row(g ^ z, w);
                        let second = self.v_row(z, g ^ w);
                        let (a, b) = (i32::from(xy[z]), i32::from(b));
                        for u in 0..self.dim {
                            let left = i32::from(xy[h ^ u]) * i32::from(zw[u])
                                - i32::from(zw[g ^ u]) * i32::from(xy[u]);
                            let right = a * i32::from(first[u]) - b * i32::from(second[u]);
                            if left != right {
                                return Some([x, y, z, w, u]);
                            }
                        }
                    }
                }
            }
        }
        None
    }
}

/// A homogeneous element of the Kantor algebra: its grade, the basis index it shifts by,
/// and its coordinates. Grades other than 0 hold one coordinate; grade 0 holds the
/// operator `e_z -> coords[z] e_(index ^ z)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Homogeneous {
    grade: i8,
    index: usize,
    coords: Vec<i64>,
}

impl Homogeneous {
    fn is_zero(&self) -> bool {
        self.coords.iter().all(|&c| c == 0)
    }
}

/// A failure found by `KantorAlgebra::jacobi_defect`, by basis index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JacobiDefect {
    /// The bracket of the two has grade 2 or -2 and leaves the skew elements.
    Grading(usize, usize),
    /// The Jacobi sum of the three is nonzero.
    Triple(usize, usize, usize),
}

/// The 5-graded algebra `S~ + A~ + span V + A + S` of a tensor algebra.
#[derive(Clone, Debug)]
pub struct KantorAlgebra {
    algebra: TensorAlgebra,
    basis: Vec<Homogeneous>,
}

impl KantorAlgebra {
    /// Basis of the graded space. Grade 0 takes a maximal rationally independent subset of
    /// the `V(x, y)`, one shift index `x ^ y` at a time.
    ///
    /// # Panics
    ///
    /// When an elimination entry passes the `i128` range. The coordinates stay within a
    /// few bits for `i, j <= 3`; `bracket` multiplies them in `i64` without a check.
    pub fn new(algebra: TensorAlgebra) -> Self {
        let unit = |grade: i8, index: usize| Homogeneous {
            grade,
            index,
            coords: vec![1],
        };
        let skew = algebra.skew_indices();
        let mut basis: Vec<Homogeneous> = skew.iter().map(|&p| unit(-2, p)).collect();
        basis.extend((0..algebra.dim).map(|p| unit(-1, p)));
        for g in 0..algebra.dim {
            let rows: Vec<Vec<i64>> = (0..algebra.dim)
                .map(|x| {
                    algebra
                        .v_row(x, x ^ g)
                        .iter()
                        .map(|&c| i64::from(c))
                        .collect()
                })
                .collect();
            basis.extend(independent_rows(&rows).into_iter().map(|r| Homogeneous {
                grade: 0,
                index: g,
                coords: rows[r].clone(),
            }));
        }
        basis.extend((0..algebra.dim).map(|p| unit(1, p)));
        basis.extend(skew.iter().map(|&p| unit(2, p)));
        Self { algebra, basis }
    }

    /// Dimension of the graded space.
    pub fn dim(&self) -> usize {
        self.basis.len()
    }

    /// Dimension of the span of the operators `V(x, y)`.
    pub fn grade_zero_dim(&self) -> usize {
        self.basis.iter().filter(|b| b.grade == 0).count()
    }

    /// Whether every `[r, s~] = L_r L_s` with `r`, `s` skew lies in the span of `V`.
    pub fn skew_products_close(&self) -> bool {
        let skew = self.algebra.skew_indices();
        (0..self.algebra.dim).all(|g| {
            let mut rows: Vec<Vec<i64>> = self
                .basis
                .iter()
                .filter(|b| b.grade == 0 && b.index == g)
                .map(|b| b.coords.clone())
                .collect();
            let rank = rows.len();
            rows.extend(
                skew.iter()
                    .filter(|&&r| self.algebra.conj[r ^ g] < 0)
                    .map(|&r| self.left_product(r, r ^ g)),
            );
            independent_rows(&rows).len() == rank
        })
    }

    /// Coordinates of `L_r L_s`.
    fn left_product(&self, r: usize, s: usize) -> Vec<i64> {
        let a = &self.algebra;
        (0..a.dim).map(|z| a.s(s, z) * a.s(r, s ^ z)).collect()
    }

    /// `T^e = T - V(T(1) + T(1)*, 1)`, where `V(h, 1) = L_h` for `h = h*`, the action of a grade 0 operator on `A~`.
    fn epsilon(&self, index: usize, t: &[i64]) -> Vec<i64> {
        let scale = t[0] * (1 + self.algebra.c(index));
        t.iter()
            .zip(self.algebra.v_row(index, 0))
            .map(|(&c, &v)| c - scale * i64::from(v))
            .collect()
    }

    /// The Lie bracket of two homogeneous elements; `None` when the grade leaves -2..=2.
    fn bracket(&self, x: &Homogeneous, y: &Homogeneous) -> Option<Homogeneous> {
        let grade = x.grade + y.grade;
        if grade.abs() > 2 {
            return None;
        }
        if x.grade < y.grade {
            let mut b = self.bracket(y, x)?;
            b.coords.iter_mut().for_each(|c| *c = -*c);
            return Some(b);
        }
        let a = &self.algebra;
        let (p, q) = (x.index, y.index);
        let (cx, cy) = (x.coords[0], y.coords[0]);
        let coords = match (x.grade, y.grade) {
            (0, 0) => (0..a.dim)
                .map(|z| x.coords[q ^ z] * y.coords[z] - y.coords[p ^ z] * x.coords[z])
                .collect(),
            // [(x, 0), (y, 0)] = (0, x y* - y x*), on both sides of the grading.
            (1, 1) | (-1, -1) => vec![cx * cy * (a.c(q) * a.s(p, q) - a.c(p) * a.s(q, p))],
            // [(x, 0), (y, 0)~] = V(x, y).
            (1, -1) => a
                .v_row(p, q)
                .iter()
                .map(|&v| cx * cy * i64::from(v))
                .collect(),
            // [(0, r), (0, s)~] = L_r L_s.
            (2, -2) => {
                let mut t = self.left_product(p, q);
                t.iter_mut().for_each(|c| *c *= cx * cy);
                t
            }
            // [(0, r), (y, 0)~] = (r y, 0).
            (2, -1) => vec![cx * cy * a.s(p, q)],
            // [(x, 0), (0, s)~] = -(s x, 0)~.
            (1, -2) => vec![-cx * cy * a.s(q, p)],
            // [T, (y, 0)~] = (T^e y, 0)~ and [T, (0, s)~] = (0, (T^e)^d s)~.
            (0, -1) => vec![cy * self.epsilon(p, &x.coords)[q]],
            (0, -2) => vec![cy * self.delta(p, &self.epsilon(p, &x.coords), q)],
            // -[T, (y, 0)] = -(T y, 0) and -[T, (0, s)] = -(0, T^d s).
            (1, 0) => vec![-cx * y.coords[p]],
            (2, 0) => vec![-cx * self.delta(q, &y.coords, p)],
            _ => unreachable!("ordered grades {} and {}", x.grade, y.grade),
        };
        Some(Homogeneous {
            grade,
            index: p ^ q,
            coords,
        })
    }

    /// The coefficient of `T^d s = T s + s T(1)*` on the basis element `index ^ s`.
    fn delta(&self, index: usize, t: &[i64], s: usize) -> i64 {
        t[s] + t[0] * self.algebra.c(index) * self.algebra.s(s, index)
    }

    /// The first failure of the grading or of the Jacobi identity on basis elements. Grade 0
    /// brackets are compared as operators; `skew_products_close` and the structurable
    /// identity place them in the span of `V`.
    pub fn jacobi_defect(&self) -> Option<JacobiDefect> {
        let n = self.basis.len();
        let pairs: Vec<Option<Homogeneous>> = (0..n * n)
            .map(|k| self.bracket(&self.basis[k / n], &self.basis[k % n]))
            .collect();
        for (k, b) in pairs.iter().enumerate() {
            if let Some(b) = b
                && b.grade.abs() == 2
                && !b.is_zero()
                && self.algebra.conj[b.index] > 0
            {
                return Some(JacobiDefect::Grading(k / n, k % n));
            }
        }
        for a in 0..n {
            for b in a..n {
                for c in b..n {
                    let grade = self.basis[a].grade + self.basis[b].grade + self.basis[c].grade;
                    if grade.abs() > 2 {
                        continue;
                    }
                    let len = if grade == 0 { self.algebra.dim } else { 1 };
                    let mut sum = vec![0i64; len];
                    for (x, y, z) in [(a, b, c), (b, c, a), (c, a, b)] {
                        if let Some(inner) = &pairs[y * n + z]
                            && let Some(outer) = self.bracket(&self.basis[x], inner)
                        {
                            for (s, o) in sum.iter_mut().zip(&outer.coords) {
                                *s += o;
                            }
                        }
                    }
                    if sum.iter().any(|&s| s != 0) {
                        return Some(JacobiDefect::Triple(a, b, c));
                    }
                }
            }
        }
        None
    }
}

/// Indices of a maximal independent subset of integer rows, by fraction-free elimination.
fn independent_rows(rows: &[Vec<i64>]) -> Vec<usize> {
    let mut reduced: Vec<(usize, Vec<i128>)> = Vec::new();
    let mut chosen = Vec::new();
    for (r, row) in rows.iter().enumerate() {
        let mut v: Vec<i128> = row.iter().map(|&c| i128::from(c)).collect();
        for (pivot, basis) in &reduced {
            let (a, b) = (basis[*pivot], v[*pivot]);
            if b != 0 {
                for (x, y) in v.iter_mut().zip(basis) {
                    *x = x
                        .checked_mul(a)
                        .zip(y.checked_mul(b))
                        .and_then(|(l, r)| l.checked_sub(r))
                        .expect("elimination entry within i128");
                }
                divide_by_content(&mut v);
            }
        }
        if let Some(pivot) = v.iter().position(|&c| c != 0) {
            divide_by_content(&mut v);
            reduced.push((pivot, v));
            chosen.push(r);
        }
    }
    chosen
}

fn divide_by_content(v: &mut [i128]) {
    let content = v.iter().fold(0i128, |mut a, &b| {
        let mut b = b.abs();
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    });
    if content > 1 {
        v.iter_mut().for_each(|c| *c /= content);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dimensions of the magic square, for the types A1, A2, C3, F4, A2 + A2, A5, E6, D6, E7, E8.
    const SQUARE: [(u32, u32, usize); 10] = [
        (0, 0, 3),
        (0, 1, 8),
        (0, 2, 21),
        (0, 3, 52),
        (1, 1, 16),
        (1, 2, 35),
        (1, 3, 78),
        (2, 2, 66),
        (2, 3, 133),
        (3, 3, 248),
    ];

    #[test]
    fn test_composition_tensor_products_are_structurable() {
        for (i, j, _) in SQUARE {
            assert_eq!(
                TensorAlgebra::new(i, j).structurable_defect(),
                None,
                "({i}, {j})"
            );
        }
    }

    #[test]
    fn test_kantor_dimensions_are_those_of_the_magic_square() {
        for (i, j, dim) in SQUARE {
            let k = KantorAlgebra::new(TensorAlgebra::new(i, j));
            assert_eq!(k.dim(), dim, "({i}, {j})");
            assert!(k.skew_products_close(), "({i}, {j})");
        }
    }

    #[test]
    fn test_kantor_bracket_satisfies_jacobi() {
        for (i, j, _) in SQUARE {
            let k = KantorAlgebra::new(TensorAlgebra::new(i, j));
            assert_eq!(k.jacobi_defect(), None, "({i}, {j})");
        }
    }

    /// `A_i (x) A_j` with `i >= 4` contains `A_4 (x) A_0` as a subalgebra with involution, so
    /// the failure at `(4, 0)` and `(0, 4)` carries to every pair outside the square; the
    /// other pairs check the code.
    #[test]
    fn test_sedenion_and_pathion_factors_are_not_structurable() {
        for (i, j) in [(4, 0), (0, 4), (4, 1), (4, 2), (4, 3), (5, 0)] {
            assert!(
                TensorAlgebra::new(i, j).structurable_defect().is_some(),
                "({i}, {j})"
            );
        }
    }

    /// The Jacobi check separates the composition factors from the sedenions.
    #[test]
    fn test_sedenion_kantor_bracket_fails_jacobi() {
        let k = KantorAlgebra::new(TensorAlgebra::new(4, 0));
        assert!(k.jacobi_defect().is_some());
    }

    #[test]
    fn test_v_matches_the_float_operator_on_one_factor() {
        for level in 0..=4u32 {
            let algebra = TensorAlgebra::new(level, 0);
            let dim = algebra.dim();
            let unit = |p: usize| {
                let mut c = vec![0.0; dim];
                c[p] = 1.0;
                crate::StructurableElement::new(c)
            };
            for x in 0..dim {
                for y in 0..dim {
                    for z in 0..dim {
                        let out = crate::structurable_v_operator(&unit(x), &unit(y), &unit(z));
                        let mut expected = vec![0.0; dim];
                        expected[x ^ y ^ z] = algebra.v_coefficient(x, y, z) as f64;
                        assert_eq!(out.coords(), &expected[..]);
                    }
                }
            }
        }
    }
}
