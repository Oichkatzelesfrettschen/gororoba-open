//! Trigintaduonion (32D) specialized operations and structures.
//!
//! Trigintaduonions represent the 32-dimensional Cayley-Dickson algebra, containing
//! 373 non-trivial subloops of orders 32, 16, 8, 4, and 2.
//!
//! Direct multiplication requires 1024 real multiplications. `mul_optimized`
//! evaluates the doubling formula `(a,b)(c,d) = (ac - d*b, da + bc*)` with the
//! Cariow 2013 16D (sedenions) schedule in each of its four sub-products, so it
//! performs 4 * 122 = 488 general real multiplications; multiplications by powers
//! of two are excluded from the count, as in Cariow's own count. Each sub-product
//! follows the schedule that
//! `C1636_Cariow2013SedenionSchedule::C1636_cariow2013_sedenion_mul_eq` proves
//! equal to the 16D Cayley-Dickson product; the basis-pair tests tie the Rust
//! transcription to that schedule. Conjugation costs only sign flips, so over the
//! reals the 32D result equals the doubling product; in f64 the two paths differ
//! by rounding only.

use super::cariow_factorization::{
    CARIOW2013_TRIGINTADUONION_DOUBLING_MULTS, cariow2013_sedenion_mul,
};

/// General real multiplications performed by [`Trigintaduonion::mul_optimized`].
pub const TRIGINTADUONION_OPTIMIZED_MULTS: usize = CARIOW2013_TRIGINTADUONION_DOUBLING_MULTS;

/// A 32-dimensional trigintaduonion.
#[derive(Clone, Copy, Debug)]
pub struct Trigintaduonion {
    pub data: [f64; 32],
}

/// Cayley-Dickson conjugate of a 16D (sedenions) half: negate every imaginary unit.
fn conjugate_16(x: &[f64; 16]) -> [f64; 16] {
    let mut out = *x;
    for value in out.iter_mut().skip(1) {
        *value = -*value;
    }
    out
}

impl Trigintaduonion {
    pub fn new(data: [f64; 32]) -> Self {
        Self { data }
    }

    pub fn zero() -> Self {
        Self { data: [0.0; 32] }
    }

    /// Multiply two Trigintaduonions using standard Cayley-Dickson doubling (1024 mults).
    ///
    /// Workspace requirement: cd_multiply_workspace_len(32) = 4*32 = 128 elements.
    pub fn mul_standard(&self, other: &Self) -> Self {
        let mut res = [0.0; 32];
        let mut workspace = [0.0; 128]; // 4 * dim = 4 * 32
        super::arith::cd_multiply_into(&self.data, &other.data, &mut res, &mut workspace);
        Self { data: res }
    }

