// SPDX-License-Identifier: MIT OR Apache-2.0
//! Momentum and viscosity that each step kernel applies, against the values the host sets.
//!
//! A uniform force F on a periodic box adds F to the momentum of every cell in every step, at any
//! relaxation time. A kernel that scales the source by 1 - 1/(2 tau) without shifting the velocity
//! by F/2 adds only that part. A shear wave decays at (tau - 1/2)/3 times k squared; a kernel that
//! inverts the stored 1/tau again relaxes with 1/tau in place of tau.

use anyhow::Result;
use lbm_3d::solver::LbmSolver3D;
use lbm_3d_cuda::{LbmSolver3DCuda, Precision};
use std::f64::consts::TAU as TURN;

/// Streaming variants of the FP32 solver.
#[derive(Clone, Copy, Debug)]
enum Streaming {
    Push,
    Coarsened,
    Pull,
    Tiled,
    InPlace,
}

const STREAMING: [Streaming; 5] = [
    Streaming::Push,
    Streaming::Coarsened,
    Streaming::Pull,
    Streaming::Tiled,
    Streaming::InPlace,
];

fn select(solver: &mut LbmSolver3DCuda, streaming: Streaming) {
    solver.set_coarsening(matches!(streaming, Streaming::Coarsened));
    solver.set_pull_streaming(matches!(streaming, Streaming::Pull));
    solver.set_tiling(matches!(streaming, Streaming::Tiled));
    solver.set_aa_streaming(matches!(streaming, Streaming::InPlace));
}

fn mean_ux(solver: &mut LbmSolver3DCuda) -> Result<f64> {
    solver.sync_to_host()?;
    Ok(solver.u.iter().map(|u| f64::from(u[0])).sum::<f64>() / solver.u.len() as f64)
}

/// Momentum gained per step over the force, between two host reads.
fn momentum_gain(solver: &mut LbmSolver3DCuda, force: f64, steps: usize) -> Result<f64> {
    solver.initialize_uniform(1.0, [0.0; 3])?;
    solver.set_force_field(&vec![[force, 0.0, 0.0]; solver.n_cells()])?;
    // A step stores the velocity it reads, so the first read describes the state at rest.
    solver.evolve(1)?;
    let before = mean_ux(solver)?;
    solver.evolve(steps)?;
    Ok((mean_ux(solver)? - before) / (force * steps as f64))
}

#[test]
#[ignore = "requires admitted CUDA hardware; run explicitly with --ignored"]
fn uniform_force_adds_its_whole_momentum() -> Result<()> {
    const N: usize = 8;
    for tau in [0.55, 1.0, 2.0] {
        for mrt in [false, true] {
            for streaming in STREAMING {
                let mut solver = if mrt {
                    LbmSolver3DCuda::new_mrt(N, N, N, tau, Precision::FP32)?
                } else {
                    LbmSolver3DCuda::new(N, N, N, tau, Precision::FP32)?
                };
                select(&mut solver, streaming);
                let gain = momentum_gain(&mut solver, 1e-4, 100)?;
                println!("FP32 mrt {mrt} {streaming:?} tau {tau}: gain {gain:.5}");
                assert!(
                    (gain - 1.0).abs() < 2e-3,
                    "{streaming:?} mrt {mrt} tau {tau}: {gain}"
                );
            }
        }
        for (precision, force, steps, tolerance) in [
            (Precision::FP64, 1e-5, 100, 1e-5),
            // Eight significant bits need a force above the rounding step of a population.
            (Precision::BF16, 0.02, 4, 0.03),
        ] {
            let mut solver = LbmSolver3DCuda::new(N, N, N, tau, precision)?;
            let gain = momentum_gain(&mut solver, force, steps)?;
            println!("{precision:?} tau {tau}: gain {gain:.5}");
            assert!(
                (gain - 1.0).abs() < tolerance,
                "{precision:?} tau {tau}: {gain}"
            );
        }
        let mut worlds = LbmSolver3DCuda::new(N, N, N, tau, Precision::BF16)?;
        worlds.initialize_uniform(1.0, [0.0; 3])?;
        worlds.set_force_field(&vec![[0.02, 0.0, 0.0]; N * N * N])?;
        for _ in 0..5 {
            worlds.step_4d(2)?;
        }
        let gain = mean_ux(&mut worlds)? / (0.02 * 4.0);
        println!("BF16 4D batch tau {tau}: gain {gain:.5}");
        assert!((gain - 1.0).abs() < 0.03, "BF16 4D batch tau {tau}: {gain}");
    }
    Ok(())
}

/// A shear wave of `cells` along z in a box of 4 by 4 cells across.
#[derive(Clone, Copy)]
struct Wave {
    cells: usize,
    amplitude: f64,
    settle: usize,
    steps: usize,
}

const ACROSS: usize = 4;
const WAVE: Wave = Wave {
    cells: 32,
    amplitude: 0.05,
    settle: 10,
    steps: 20,
};

impl Wave {
    fn count(self) -> usize {
        ACROSS * ACROSS * self.cells
    }

    fn profile(self, index: usize) -> f64 {
        (TURN * (index / (ACROSS * ACROSS)) as f64 / self.cells as f64).sin()
    }

    fn solver(self, tau: f64, precision: Precision) -> Result<LbmSolver3DCuda> {
        LbmSolver3DCuda::new(ACROSS, ACROSS, self.cells, tau, precision)
    }

    fn read_amplitude(self, solver: &mut LbmSolver3DCuda) -> Result<f64> {
        solver.sync_to_host()?;
        let sum: f64 = solver
            .u
            .iter()
            .enumerate()
            .map(|(i, u)| f64::from(u[0]) * self.profile(i))
            .sum();
        Ok(2.0 * sum / self.count() as f64)
    }

