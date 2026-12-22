// SPDX-License-Identifier: GPL-2.0-or-later
//! Batched baseline of the Cayley-Dickson products at 2D through 32D.
//!
//! Each group runs one batch of seeded operand pairs through every product
//! the crate provides at that dimension, with the generic recursion
//! `cd_multiply` as the control. Before timing, every candidate is compared
//! with the control on the whole batch, and a mismatch above a relative
//! 1e-12 stops the bench.

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;

use cd_kernel::cayley_dickson::cariow_factorization::cariow2013_sedenion_mul;
use cd_kernel::cayley_dickson::level_folds::{
    OddPrime, left_nullity_folded_mod_prime, left_nullity_generic_mod_prime,
    sedenion_left_nullity_folded_f64,
};
use cd_kernel::cayley_dickson::simd::pathion_multiply_flat;
use cd_kernel::cayley_dickson::twisted_dyadic::{sedenion_schedule, trigintaduonion_schedule};
use cd_kernel::cayley_dickson::{
    Trigintaduonion, cd_multiply, left_mult_operator, octonion_multiply_flat,
    octonion_multiply_scalar_flat, quaternion_multiply_flat, quaternion_multiply_scalar_flat,
    sedenion_multiply_flat,
};

const BATCH: usize = 1024;

/// A candidate product at dimension `D`.
type Product<const D: usize> = dyn Fn(&[f64; D], &[f64; D]) -> [f64; D];

/// SplitMix64, so the operands depend on the seed alone.
struct SplitMix(u64);