    /// Multiply through one doubling level over the Cariow 2013 16D schedule.
    ///
    /// With `self = (a, b)` and `other = (c, d)` split into 16D halves, the
    /// result is `(ac - d*b, da + bc*)`, each of the four products evaluated by
    /// `cariow2013_sedenion_mul` (122 multiplications), 488 in total. The
    /// operand order follows `arith::cd_multiply_into`, so both paths compute
    /// the same bilinear map.
    pub fn mul_optimized(&self, other: &Self) -> Self {
        let mut a = [0.0; 16];
        let mut b = [0.0; 16];
        let mut c = [0.0; 16];
        let mut d = [0.0; 16];

        a.copy_from_slice(&self.data[0..16]);
        b.copy_from_slice(&self.data[16..32]);
        c.copy_from_slice(&other.data[0..16]);
        d.copy_from_slice(&other.data[16..32]);

        let ac = cariow2013_sedenion_mul(&a, &c);
        let d_conj_b = cariow2013_sedenion_mul(&conjugate_16(&d), &b);
        let da = cariow2013_sedenion_mul(&d, &a);
        let b_c_conj = cariow2013_sedenion_mul(&b, &conjugate_16(&c));

        let mut res = [0.0; 32];
        for i in 0..16 {
            res[i] = ac[i] - d_conj_b[i];
            res[i + 16] = da[i] + b_c_conj[i];
        }

        Self { data: res }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{prelude::*, rngs::StdRng};

    fn norm(x: &[f64; 32]) -> f64 {
        x.iter().map(|v| v * v).sum::<f64>().sqrt()
    }

    fn basis(idx: usize) -> Trigintaduonion {
        let mut t = Trigintaduonion::zero();
        t.data[idx] = 1.0;
        t
    }

    /// The product is bilinear, so agreement on all 1024 basis pairs fixes it.
    /// Every intermediate value of the Hadamard path on basis inputs is a
    /// multiple of 1/16 of magnitude at most 16, so the two paths agree exactly
    /// as real values (f64 equality, which identifies -0.0 with 0.0).
    #[test]
    fn test_mul_optimized_matches_standard_on_all_basis_pairs() {
        for i in 0..32 {
            for j in 0..32 {
                let (x, y) = (basis(i), basis(j));
                let std = x.mul_standard(&y);
                let opt = x.mul_optimized(&y);
                assert_eq!(std.data, opt.data, "basis pair e{i} * e{j}");
            }
        }
    }

    /// Small integer inputs keep every intermediate value a dyadic rational far
    /// below 2^53 in numerator, so the two paths agree exactly as real values.
    #[test]
    fn test_mul_optimized_exact_on_small_integers() {
        let mut rng = StdRng::seed_from_u64(0x32d);
        for _ in 0..256 {
            let mut x = Trigintaduonion::zero();
            let mut y = Trigintaduonion::zero();
            for k in 0..32 {
                x.data[k] = f64::from(rng.random_range(-8i32..=8));
                y.data[k] = f64::from(rng.random_range(-8i32..=8));
            }
            assert_eq!(x.mul_standard(&y).data, x.mul_optimized(&y).data);
        }
    }

    /// On seeded uniform [-1, 1) inputs the two paths differ by rounding only,
    /// and every component stays within 64 * eps * |x| * |y|. The constant is an
    /// empirical margin for this sample, not a worst-case bound over all inputs;
    /// a crude worst-case count for the Hadamard path is several hundred eps.
    #[test]
    fn test_mul_optimized_rounding_bound_on_random_inputs() {
        let mut rng = StdRng::seed_from_u64(0x1024);
        for _ in 0..1024 {
            let mut x = Trigintaduonion::zero();
            let mut y = Trigintaduonion::zero();
            for k in 0..32 {
                x.data[k] = rng.random_range(-1.0..1.0);
                y.data[k] = rng.random_range(-1.0..1.0);
            }
            let bound = 64.0 * f64::EPSILON * norm(&x.data) * norm(&y.data);
            let std = x.mul_standard(&y);
            let opt = x.mul_optimized(&y);
            for k in 0..32 {
                let diff = (std.data[k] - opt.data[k]).abs();
                assert!(
                    diff <= bound,
                    "component {k}: diff {diff:e} > bound {bound:e}"
                );
            }
        }
    }

    /// Structural count: four 16D sub-products of 122 multiplications each.
    #[test]
    fn test_mul_optimized_multiplier_count() {
        assert_eq!(TRIGINTADUONION_OPTIMIZED_MULTS, 488);
    }

    /// Wall-clock ratio of the two paths, printed for the record. The Hadamard
    /// path trades multiplications for additions, so it carries no speed claim;
    /// the bound only guards against a pathological slowdown.
    #[test]
    fn test_mul_standard_vs_optimized_timing_ratio() {
        use std::time::Instant;

        let mut a = Trigintaduonion::zero();
        let mut b = Trigintaduonion::zero();
        for i in 0..32 {
            a.data[i] = (i as f64 + 1.0) / 32.0;
            b.data[i] = (32.0 - i as f64) / 32.0;
        }

        const N: usize = 1000;
        let t0 = Instant::now();
        for _ in 0..N {
            let _ = std::hint::black_box(a.mul_standard(std::hint::black_box(&b)));
        }
        let time_std = t0.elapsed();

        let t1 = Instant::now();
        for _ in 0..N {
            let _ = std::hint::black_box(a.mul_optimized(std::hint::black_box(&b)));
        }
        let time_opt = t1.elapsed();

        let ratio = time_opt.as_secs_f64() / time_std.as_secs_f64();
        println!(
            "dim32 timing: mul_standard={:?}, mul_optimized={:?}, ratio={:.2}",
            time_std, time_opt, ratio
        );
        assert!(
            ratio < 3.0,
            "mul_optimized should not be >3x slower than mul_standard (ratio={:.2})",
            ratio
        );
    }
}