    /// Viscosity from the decay of the wave.
    fn viscosity(self, solver: &mut LbmSolver3DCuda) -> Result<f64> {
        let velocity: Vec<[f64; 3]> = (0..self.count())
            .map(|i| [self.amplitude * self.profile(i), 0.0, 0.0])
            .collect();
        solver.initialize_custom(&vec![1.0; self.count()], &velocity)?;
        solver.evolve(self.settle)?;
        let start = self.read_amplitude(solver)?;
        solver.evolve(self.steps)?;
        let end = self.read_amplitude(solver)?;
        let k = TURN / self.cells as f64;
        Ok((start / end).ln() / (k * k * self.steps as f64))
    }
}

#[test]
#[ignore = "requires admitted CUDA hardware; run explicitly with --ignored"]
fn shear_wave_decays_at_the_set_viscosity() -> Result<()> {
    // The linearized lattice step decays at a multiple of the viscosity (tau - 1/2)/3 that depends
    // on tau and the wavelength: its largest transverse eigenvalue, computed apart from the kernel.
    // BF16 holds a population until its change passes half a spacing (1.2e-4 near 1/18), so its
    // wave is short and strong enough to decay by more than that per step.
    let steep = |steps| Wave {
        cells: 16,
        amplitude: 0.1,
        settle: 4,
        steps,
    };
    for (precision, tau, wave, lattice, tolerance) in [
        (Precision::FP32, 0.8, WAVE, 1.00206, 2e-3),
        (Precision::FP32, 2.0, WAVE, 0.97281, 2e-3),
        (Precision::FP64, 0.8, WAVE, 1.00206, 2e-3),
        (Precision::FP64, 2.0, WAVE, 0.97281, 2e-3),
        (Precision::BF16, 0.8, steep(32), 1.00833, 0.1),
        (Precision::BF16, 2.0, steep(6), 0.87748, 0.1),
    ] {
        let expected = (tau - 0.5) / 3.0;
        for through_field in [false, true] {
            // The constructor carries tau in one case, the viscosity field in the other.
            let base = if through_field { 1.0 } else { tau };
            let mut solver = wave.solver(base, precision)?;
            if through_field {
                solver.set_viscosity_field(&vec![expected; wave.count()])?;
            }
            let ratio = wave.viscosity(&mut solver)? / expected;
            println!("{precision:?} tau {tau} field {through_field}: {ratio:.5} of {lattice}");
            assert!(
                (ratio / lattice - 1.0).abs() < tolerance,
                "{precision:?} tau {tau}: {ratio}"
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires admitted CUDA hardware; run explicitly with --ignored"]
fn voudon_modulation_sets_tau_and_not_its_inverse() -> Result<()> {
    let mut solver = WAVE.solver(1.0, Precision::FP32)?;
    let field = solver.stream().clone_htod(&vec![1.0_f32; WAVE.count()])?;
    // tau = 1.6 (1 + 0.25) = 2, viscosity 1/2; read as 1/tau it would relax at tau = 1/2.
    solver.update_tau_from_voudon(&field, 1.6, 0.25)?;
    let nu = WAVE.viscosity(&mut solver)?;
    println!("voudon: {nu:.5} of 0.5");
    assert!((nu / (0.5 * 0.97281) - 1.0).abs() < 2e-3, "{nu}");
    Ok(())
}

/// The momentum tests hold for any velocity in the source, whose first moment is F regardless.
/// A flow with a force that varies in space also reads the second moment, u F + F u.
#[test]
#[ignore = "requires admitted CUDA hardware; run explicitly with --ignored"]
fn forced_flow_matches_the_cpu_solver() -> Result<()> {
    const N: usize = 8;
    const STEPS: usize = 20;
    const TAU: f64 = 0.7;
    let phase = |c: usize| TURN * c as f64 / N as f64;
    let force: Vec<[f64; 3]> = (0..N * N * N)
        .map(|i| {
            let [x, y, z] = [i % N, i / N % N, i / (N * N)].map(phase);
            [4e-3 * y.sin(), 4e-3 * z.cos(), 4e-3 * x.sin()]
        })
        .collect();
    for (precision, mrt, tolerance) in [
        (Precision::FP32, false, 2e-6),
        (Precision::FP32, true, 2e-6),
        (Precision::FP64, false, 1e-7),
    ] {
        let mut cpu = if mrt {
            LbmSolver3D::new_mrt(N, N, N, TAU)
        } else {
            LbmSolver3D::new(N, N, N, TAU)
        };
        cpu.initialize_uniform(1.0, [0.0; 3]);
        cpu.set_force_field(force.clone())?;
        cpu.evolve(STEPS);
        for streaming in STREAMING {
            if precision == Precision::FP64 && !matches!(streaming, Streaming::Push) {
                continue;
            }
            let mut gpu = if mrt {
                LbmSolver3DCuda::new_mrt(N, N, N, TAU, precision)?
            } else {
                LbmSolver3DCuda::new(N, N, N, TAU, precision)?
            };
            select(&mut gpu, streaming);
            gpu.initialize_uniform(1.0, [0.0; 3])?;
            gpu.set_force_field(&force)?;
            // The last step stores the velocity it reads, which is the state after STEPS.
            gpu.evolve(STEPS + 1)?;
            gpu.sync_to_host()?;
            let largest = (gpu.u.iter().flatten())
                .zip(cpu.u.iter().flatten())
                .map(|(a, b)| (f64::from(*a) - b).abs())
                .fold(0.0, f64::max);
            println!("{precision:?} mrt {mrt} {streaming:?}: largest difference {largest:.2e}");
            assert!(
                largest < tolerance,
                "{precision:?} mrt {mrt} {streaming:?}: {largest}"
            );
        }
    }
    Ok(())
}
