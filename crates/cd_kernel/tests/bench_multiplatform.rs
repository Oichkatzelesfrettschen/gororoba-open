//! Multi-platform CD kernel benchmark for MICRO26 paper.
//!
//! Measures throughput of batch_sliding_associator_norms_f32 at each
//! power-of-two dimension from 8D to 256D. Outputs structured results
//! for cross-platform comparison.
//!
//! Run: cargo test --release -p cd_kernel -- bench_multiplatform --nocapture

use std::time::Instant;

fn random_vectors_f32(n: usize, dim: usize, seed: u64) -> Vec<Vec<f32>> {
    let mut state = seed;
    (0..n)
        .map(|_| {
            (0..dim)
                .map(|_| {
                    state = state
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    ((state >> 33) as f32) / (u32::MAX as f32) * 2.0 - 1.0
                })
                .collect()
        })
        .collect()
}

fn random_vectors_f64(n: usize, dim: usize, seed: u64) -> Vec<Vec<f64>> {
    let mut state = seed;
    (0..n)
        .map(|_| {
            (0..dim)
                .map(|_| {
                    state = state
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    ((state >> 33) as f64) / (u32::MAX as f64) * 2.0 - 1.0
                })
                .collect()
        })
        .collect()
}

#[test]
fn bench_multiplatform_f32() {
    let n = 2000;
    let warmup = 500;
    let iters = 3;

    println!("\n=== CD Kernel Multi-Platform Benchmark (f32) ===");
    println!(
        "  Vectors per run: {}, Warmup: {}, Iterations: {}",
        n, warmup, iters
    );
    println!(
        "  {:>6} {:>12} {:>12} {:>12} {:>12}",
        "Dim", "Mean (ms)", "Min (ms)", "kvec/s", "norms/run"
    );

    for &dim in &[8, 16, 32, 64, 128, 256] {
        let vectors = random_vectors_f32(n, dim, 42);

        // Warmup
        let warmup_vecs = random_vectors_f32(warmup, dim, 99);
        let _ = cd_kernel::batch_sliding_associator_norms_f32(&warmup_vecs, dim);

        // Timed runs
        let mut times_ms = Vec::new();
        for _ in 0..iters {
            let t0 = Instant::now();
            let norms = cd_kernel::batch_sliding_associator_norms_f32(&vectors, dim);
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            times_ms.push(ms);
            assert!(!norms.is_empty());
        }

        let mean_ms = times_ms.iter().sum::<f64>() / times_ms.len() as f64;
        let min_ms = times_ms.iter().cloned().fold(f64::INFINITY, f64::min);
        let kvecs = n as f64 / mean_ms;
        let norms_count = n - 2;

        println!(
            "  {:>6} {:>12.3} {:>12.3} {:>12.1} {:>12}",
            dim, mean_ms, min_ms, kvecs, norms_count
        );
    }
}

#[test]
fn bench_multiplatform_f64() {
    let n = 2000;
    let warmup = 500;
    let iters = 3;

    println!("\n=== CD Kernel Multi-Platform Benchmark (f64) ===");
    println!(
        "  Vectors per run: {}, Warmup: {}, Iterations: {}",
        n, warmup, iters
    );
    println!(
        "  {:>6} {:>12} {:>12} {:>12} {:>12}",
        "Dim", "Mean (ms)", "Min (ms)", "kvec/s", "norms/run"
    );

    for &dim in &[8, 16, 32, 64, 128, 256] {
        let vectors = random_vectors_f64(n, dim, 42);

        // Warmup
        let warmup_vecs = random_vectors_f64(warmup, dim, 99);
        let _ = cd_kernel::batch_sliding_associator_norms_dispatch(&warmup_vecs, dim, "f64");

        // Timed runs
        let mut times_ms = Vec::new();
        for _ in 0..iters {
            let t0 = Instant::now();
            let norms = cd_kernel::batch_sliding_associator_norms_dispatch(&vectors, dim, "f64");
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            times_ms.push(ms);
            assert!(!norms.is_empty());
        }

        let mean_ms = times_ms.iter().sum::<f64>() / times_ms.len() as f64;
        let min_ms = times_ms.iter().cloned().fold(f64::INFINITY, f64::min);
        let kvecs = n as f64 / mean_ms;
        let norms_count = n - 2;

        println!(
            "  {:>6} {:>12.3} {:>12.3} {:>12.1} {:>12}",
            dim, mean_ms, min_ms, kvecs, norms_count
        );
    }
}

