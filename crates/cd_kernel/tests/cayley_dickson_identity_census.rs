// SPDX-License-Identifier: GPL-2.0-or-later
//! Census of Cayley-Dickson identities: for each identity, the dimensions at which it holds.
//!
//! Every identity is polynomial with integer coefficients, so it is evaluated at random residues
//! modulo the prime 2^61 - 1. A nonzero value disproves it over the integers. A zero value at a
//! random point errs with probability at most degree / 2^61 (Schwartz-Zippel). A failure passes to
//! every larger dimension, because each algebra is a subalgebra of the next.

use cd_kernel::cayley_dickson::cd_basis_mul_sign_iter;

const P: u64 = (1 << 61) - 1;

fn add(a: u64, b: u64) -> u64 {
    let s = a + b;
    if s >= P { s - P } else { s }
}

fn sub(a: u64, b: u64) -> u64 {
    if a >= b { a - b } else { a + P - b }
}

fn mul(a: u64, b: u64) -> u64 {
    let t = u128::from(a) * u128::from(b);
    add((t & u128::from(P)) as u64, (t >> 61) as u64)
}

fn inverse(a: u64) -> u64 {
    let (mut base, mut exponent, mut out) = (a, P - 2, 1);
    while exponent > 0 {
        if exponent & 1 == 1 {
            out = mul(out, base);
        }
        base = mul(base, base);
        exponent >>= 1;
    }
    out
}

type Element = Vec<u64>;

struct Algebra {
    dim: usize,
    sign: Vec<i8>,
}

impl Algebra {
    fn new(dim: usize) -> Self {
        let sign = (0..dim * dim)
            .map(|k| cd_basis_mul_sign_iter(dim, k / dim, k % dim) as i8)
            .collect();
        Self { dim, sign }
    }

    fn sign(&self, p: usize, q: usize) -> i8 {
        self.sign[p * self.dim + q]
    }

    fn basis(&self, index: usize) -> Element {
        let mut out = vec![0; self.dim];
        out[index] = 1;
        out
    }

    fn mul(&self, x: &[u64], y: &[u64]) -> Element {
        let mut out = vec![0; self.dim];
        for (p, &a) in x.iter().enumerate().filter(|(_, a)| **a != 0) {
            for (q, &b) in y.iter().enumerate() {
                let term = mul(a, b);
                let slot = &mut out[p ^ q];
                *slot = if self.sign(p, q) == 1 {
                    add(*slot, term)
                } else {
                    sub(*slot, term)
                };
            }
        }
        out
    }

    fn associator(&self, x: &[u64], y: &[u64], z: &[u64]) -> Element {
        minus(&self.mul(&self.mul(x, y), z), &self.mul(x, &self.mul(y, z)))
    }

    fn commutator(&self, x: &[u64], y: &[u64]) -> Element {
        minus(&self.mul(x, y), &self.mul(y, x))
    }

    fn anticommutator(&self, x: &[u64], y: &[u64]) -> Element {
        plus(&self.mul(x, y), &self.mul(y, x))
    }

    /// [[x, y], z] + [[y, z], x] + [[z, x], y].
    fn jacobi(&self, x: &[u64], y: &[u64], z: &[u64]) -> Element {
        let c = |a: &[u64], b: &[u64], d: &[u64]| self.commutator(&self.commutator(a, b), d);
        plus(&plus(&c(x, y, z), &c(y, z, x)), &c(z, x, y))
    }

    /// The defect F(x y) - F(x) y - x F(y) of a linear map F.
    fn leibniz(&self, f: impl Fn(&[u64]) -> Element, x: &[u64], y: &[u64]) -> Element {
        let split = plus(&self.mul(&f(x), y), &self.mul(x, &f(y)));
        minus(&f(&self.mul(x, y)), &split)
    }

    /// Right powers x, x x, (x x) x, ... up to the given exponent; index 0 is the unit.
    fn powers(&self, x: &[u64], top: usize) -> Vec<Element> {
        let mut out = vec![self.basis(0)];
        for n in 0..top {
            out.push(self.mul(&out[n], x));
        }
        out
    }