impl SplitMix {
    fn next_f64(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

fn operands<const D: usize>(seed: u64) -> Vec<([f64; D], [f64; D])> {
    let mut rng = SplitMix(seed);
    (0..BATCH)
        .map(|_| {
            let mut a = [0.0; D];
            let mut b = [0.0; D];
            a.iter_mut().for_each(|x| *x = rng.next_f64());
            b.iter_mut().for_each(|x| *x = rng.next_f64());
            (a, b)
        })
        .collect()
}

fn check<const D: usize>(
    name: &str,
    pairs: &[([f64; D], [f64; D])],
    f: impl Fn(&[f64; D], &[f64; D]) -> [f64; D],
) {
    for (a, b) in pairs {
        let want = cd_multiply(a, b);
        let got = f(a, b);
        let scale = want.iter().fold(1.0_f64, |m, x| m.max(x.abs()));
        for (w, g) in want.iter().zip(got.iter()) {
            assert!(
                (w - g).abs() <= 1e-12 * scale,
                "{name}: product differs from cd_multiply"
            );
        }
    }
}

fn run<const D: usize>(
    c: &mut Criterion,
    group_name: &str,
    pairs: &[([f64; D], [f64; D])],
    candidates: &[(&str, &Product<D>)],
) {
    for (name, f) in candidates {
        check(name, pairs, f);
    }
    let mut group = c.benchmark_group(group_name);
    group.throughput(Throughput::Elements(BATCH as u64));
    group.bench_function(BenchmarkId::new("generic_cd_multiply", D), |bench| {
        bench.iter(|| {
            for (a, b) in pairs {
                black_box(cd_multiply(black_box(a), black_box(b)));
            }
        })
    });
    for (name, f) in candidates {
        group.bench_function(BenchmarkId::new(*name, D), |bench| {
            bench.iter(|| {
                for (a, b) in pairs {
                    black_box(f(black_box(a), black_box(b)));
                }
            })
        });
    }
    group.finish();
}

fn complex_four(a: &[f64; 2], b: &[f64; 2]) -> [f64; 2] {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

/// Gauss product: three real multiplications, five additions.
fn complex_gauss(a: &[f64; 2], b: &[f64; 2]) -> [f64; 2] {
    let k1 = b[0] * (a[0] + a[1]);
    let k2 = a[0] * (b[1] - b[0]);
    let k3 = a[1] * (b[0] + b[1]);
    [k1 - k3, k1 + k2]
}

fn twisted16(a: &[f64; 16], b: &[f64; 16]) -> [f64; 16] {
    let mut out = [0.0; 16];
    sedenion_schedule().mul_into(a, b, &mut out);
    out
}

fn twisted32(a: &[f64; 32], b: &[f64; 32]) -> [f64; 32] {
    let mut out = [0.0; 32];
    trigintaduonion_schedule().mul_into(a, b, &mut out);
    out
}

fn tri_standard(a: &[f64; 32], b: &[f64; 32]) -> [f64; 32] {
    Trigintaduonion::new(*a)
        .mul_standard(&Trigintaduonion::new(*b))
        .data
}

fn tri_cariow(a: &[f64; 32], b: &[f64; 32]) -> [f64; 32] {
    Trigintaduonion::new(*a)
        .mul_optimized(&Trigintaduonion::new(*b))
        .data
}

fn bench_levels(c: &mut Criterion) {
    run::<2>(
        c,
        "level_a1",
        &operands::<2>(1),
        &[
            ("straight_four", &complex_four),
            ("gauss_three", &complex_gauss),
        ],
    );
    run::<4>(
        c,
        "level_a2",
        &operands::<4>(2),
        &[
            ("flat_scalar", &quaternion_multiply_scalar_flat),
            ("flat_simd", &quaternion_multiply_flat),
        ],
    );
    run::<8>(
        c,
        "level_a3",
        &operands::<8>(3),
        &[
            ("flat_scalar", &octonion_multiply_scalar_flat),
            ("flat_simd", &octonion_multiply_flat),
        ],
    );
    run::<16>(
        c,
        "level_a4",
        &operands::<16>(4),
        &[
            ("flat_simd", &sedenion_multiply_flat),
            ("cariow_122", &cariow2013_sedenion_mul),
            ("twisted_108", &twisted16),
        ],
    );
    run::<32>(
        c,
        "level_a5",
        &operands::<32>(5),
        &[
            ("flat_simd", &pathion_multiply_flat),
            ("doubling_standard", &tri_standard),
            ("doubling_cariow_488", &tri_cariow),
            ("twisted_404", &twisted32),
        ],
    );
}

/// Nullity of `L_x` by partial-pivot elimination of the 16 x 16 matrix; the
/// generic control of the folded criterion.
fn generic_nullity16(x: &[f64; 16]) -> usize {
    eliminate16(&mut left_mult_operator(x, 16), x)
}

/// Nullity of `L_x` with the matrix built from 16 flat products `x e_j`, the
/// fastest generic route the crate offers.
fn flat_nullity16(x: &[f64; 16]) -> usize {
    let mut m = [0.0; 256];
    for j in 0..16 {
        let mut e = [0.0; 16];
        e[j] = 1.0;
        for (i, v) in sedenion_multiply_flat(x, &e).iter().enumerate() {
            m[i * 16 + j] = *v;
        }
    }
    eliminate16(&mut m, x)
}

fn eliminate16(m: &mut [f64], x: &[f64; 16]) -> usize {
    let scale = x
        .iter()
        .map(|v| v * v)
        .sum::<f64>()
        .sqrt()
        .max(f64::MIN_POSITIVE);
    let mut rank = 0;
    for c in 0..16 {
        let Some(p) =
            (rank..16).max_by(|&i, &j| m[i * 16 + c].abs().total_cmp(&m[j * 16 + c].abs()))
        else {
            break;
        };
        if m[p * 16 + c].abs() <= 1e-9 * scale {
            continue;
        }
        for k in 0..16 {
            m.swap(rank * 16 + k, p * 16 + k);
        }
        let pivot = m[rank * 16 + c];
        for r in rank + 1..16 {
            let f = m[r * 16 + c] / pivot;
            for k in c..16 {
                m[r * 16 + k] -= f * m[rank * 16 + k];
            }
        }
        rank += 1;
    }
    16 - rank
}

/// Half constructed zero divisors `e_i + s e_(8+j)` and half seeded generic
/// elements.
fn nullity_operands() -> Vec<[f64; 16]> {
    let mut rng = SplitMix(6);
    (0..BATCH)
        .map(|n| {
            let mut x = [0.0; 16];
            if n % 2 == 0 {
                let i = 1 + (n / 2) % 7;
                let j = 1 + (i + (n / 14) % 6) % 7;
                let j = if j == i { 1 + i % 7 } else { j };
                x[i] = 1.0;
                x[8 + j] = if n % 4 == 0 { 1.0 } else { -1.0 };
            } else {
                x.iter_mut().for_each(|v| *v = rng.next_f64());
            }
            x
        })
        .collect()
}

fn bench_nullity(c: &mut Criterion) {
    let xs = nullity_operands();
    for x in &xs {
        let folded = sedenion_left_nullity_folded_f64(x, 1e-12);
        assert_eq!(generic_nullity16(x), folded, "{x:?}");
        assert_eq!(flat_nullity16(x), folded, "{x:?}");
    }
    let mut group = c.benchmark_group("nullity_a4");
    group.throughput(Throughput::Elements(BATCH as u64));
    group.bench_function("generic_rank", |bench| {
        bench.iter(|| {
            for x in &xs {
                black_box(generic_nullity16(black_box(x)));
            }
        })
    });
    group.bench_function("flat_rank", |bench| {
        bench.iter(|| {
            for x in &xs {
                black_box(flat_nullity16(black_box(x)));
            }
        })
    });
    group.bench_function("folded_criterion", |bench| {
        bench.iter(|| {
            for x in &xs {
                black_box(sedenion_left_nullity_folded_f64(black_box(x), 1e-12));
            }
        })
    });
    group.finish();
}

/// Nullity of `L_x` over F_p at dimension 8 with the signs of the 64 basis
/// products read from a table; the fastest elimination route, since the crate's
/// generic route multiplies unit vectors for every operand.
fn table_nullity8(x: &[u64; 8], negative: &[[bool; 8]; 8], p: u64) -> usize {
    let mut m = [[0u64; 8]; 8];
    for j in 0..8 {
        for k in 0..8 {
            let r = x[k] % p;
            m[k ^ j][j] = if negative[k][j] && r != 0 { p - r } else { r };
        }
    }
    let mut rank = 0;
    for c in 0..8 {
        let Some(pivot) = (rank..8).find(|&r| m[r][c] != 0) else {
            continue;
        };
        m.swap(rank, pivot);
        let lead = m[rank];
        let inverse = inverse_mod(lead[c], p);
        for row in m.iter_mut().skip(rank + 1) {
            let factor = row[c] * inverse % p;
            for k in c..8 {
                row[k] = (row[k] + (p - factor) * lead[k]) % p;
            }
        }
        rank += 1;
    }
    8 - rank
}

/// The inverse of `a` modulo a prime `p` below 2^31.
fn inverse_mod(a: u64, p: u64) -> u64 {
    let (mut base, mut exponent, mut out) = (a % p, p - 2, 1);
    while exponent > 0 {
        if exponent & 1 == 1 {
            out = out * base % p;
        }
        base = base * base % p;
        exponent >>= 1;
    }
    out
}

/// One operand in four on the null cone sum(x_i^2) = 0 over F_32009, the rest
/// uniform. The cone point is (y, i y) for i a square root of -1.
fn mod_p_operands(p: u64) -> Vec<[u64; 8]> {
    let root = (2..p)
        .find(|r| r * r % p == p - 1)
        .expect("p = 1 mod 4 has a square root of -1");
    let mut rng = SplitMix(7);
    (0..BATCH)
        .map(|n| {
            let mut x = [0u64; 8];
            x.iter_mut()
                .for_each(|v| *v = (rng.next_f64().abs() * p as f64) as u64);
            if n % 4 == 0 {
                for k in 0..4 {
                    x[4 + k] = root * x[k] % p;
                }
            }
            x
        })
        .collect()
}

fn bench_mod_p_nullity(c: &mut Criterion) {
    let prime = OddPrime::new(32009).expect("32009 is prime");
    let p = prime.get();
    let mut negative = [[false; 8]; 8];
    for (k, row) in negative.iter_mut().enumerate() {
        for (j, sign) in row.iter_mut().enumerate() {
            let (mut a, mut b) = ([0.0; 8], [0.0; 8]);
            (a[k], b[j]) = (1.0, 1.0);
            *sign = cd_multiply(&a, &b)[k ^ j] < 0.0;
        }
    }
    let xs = mod_p_operands(p);
    let mut null = 0;
    for x in &xs {
        let folded = left_nullity_folded_mod_prime(x, prime).expect("dimension 8 folds");
        assert_eq!(
            left_nullity_generic_mod_prime(x, prime),
            Some(folded),
            "{x:?}"
        );
        assert_eq!(table_nullity8(x, &negative, p), folded, "{x:?}");
        null += usize::from(folded == 4);
    }
    assert!(null >= BATCH / 4, "the batch reaches the null cone");
    let mut group = c.benchmark_group("nullity_a3_mod_p");
    group.throughput(Throughput::Elements(BATCH as u64));
    group.bench_function("generic_rank", |bench| {
        bench.iter(|| {
            for x in &xs {
                black_box(left_nullity_generic_mod_prime(black_box(x), prime));
            }
        })
    });
    group.bench_function("table_rank", |bench| {
        bench.iter(|| {
            for x in &xs {
                black_box(table_nullity8(black_box(x), &negative, p));
            }
        })
    });
    group.bench_function("folded_norm", |bench| {
        bench.iter(|| {
            for x in &xs {
                black_box(left_nullity_folded_mod_prime(black_box(x), prime));
            }
        })
    });
    group.finish();
}

criterion_group!(benches, bench_levels, bench_nullity, bench_mod_p_nullity);
criterion_main!(benches);