#[test]
fn bench_multiplatform_ablation() {
    // Ablation: measure each layer's contribution by testing at different
    // vector counts to separate compute-bound from memory-bound behavior
    let dim = 32;

    println!("\n=== Ablation: Throughput vs Batch Size at 32D (f32) ===");
    println!("  {:>8} {:>12} {:>12}", "N", "ms", "kvec/s");

    for &n in &[100, 500, 1000, 2000, 5000, 10000] {
        let vectors = random_vectors_f32(n, dim, 42);
        let t0 = Instant::now();
        let _ = cd_kernel::batch_sliding_associator_norms_f32(&vectors, dim);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        let kvecs = n as f64 / ms;
        println!("  {:>8} {:>12.3} {:>12.1}", n, ms, kvecs);
    }
}

/// Left multiplication by one fixed operand through the twisted-dyadic path
/// against the dense matrix of `left_mult_operator` and the recursive product.
/// Prints, per dimension: the time to build the dim x dim matrices of L_y for 64
/// operands both ways (each allocating its matrix), and the time to apply one L_y
/// to a batch of 4096 vectors by dense matrix-vector product, by the twisted path
/// and by `cd_multiply_into`, and the same batch stored by coordinate in chunks of
/// 64 lanes, applied densely and by `apply_lanes_into`. `black_box` keeps every
/// output observed.
#[test]
fn bench_twisted_left_operator() {
    use std::hint::black_box;

    use cd_kernel::cayley_dickson::{
        cd_multiply_into, cd_multiply_workspace_len,
        twisted_dyadic::{TwistedDyadicSchedule, sedenion_schedule, trigintaduonion_schedule},
    };

    let operands = 64;
    let batch = 4096;
    let iters = 5;
    let schedule_64 = TwistedDyadicSchedule::from_masks(64, 0, 0, 0);
    println!("\n=== Twisted-dyadic left operator (f64) ===");
    println!(
        "  {:>4} {:>12} {:>12} {:>12} {:>12} {:>12} {:>12} {:>12}",
        "Dim",
        "build dense",
        "build twist",
        "apply dense",
        "apply twist",
        "apply cd",
        "lane dense",
        "lane twist"
    );
    for schedule in [
        sedenion_schedule(),
        trigintaduonion_schedule(),
        &schedule_64,
    ] {
        let dim = schedule.dim();
        let ys = random_vectors_f64(operands, dim, 7);
        let xs: Vec<f64> = random_vectors_f64(batch, dim, 11).concat();
        let mut out = vec![0.0; batch * dim];
        let mut workspace = vec![0.0; cd_multiply_workspace_len(dim)];
        let min_of = |f: &mut dyn FnMut()| -> f64 {
            (0..iters)
                .map(|_| {
                    let t0 = Instant::now();
                    f();
                    t0.elapsed().as_secs_f64() * 1e3
                })
                .fold(f64::INFINITY, f64::min)
        };
        let build_dense = min_of(&mut || {
            for y in &ys {
                black_box(cd_kernel::cayley_dickson::left_mult_operator(
                    black_box(y),
                    dim,
                ));
            }
        });
        let build_twist = min_of(&mut || {
            for y in &ys {
                black_box(schedule.left_operator(black_box(y)).matrix());
            }
        });
        let y = &ys[0];
        let dense = cd_kernel::cayley_dickson::left_mult_operator(y, dim);
        let apply_dense = min_of(&mut || {
            for (x, o) in xs.chunks_exact(dim).zip(out.chunks_exact_mut(dim)) {
                for (row, oi) in dense.chunks_exact(dim).zip(o.iter_mut()) {
                    *oi = row.iter().zip(x).map(|(a, b)| a * b).sum();
                }
            }
            black_box(&mut out);
        });
        let op = schedule.left_operator(y);
        let apply_twist = min_of(&mut || {
            op.apply_batch_into(black_box(&xs), &mut out);
            black_box(&mut out);
        });
        let apply_cd = min_of(&mut || {
            for (x, o) in xs.chunks_exact(dim).zip(out.chunks_exact_mut(dim)) {
                cd_multiply_into(y, x, o, &mut workspace);
            }
            black_box(&mut out);
        });
        // The same batch stored by coordinate in chunks of LANES vectors:
        // chunk c holds x[q * LANES + j] = coordinate q of vector c * LANES + j.
        const LANES: usize = 64;
        let mut lanes_in = vec![0.0; batch * dim];
        for (c, chunk) in lanes_in.chunks_exact_mut(LANES * dim).enumerate() {
            for j in 0..LANES {
                let v = &xs[(c * LANES + j) * dim..(c * LANES + j + 1) * dim];
                for (q, x) in v.iter().enumerate() {
                    chunk[q * LANES + j] = *x;
                }
            }
        }
        let lane_dense = min_of(&mut || {
            for (xin, o) in lanes_in
                .chunks_exact(LANES * dim)
                .zip(out.chunks_exact_mut(LANES * dim))
            {
                for (orow, lrow) in o.chunks_exact_mut(LANES).zip(dense.chunks_exact(dim)) {
                    orow.fill(0.0);
                    for (l, xrow) in lrow.iter().zip(xin.chunks_exact(LANES)) {
                        for (ov, xv) in orow.iter_mut().zip(xrow) {
                            *ov += l * xv;
                        }
                    }
                }
            }
            black_box(&mut out);
        });
        let lane_twist = min_of(&mut || {
            for (xin, o) in lanes_in
                .chunks_exact(LANES * dim)
                .zip(out.chunks_exact_mut(LANES * dim))
            {
                op.apply_lanes_into(black_box(xin), LANES, o);
            }
            black_box(&mut out);
        });
        println!(
            "  {:>4} {:>10.3}ms {:>10.3}ms {:>10.3}ms {:>10.3}ms {:>10.3}ms {:>10.3}ms {:>10.3}ms",
            dim,
            build_dense,
            build_twist,
            apply_dense,
            apply_twist,
            apply_cd,
            lane_dense,
            lane_twist
        );
    }
}