    /// Rows of the linear map f in the basis: row q holds f(e_q).
    fn rows(&self, f: impl Fn(&[u64]) -> Element) -> Vec<Element> {
        (0..self.dim).map(|q| f(&self.basis(q))).collect()
    }
}

fn plus(x: &[u64], y: &[u64]) -> Element {
    x.iter().zip(y).map(|(&a, &b)| add(a, b)).collect()
}

fn minus(x: &[u64], y: &[u64]) -> Element {
    x.iter().zip(y).map(|(&a, &b)| sub(a, b)).collect()
}

fn scale(c: u64, x: &[u64]) -> Element {
    x.iter().map(|&a| mul(c, a)).collect()
}

fn conj(x: &[u64]) -> Element {
    x.iter()
        .enumerate()
        .map(|(i, &a)| if i == 0 { a } else { sub(0, a) })
        .collect()
}

fn dot(x: &[u64], y: &[u64]) -> u64 {
    x.iter().zip(y).fold(0, |s, (&a, &b)| add(s, mul(a, b)))
}

fn norm(x: &[u64]) -> u64 {
    dot(x, x)
}

/// A scalar defect as a one-entry vector.
fn scalar(left: u64, right: u64) -> Element {
    vec![sub(left, right)]
}

fn rank(mut rows: Vec<Element>) -> usize {
    let width = rows.first().map_or(0, Vec::len);
    let mut rank = 0;
    for column in 0..width {
        let Some(pivot) = (rank..rows.len()).find(|&r| rows[r][column] != 0) else {
            continue;
        };
        rows.swap(rank, pivot);
        let scaled = scale(inverse(rows[rank][column]), &rows[rank]);
        for row in rows.iter_mut().skip(rank + 1) {
            let factor = row[column];
            if factor != 0 {
                *row = minus(row, &scale(factor, &scaled));
            }
        }
        rank += 1;
    }
    rank
}

/// SplitMix64, reduced modulo P.
struct Residues(u64);

impl Residues {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % P
    }

    fn element(&mut self, dim: usize) -> Element {
        (0..dim).map(|_| self.next()).collect()
    }
}

/// Largest tested dimension at which the identity holds; ALL when it holds at every one.
const ALL: usize = usize::MAX;

type Defect = fn(&Algebra, &[Element]) -> Element;

/// Name, largest dimension, and the defect of the identity in the elements v = [a, b, c, d].
const IDENTITIES: &[(&str, usize, Defect)] = &[
    ("commutative", 2, |t, v| t.commutator(&v[0], &v[1])),
    ("associative", 4, |t, v| t.associator(&v[0], &v[1], &v[2])),
    ("left_alternative", 8, |t, v| {
        t.associator(&v[0], &v[0], &v[1])
    }),
    ("right_alternative", 8, |t, v| {
        t.associator(&v[1], &v[0], &v[0])
    }),
    ("flexible", ALL, |t, v| t.associator(&v[0], &v[1], &v[0])),
    ("quadratic", ALL, |t, v| {
        let line = minus(
            &scale(add(v[0][0], v[0][0]), &v[0]),
            &scale(norm(&v[0]), &t.basis(0)),
        );
        minus(&t.mul(&v[0], &v[0]), &line)
    }),
    ("conjugate_reversal", ALL, |t, v| {
        minus(
            &conj(&t.mul(&v[0], &v[1])),
            &t.mul(&conj(&v[1]), &conj(&v[0])),
        )
    }),
    ("conjugate_involution", ALL, |t, v| {
        let twice_real = scale(add(v[0][0], v[0][0]), &t.basis(0));
        [
            minus(&conj(&conj(&v[0])), &v[0]),
            minus(&plus(&v[0], &conj(&v[0])), &twice_real),
            scalar(norm(&conj(&v[0])), norm(&v[0])),
        ]
        .concat()
    }),
    ("norm_form", ALL, |t, v| {
        let n = scale(norm(&v[0]), &t.basis(0));
        let c = conj(&v[0]);
        [minus(&t.mul(&v[0], &c), &n), minus(&t.mul(&c, &v[0]), &n)].concat()
    }),
    ("composition", 8, |t, v| {
        scalar(norm(&t.mul(&v[0], &v[1])), mul(norm(&v[0]), norm(&v[1])))
    }),
    ("composition_polar", 8, |t, v| {
        let left = dot(&t.mul(&v[0], &v[1]), &t.mul(&v[0], &v[2]));
        scalar(left, mul(norm(&v[0]), dot(&v[1], &v[2])))
    }),
    ("adjoint_left", ALL, |t, v| {
        scalar(
            dot(&t.mul(&v[0], &v[1]), &v[2]),
            dot(&v[1], &t.mul(&conj(&v[0]), &v[2])),
        )
    }),
    ("real_part_commutes", ALL, |t, v| {
        scalar(t.mul(&v[0], &v[1])[0], t.mul(&v[1], &v[0])[0])
    }),
    ("real_part_associates", ALL, |t, v| {
        scalar(
            t.mul(&t.mul(&v[0], &v[1]), &v[2])[0],
            t.mul(&v[0], &t.mul(&v[1], &v[2]))[0],
        )
    }),
    ("real_part_cyclic", ALL, |t, v| {
        let re = |a: &[u64], b: &[u64], c: &[u64]| t.mul(a, &t.mul(b, c))[0];
        let first = re(&v[0], &v[1], &v[2]);
        vec![
            sub(first, re(&v[1], &v[2], &v[0])),
            sub(first, re(&v[2], &v[0], &v[1])),
        ]
    }),
    ("real_part_form", ALL, |t, v| {
        let form = sub(mul(v[0][0], v[1][0]), dot(&v[0][1..], &v[1][1..]));
        vec![
            sub(t.mul(&v[0], &v[1])[0], form),
            sub(t.mul(&v[0], &conj(&v[1]))[0], dot(&v[0], &v[1])),
        ]
    }),
    ("associator_reversal", ALL, |t, v| {
        plus(
            &t.associator(&v[0], &v[1], &v[2]),
            &t.associator(&v[2], &v[1], &v[0]),
        )
    }),
    ("associator_conjugate", ALL, |t, v| {
        let image = t.associator(&conj(&v[0]), &conj(&v[1]), &conj(&v[2]));
        minus(&image, &conj(&t.associator(&v[0], &v[1], &v[2])))
    }),
    ("associator_imaginary", ALL, |t, v| {
        vec![t.associator(&v[0], &v[1], &v[2])[0]]
    }),
    ("associator_swap_12", 8, |t, v| {
        plus(
            &t.associator(&v[0], &v[1], &v[2]),
            &t.associator(&v[1], &v[0], &v[2]),
        )
    }),
    ("associator_swap_23", 8, |t, v| {
        plus(
            &t.associator(&v[0], &v[1], &v[2]),
            &t.associator(&v[0], &v[2], &v[1]),
        )
    }),
    ("associator_form_alternates", 8, |t, v| {
        let f = |a: &[u64], b: &[u64], c: &[u64], d: &[u64]| dot(&t.associator(a, b, c), d);
        let first = f(&v[0], &v[1], &v[2], &v[3]);
        vec![
            add(first, f(&v[1], &v[0], &v[2], &v[3])),
            add(first, f(&v[0], &v[2], &v[1], &v[3])),
            add(first, f(&v[0], &v[1], &v[3], &v[2])),
        ]
    }),
    ("moufang_left", 8, |t, v| {
        let left = t.mul(&v[0], &t.mul(&v[1], &t.mul(&v[0], &v[2])));
        minus(&left, &t.mul(&t.mul(&t.mul(&v[0], &v[1]), &v[0]), &v[2]))
    }),
    ("moufang_middle", 8, |t, v| {
        let left = t.mul(&t.mul(&v[0], &v[1]), &t.mul(&v[2], &v[0]));
        minus(&left, &t.mul(&v[0], &t.mul(&t.mul(&v[1], &v[2]), &v[0])))
    }),
    ("moufang_right", 8, |t, v| {
        let left = t.mul(&t.mul(&t.mul(&v[0], &v[1]), &v[2]), &v[1]);
        minus(&left, &t.mul(&v[0], &t.mul(&v[1], &t.mul(&v[2], &v[1]))))
    }),
    ("bol_left", 8, |t, v| {
        let left = t.mul(&v[0], &t.mul(&v[1], &t.mul(&v[0], &v[2])));
        minus(&left, &t.mul(&t.mul(&v[0], &t.mul(&v[1], &v[0])), &v[2]))
    }),
    ("bol_right_flexed", 8, |t, v| {
        let left = t.mul(&t.mul(&t.mul(&v[0], &v[1]), &v[2]), &v[1]);
        minus(&left, &t.mul(&v[0], &t.mul(&t.mul(&v[1], &v[2]), &v[1])))
    }),
    ("jordan_identity", ALL, |t, v| {
        t.associator(&t.mul(&v[0], &v[0]), &v[1], &v[0])
    }),
    ("jordan_identity_right", ALL, |t, v| {
        t.associator(&v[0], &v[1], &t.mul(&v[0], &v[0]))
    }),
    ("jordan_product_identity", ALL, |t, v| {
        let j = |a: &[u64], b: &[u64]| t.anticommutator(a, b);
        let square = j(&v[0], &v[0]);
        minus(&j(&j(&v[0], &v[1]), &square), &j(&v[0], &j(&v[1], &square)))
    }),
    ("jordan_product_associates", 2, |t, v| {
        let j = |a: &[u64], b: &[u64]| t.anticommutator(a, b);
        minus(&j(&j(&v[0], &v[1]), &v[2]), &j(&v[0], &j(&v[1], &v[2])))
    }),
    ("jordan_triple_symmetric", ALL, |t, v| {
        let j = |a: &[u64], b: &[u64]| t.anticommutator(a, b);
        let triple = |a: &[u64], b: &[u64], c: &[u64]| {
            minus(&plus(&j(a, &j(b, c)), &j(c, &j(b, a))), &j(b, &j(a, c)))
        };
        minus(&triple(&v[0], &v[1], &v[2]), &triple(&v[2], &v[1], &v[0]))
    }),
    ("power_associative", ALL, |t, v| {
        let w = t.powers(&v[0], 8);
        let pairs = (1..8).flat_map(|m| (1..=8 - m).map(move |n| (m, n)));
        pairs
            .flat_map(|(m, n)| minus(&t.mul(&w[m], &w[n]), &w[m + n]))
            .collect()
    }),
    ("power_norm", ALL, |t, v| {
        let (mut out, mut expected) = (Vec::new(), 1);
        for power in t.powers(&v[0], 10) {
            out.push(sub(norm(&power), expected));
            expected = mul(expected, norm(&v[0]));
        }
        let (mut square, mut target) = (v[0].clone(), norm(&v[0]));
        for _ in 0..8 {
            square = t.mul(&square, &square);
            target = mul(target, target);
            out.push(sub(norm(&square), target));
        }
        out
    }),
    ("power_real_part_recurrence", ALL, |t, v| {
        let w = t.powers(&v[0], 8);
        let twice = add(v[0][0], v[0][0]);
        let step = |n: usize| sub(mul(twice, w[n - 1][0]), mul(norm(&v[0]), w[n - 2][0]));
        (2..=8).map(|n| sub(w[n][0], step(n))).collect()
    }),
    ("imaginary_square", ALL, |t, v| {
        let mut u = v[0].clone();
        u[0] = 0;
        plus(&t.mul(&u, &u), &scale(norm(&u), &t.basis(0)))
    }),
    ("real_part_of_square", ALL, |t, v| {
        let real = mul(v[0][0], v[0][0]);
        scalar(t.mul(&v[0], &v[0])[0], sub(add(real, real), norm(&v[0])))
    }),
    ("jacobi", 4, |t, v| t.jacobi(&v[0], &v[1], &v[2])),
    ("jacobi_six_associators", 8, |t, v| {
        let six = scale(6, &t.associator(&v[0], &v[1], &v[2]));
        minus(&t.jacobi(&v[0], &v[1], &v[2]), &six)
    }),
    ("associator_cyclic_sum", 8, |t, v| {
        let first = t.associator(&v[0], &v[1], &v[2]);
        let rest = plus(
            &t.associator(&v[1], &v[2], &v[0]),
            &t.associator(&v[2], &v[0], &v[1]),
        );
        minus(&rest, &scale(2, &first))
    }),
    ("commutator_associator_derivation", 8, |t, v| {
        let f = |x: &[u64]| {
            let bracket = t.commutator(&t.commutator(&v[0], &v[1]), x);
            minus(&bracket, &scale(3, &t.associator(&v[0], &v[1], x)))
        };
        t.leibniz(f, &v[2], &v[3])
    }),
    ("double_commutator_derivation", 8, |t, v| {
        let c = |a: &[u64], b: &[u64], d: &[u64]| t.commutator(&t.commutator(a, b), d);
        let f = |x: &[u64]| {
            plus(
                &plus(&c(&v[0], &v[1], x), &c(&v[0], x, &v[1])),
                &c(x, &v[1], &v[0]),
            )
        };
        t.leibniz(f, &v[2], &v[3])
    }),
    ("artin_ab", 8, |t, v| {
        t.associator(&v[0], &v[1], &t.mul(&v[0], &v[1]))
    }),
    ("artin_ba", 8, |t, v| {
        t.associator(&v[0], &v[1], &t.mul(&v[1], &v[0]))
    }),
    ("artin_middle", 8, |t, v| {
        t.associator(&v[0], &t.mul(&v[0], &v[1]), &v[1])
    }),
    ("artin_left", 8, |t, v| {
        t.associator(&t.mul(&v[0], &v[1]), &v[0], &v[1])
    }),
    ("malcev_product", 8, |t, v| {
        let left = t.jacobi(&v[0], &v[1], &t.mul(&v[0], &v[2]));
        minus(&left, &t.mul(&t.jacobi(&v[0], &v[1], &v[2]), &v[0]))
    }),
    ("malcev_commutator", 8, |t, v| {
        let outer = t.commutator(&t.jacobi(&v[0], &v[1], &v[2]), &v[0]);
        plus(&outer, &t.jacobi(&v[0], &v[1], &t.commutator(&v[2], &v[0])))
    }),
    ("inverse_reversal", 8, |t, v| {
        let ab = t.mul(&v[0], &v[1]);
        let left = scale(mul(norm(&v[0]), norm(&v[1])), &conj(&ab));
        minus(&left, &scale(norm(&ab), &t.mul(&conj(&v[1]), &conj(&v[0]))))
    }),
    ("left_inverse", 8, |t, v| {
        let back = t.mul(&conj(&v[0]), &t.mul(&v[0], &v[1]));
        minus(&back, &scale(norm(&v[0]), &v[1]))
    }),
    ("left_operator_quadratic", 8, |t, v| {
        let ab = t.mul(&v[0], &v[1]);
        let twice = add(v[0][0], v[0][0]);
        plus(
            &minus(&t.mul(&v[0], &ab), &scale(twice, &ab)),
            &scale(norm(&v[0]), &v[1]),
        )
    }),
    ("left_representation", 4, |t, v| {
        minus(
            &t.mul(&t.mul(&v[0], &v[1]), &v[2]),
            &t.mul(&v[0], &t.mul(&v[1], &v[2])),
        )
    }),
    ("right_representation", 4, |t, v| {
        minus(
            &t.mul(&v[2], &t.mul(&v[0], &v[1])),
            &t.mul(&t.mul(&v[2], &v[0]), &v[1]),
        )
    }),
    ("left_right_commute", 4, |t, v| {
        minus(
            &t.mul(&v[0], &t.mul(&v[2], &v[1])),
            &t.mul(&t.mul(&v[0], &v[2]), &v[1]),
        )
    }),
    ("intertwining", ALL, |t, v| {
        minus(
            &t.mul(&v[1], &v[0]),
            &conj(&t.mul(&conj(&v[0]), &conj(&v[1]))),
        )
    }),
    ("adjoint_map_norm", 8, |t, v| {
        let image = t.mul(&t.mul(&v[0], &v[1]), &conj(&v[0]));
        scalar(
            norm(&image),
            mul(mul(norm(&v[0]), norm(&v[0])), norm(&v[1])),
        )
    }),
    ("flexible_product_norm", 8, |t, v| {
        let image = t.mul(&v[0], &t.mul(&v[1], &v[0]));
        scalar(
            norm(&image),
            mul(mul(norm(&v[0]), norm(&v[0])), norm(&v[1])),
        )
    }),
    ("commutator_split", ALL, |t, v| {
        let parts = add(
            norm(&t.commutator(&v[0], &v[1])),
            norm(&t.anticommutator(&v[0], &v[1])),
        );
        scalar(parts, mul(4, norm(&t.mul(&v[0], &v[1]))))
    }),
    ("polarization", ALL, |t, v| {
        let (sum, difference) = (norm(&plus(&v[0], &v[1])), norm(&minus(&v[0], &v[1])));
        let product = t.mul(&conj(&v[0]), &v[1])[0];
        let expanded = add(add(norm(&v[0]), norm(&v[1])), add(product, product));
        vec![
            sub(sub(sum, difference), mul(4, product)),
            sub(sum, expanded),
        ]
    }),
    ("quadratic_representation_endomorphism", 1, |t, v| {
        let u = |a: &[u64], x: &[u64]| {
            let twice = scale(2, &t.mul(a, &t.mul(a, x)));
            minus(&twice, &t.mul(&t.mul(a, a), x))
        };
        minus(
            &u(&v[0], &t.mul(&v[1], &v[2])),
            &t.mul(&u(&v[0], &v[1]), &u(&v[0], &v[2])),
        )
    }),
    ("iterated_quadratic_representation", 1, |t, v| {
        let u = |a: &[u64], x: &[u64]| {
            let twice = scale(2, &t.mul(a, &t.mul(a, x)));
            minus(&twice, &t.mul(&t.mul(a, a), x))
        };
        minus(&u(&v[0], &u(&v[1], &v[2])), &u(&u(&v[0], &v[1]), &v[2]))
    }),
];