/// Lane-major time of the fixed-y three-product doubling over the stored 32D
/// schedule, in both correction forms, against the untwisted 64D schedule (64D
/// only: `from_masks` stops at 64D), the doubling over that schedule at 128D, and
/// the dense product. A batch of 4096 vectors is stored by coordinate in chunks
/// of 64 lanes; every candidate is compared with the dense lane product before
/// timing, each component to within 1e-12 of the largest dense component.
#[test]
fn bench_gauss_doubling_lanes() {
    use std::hint::black_box;

    use cd_kernel::cayley_dickson::{
        gauss_doubling::{CorrectionForm, GaussLeftOperator},
        twisted_dyadic::{TwistedDyadicSchedule, trigintaduonion_schedule},
    };

    const LANES: usize = 64;
    let batch = 4096;
    let iters = 7;
    let untwisted = TwistedDyadicSchedule::from_masks(64, 0, 0, 0);
    let stored = trigintaduonion_schedule();
    println!("\n=== Lane-major three-product doubling (f64, {LANES} lanes, {batch} vectors) ===");
    println!(
        "  {:>4} {:>11} {:>11} {:>12} {:>12} {:>12}",
        "Dim", "dense", "untwisted64", "doubling dir", "doubling shr", "mults dir/shr"
    );
    for dim in [64usize, 128] {
        let y = random_vectors_f64(1, dim, 7).remove(0);
        let xs: Vec<f64> = random_vectors_f64(batch, dim, 11).concat();
        let mut lanes_in = vec![0.0; batch * dim];
        for (c, chunk) in lanes_in.chunks_exact_mut(LANES * dim).enumerate() {
            for j in 0..LANES {
                let v = &xs[(c * LANES + j) * dim..(c * LANES + j + 1) * dim];
                for (q, x) in v.iter().enumerate() {
                    chunk[q * LANES + j] = *x;
                }
            }
        }
        let dense = cd_kernel::cayley_dickson::left_mult_operator(&y, dim);
        let run_dense = |xin: &[f64], o: &mut [f64]| {
            for (orow, lrow) in o.chunks_exact_mut(LANES).zip(dense.chunks_exact(dim)) {
                orow.fill(0.0);
                for (l, xrow) in lrow.iter().zip(xin.chunks_exact(LANES)) {
                    for (ov, xv) in orow.iter_mut().zip(xrow) {
                        *ov += l * xv;
                    }
                }
            }
        };
        let direct = GaussLeftOperator::new(stored, &y, CorrectionForm::Direct);
        let shared = GaussLeftOperator::new(stored, &y, CorrectionForm::Shared);
        let wide = GaussLeftOperator::new(&untwisted, &y, CorrectionForm::Direct);
        let mut scratch = vec![0.0; direct.scratch_len(LANES).max(wide.scratch_len(LANES))];
        let mut out = vec![0.0; batch * dim];
        let mut want = vec![0.0; LANES * dim];
        run_dense(&lanes_in[..LANES * dim], &mut want);
        let scale = want.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
        let mut got = vec![0.0; LANES * dim];
        for (name, op) in [
            ("direct", &direct),
            ("shared", &shared),
            ("over untwisted 64D", &wide),
        ] {
            op.apply_lanes_into(&lanes_in[..LANES * dim], LANES, &mut got, &mut scratch);
            for (g, w) in got.iter().zip(&want) {
                assert!((g - w).abs() <= 1e-12 * scale, "{name} at {dim}D");
            }
        }
        let min_of = |f: &mut dyn FnMut()| -> f64 {
            (0..iters)
                .map(|_| {
                    let t0 = Instant::now();
                    f();
                    t0.elapsed().as_secs_f64() * 1e3
                })
                .fold(f64::INFINITY, f64::min)
        };
        let t_dense = min_of(&mut || {
            for (xin, o) in lanes_in
                .chunks_exact(LANES * dim)
                .zip(out.chunks_exact_mut(LANES * dim))
            {
                run_dense(black_box(xin), o);
            }
            black_box(&mut out);
        });
        let mut time_op = |op: &GaussLeftOperator<'_>| {
            min_of(&mut || {
                for (xin, o) in lanes_in
                    .chunks_exact(LANES * dim)
                    .zip(out.chunks_exact_mut(LANES * dim))
                {
                    op.apply_lanes_into(black_box(xin), LANES, o, &mut scratch);
                }
                black_box(&mut out);
            })
        };
        let t_direct = time_op(&direct);
        let t_shared = time_op(&shared);
        let t_wide = time_op(&wide);
        let untwisted_cell = if dim == 64 {
            let op = untwisted.left_operator(&y);
            let t = min_of(&mut || {
                for (xin, o) in lanes_in
                    .chunks_exact(LANES * dim)
                    .zip(out.chunks_exact_mut(LANES * dim))
                {
                    op.apply_lanes_into(black_box(xin), LANES, o);
                }
                black_box(&mut out);
            });
            format!("{t:>9.3}ms")
        } else {
            format!("{t_wide:>7.3}ms*")
        };
        println!(
            "  {:>4} {:>9.3}ms {} {:>10.3}ms {:>10.3}ms {:>6}/{}",
            dim,
            t_dense,
            untwisted_cell,
            t_direct,
            t_shared,
            direct.multiplier_count(),
            shared.multiplier_count()
        );
    }
    println!("  * 128D column: doubling of the untwisted 64D schedule (no 128D schedule exists)");
}