const DIMS: [usize; 8] = [2, 4, 8, 16, 32, 64, 128, 256];

#[test]
fn each_identity_holds_through_its_dimension_and_fails_beyond() {
    let mut random = Residues(0x5eed);
    let mut wrong = Vec::new();
    for dim in DIMS {
        let algebra = Algebra::new(dim);
        let v: Vec<Element> = (0..4).map(|_| random.element(dim)).collect();
        for &(name, last, defect) in IDENTITIES {
            let holds = defect(&algebra, &v).iter().all(|&x| x == 0);
            if holds != (dim <= last) {
                wrong.push(format!("{name} at {dim}: holds = {holds}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn traces_of_multiplication_operators() {
    let mut random = Residues(0x7ace);
    for dim in [2usize, 4, 8, 16, 32, 64] {
        let t = Algebra::new(dim);
        let (a, b) = (random.element(dim), random.element(dim));
        let d = dim as u64;
        let trace = |rows: &[Element]| (0..dim).fold(0, |s, q| add(s, rows[q][q]));
        let pair =
            |x: &[Element], y: &[Element]| x.iter().zip(y).fold(0, |s, (r, u)| add(s, dot(r, u)));
        let (la, lb) = (t.rows(|x| t.mul(&a, x)), t.rows(|x| t.mul(&b, x)));
        let (ra, rb) = (t.rows(|x| t.mul(x, &a)), t.rows(|x| t.mul(x, &b)));
        assert!(
            (0..dim).all(|q| la[q][q] == a[0] && ra[q][q] == a[0]),
            "diagonal at {dim}"
        );
        assert_eq!(trace(&la), mul(d, a[0]), "trace at {dim}");
        assert_eq!(
            pair(&la, &lb),
            mul(d, dot(&a, &b)),
            "left Frobenius form at {dim}"
        );
        assert_eq!(
            pair(&ra, &rb),
            mul(d, dot(&a, &b)),
            "right Frobenius form at {dim}"
        );
        assert_eq!(
            t.commutator(&a, &b)[0],
            0,
            "real part of a commutator at {dim}"
        );
    }
}

#[test]
fn nucleus_center_and_spans_from_the_sign_table() {
    // The associator of e_n, e_x, e_y is a multiple of e_(n ^ x ^ y). For fixed x and y the images
    // of distinct e_n are therefore independent, and the nucleus is spanned by basis elements. The
    // same holds for the center.
    for dim in [2usize, 4, 8, 16, 32, 64] {
        let t = Algebra::new(dim);
        let s = |p: usize, q: usize| t.sign(p, q);
        let associates =
            |a: usize, b: usize, c: usize| s(a, b) * s(a ^ b, c) == s(b, c) * s(a, b ^ c);
        let pairs = || (0..dim * dim).map(|k| (k / dim, k % dim));
        let nuclear = |n: usize| {
            pairs().all(|(x, y)| associates(n, x, y) && associates(x, n, y) && associates(x, y, n))
        };
        let nucleus = (0..dim).filter(|&n| nuclear(n)).count();
        let center = (0..dim)
            .filter(|&n| (0..dim).all(|x| s(n, x) == s(x, n)))
            .count();
        assert_eq!(nucleus, if dim <= 4 { dim } else { 1 }, "nucleus at {dim}");
        assert_eq!(center, if dim <= 2 { dim } else { 1 }, "center at {dim}");
        let mut commutators = vec![false; dim];
        let mut associators = vec![false; dim];
        for (x, y) in pairs() {
            commutators[x ^ y] |= s(x, y) != s(y, x);
            for n in 0..dim {
                associators[n ^ x ^ y] |= !associates(n, x, y);
            }
        }
        let count = |set: &[bool]| set.iter().filter(|&&hit| hit).count();
        assert_eq!(
            count(&commutators),
            if dim <= 2 { 0 } else { dim - 1 },
            "commutators at {dim}"
        );
        assert_eq!(
            count(&associators),
            if dim <= 4 { 0 } else { dim - 1 },
            "associators at {dim}"
        );
        assert!(!commutators[0] && !associators[0], "real part at {dim}");
        assert!(
            (1..dim).all(|k| s(k, k) == -1) && s(0, 0) == 1,
            "squares at {dim}"
        );
        for half in (0..dim.ilog2()).map(|k| 1usize << k) {
            let small = Algebra::new(half);
            assert!(
                (0..half * half)
                    .all(|k| { small.sign(k / half, k % half) == s(k / half, k % half) })
            );
        }
    }
}

/// Dimension of the subalgebra that a and b generate with the unit.
fn generated_dimension(t: &Algebra, a: &[u64], b: &[u64]) -> usize {
    let mut span = vec![t.basis(0)];
    for x in [a, b] {
        span.push(x.to_vec());
    }
    let mut size = rank(span.clone());
    let mut done = 0;
    while done < span.len() && size < t.dim {
        for k in 0..=done {
            for product in [t.mul(&span[done], &span[k]), t.mul(&span[k], &span[done])] {
                let mut larger = span.clone();
                larger.push(product);
                let grown = rank(larger.clone());
                if grown > size {
                    size = grown;
                    span = larger;
                }
            }
        }
        done += 1;
    }
    size
}

/// Dimension of the algebra, then for generic a and b: dimension of the commutant of a, of the
/// kernel of x -> [a, b, x], number of basis elements m with (m a)(b m) = m ((a b) m), and
/// dimension of the subalgebra of a and b.
const GENERIC: [(usize, usize, usize, usize, usize); 4] = [
    (4, 2, 4, 4, 4),
    (8, 2, 4, 8, 4),
    (16, 2, 2, 2, 16),
    (32, 2, 2, 2, 32),
];

#[test]
fn dimensions_attached_to_generic_elements() {
    let mut random = Residues(0x9e4e);
    let mut table = Vec::new();
    for dim in [4usize, 8, 16, 32] {
        let t = Algebra::new(dim);
        let (a, b) = (random.element(dim), random.element(dim));
        let commutant = dim - rank(t.rows(|x| t.commutator(x, &a)));
        let kernel = dim - rank(t.rows(|x| t.associator(&a, &b, x)));
        let moufang = (0..dim)
            .filter(|&k| {
                let m = t.basis(k);
                let left = t.mul(&t.mul(&m, &a), &t.mul(&b, &m));
                left == t.mul(&m, &t.mul(&t.mul(&a, &b), &m))
            })
            .count();
        table.push((
            dim,
            commutant,
            kernel,
            moufang,
            generated_dimension(&t, &a, &b),
        ));
    }
    assert_eq!(table, GENERIC);
}
