// SPDX-License-Identifier: MIT
//! Coupling sweep with a known oscillation in the detector window.
//!
//! A standing sound wave of one wavelength along x makes the kinetic energy oscillate at
//! 2 c_s / N cycles per step. A sample every 3 N / 16 steps puts that at 0.2165 cycles per sample,
//! inside the window around 1 - phi^(-1/2). A second interval of 5 N / 32 steps separates a line of
//! the flow, which keeps its cycles per step, from an alias, which does not.

use anyhow::{Context, Result, ensure};
use lbm_3d::solver::LbmSolver3D;
use sign_imbalance::bridge::{ImbalanceViscosityBridge, SedenionField, ViscosityCouplingModel};
use spectral_core::ghost_spectral::{
    ALIASED_GHOST_FREQ, FREQ_TOL, check_ghost, check_ghost_rigorous, compute_power_spectrum,
    find_peaks,
};
use std::path::PathBuf;

/// Coupling strengths of the sweep (lambda in the Kubo model).
pub(crate) const COUPLING_VALUES: [f64; 8] = [0.0, 0.1, 0.2, 0.3, 0.375, 0.5, 0.75, 1.0];

/// Stored kinetic energies between two samples of the analysis; one is stored every N / 32 steps.
const SAMPLE_STRIDES: [usize; 2] = [5, 6];
/// Stored intervals per run: 101 samples at the longer stride and 121 at the shorter.
const TRACE_LENGTH: usize = 600;

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Grid resolution (N for NxNxN), a multiple of 32
    #[arg(long, default_value_t = 64)]
    res: usize,
    #[arg(long, default_value_t = 0.55)]
    tau: f64,
    /// Amplitude of the Kolmogorov force F_x = A sin(4 pi z / N)
    #[arg(long, default_value_t = 3.6e-5)]
    force: f64,
    /// Velocity amplitude of the standing sound wave
    #[arg(long, default_value_t = 0.01)]
    wave: f64,
    /// Run the setup without a force on the FP32 CUDA solver in place of the CPU sweep
    #[cfg(feature = "gpu")]
    #[arg(long)]
    cuda: bool,
    #[arg(long)]
    out_dir: PathBuf,
}

/// Sinusoidal Sedenion field whose sign imbalance modulates the viscosity.
pub(crate) fn generate_sedenion_field(
    nx: usize,
    ny: usize,
    nz: usize,
    wavelength: f64,
) -> SedenionField {
    let mut field = SedenionField::uniform(nx, ny, nz);
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let s = field.get_mut(x, y, z);
                let px = x as f64 / nx as f64 - 0.5;
                let py = y as f64 / ny as f64 - 0.5;
                let pz = z as f64 / nz as f64 - 0.5;
                for (i, si) in s.iter_mut().enumerate() {
                    let phase = i as f64 * std::f64::consts::FRAC_PI_8;
                    let kx = phase.sin();
                    let ky = phase.cos();
                    let kz = (phase * 1.3).sin();
                    let dot = px * kx + py * ky + pz * kz;
                    *si = (dot * wavelength).sin();
                }
            }
        }
    }
    field
}

/// Viscosity of the coupling sweep: constant at zero coupling, else exponential in the imbalance.
pub(crate) fn coupled_viscosity(
    bridge: &ImbalanceViscosityBridge,
    imbalance: &[f64],
    nu_base: f64,
    coupling: f64,
) -> Vec<f64> {
    let model = if coupling == 0.0 {
        ViscosityCouplingModel::Constant { nu_base }
    } else {
        ViscosityCouplingModel::Exponential {
            nu_base,
            lambda: coupling * 10.0,
        }
    };
    let mut viscosity = bridge.imbalance_to_viscosity_model(imbalance, &model);
    for nu in &mut viscosity {
        *nu = nu.clamp(0.001, 0.5);
    }
    viscosity
}

struct Setup {
    name: &'static str,
    drift: f64,
    wave: f64,
    force: f64,
}

/// Velocity of the start: a uniform drift and the standing wave along x.
fn start_velocity(n: usize, setup: &Setup) -> Vec<[f64; 3]> {
    let turn = 2.0 * std::f64::consts::PI / n as f64;
    (0..n * n * n)
        .map(|idx| {
            let wave = setup.wave * (turn * (idx % n) as f64).sin();
            [setup.drift + wave, 0.0, 0.0]
        })
        .collect()
}

fn kinetic_energy(solver: &LbmSolver3D) -> f64 {
    let sum: f64 = solver
        .rho
        .iter()
        .zip(&solver.u)
        .map(|(rho, u)| rho * (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]))
        .sum();
    sum / solver.rho.len() as f64
}

fn run_trace(args: &Args, setup: &Setup, viscosity: &[f64]) -> Result<Vec<f64>> {
    let n = args.res;
    let turn = 2.0 * std::f64::consts::PI / n as f64;
    let mut solver = LbmSolver3D::new(n, n, n, args.tau);
    solver.set_viscosity_field(viscosity.iter().map(|nu| 0.5 + 3.0 * nu).collect())?;
    solver.rho.fill(1.0);
    solver.u = start_velocity(n, setup);
    solver.reinitialize_from_macroscopic();
    if setup.force != 0.0 {
        let force = (0..n * n * n)
            .map(|idx| {
                let z = (idx / (n * n)) as f64;
                [setup.force * (2.0 * turn * z).sin(), 0.0, 0.0]
            })
            .collect();
        solver.set_force_field(force)?;
    }
    let mut trace = vec![kinetic_energy(&solver)];
    for _ in 0..TRACE_LENGTH {
        for _ in 0..n / 32 {
            // Both phases cover the whole grid: evolve() streams a z slab of a large grid
            // before the next slab has collided.
            solver
                .phase1_collision()
                .and_then(|()| solver.phase2_streaming())
                .map_err(|err| anyhow::anyhow!("{err:?}"))?;
        }
        trace.push(kinetic_energy(&solver));
    }
    ensure!(
        trace.iter().all(|ke| ke.is_finite()),
        "{} diverged",
        setup.name
    );
    Ok(trace)
}

#[cfg(feature = "gpu")]
fn run_trace_cuda(args: &Args, setup: &Setup, viscosity: &[f64]) -> Result<Vec<f64>> {
    use lbm_3d_cuda::{LbmSolver3DCuda, Precision};
    ensure!(setup.force == 0.0, "the CUDA lane runs without a force");
    let n = args.res;
    let mut solver = LbmSolver3DCuda::new(n, n, n, args.tau, Precision::FP32)?;
    solver.set_viscosity_field(viscosity)?;
    solver.initialize_custom(&vec![1.0; n * n * n], &start_velocity(n, setup))?;
    let mut trace = Vec::with_capacity(TRACE_LENGTH + 1);
    for sample in 0..=TRACE_LENGTH {
        // A step stores the density and velocity it reads, before its collision: after k + 1
        // steps the host fields describe step k.
        solver.evolve(if sample == 0 { 1 } else { n / 32 })?;
        let sum: f64 = solver
            .rho
            .iter()
            .zip(&solver.u)
            .map(|(rho, u)| f64::from(*rho) * u.iter().map(|c| f64::from(*c).powi(2)).sum::<f64>())
            .sum();
        trace.push(sum / (n * n * n) as f64);
    }
    ensure!(
        trace.iter().all(|ke| ke.is_finite()),
        "{} diverged",
        setup.name
    );
    Ok(trace)
}

pub fn run(args: Args) -> Result<()> {
    ensure!(
        args.res >= 32 && args.res.is_multiple_of(32),
        "the grid resolution must be a multiple of 32"
    );
    ensure!(
        args.tau.is_finite() && args.tau > 0.5,
        "tau must be finite and greater than 0.5"
    );
    std::fs::create_dir_all(&args.out_dir).context("output directory")?;
    let n = args.res;
    #[cfg(feature = "gpu")]
    let on_cuda = args.cuda;
    #[cfg(not(feature = "gpu"))]
    let on_cuda = false;
    let bridge = ImbalanceViscosityBridge::new(16);
    let imbalance = generate_sedenion_field(n, n, n, 10.0).local_imbalance_density_par(16);
    let setups = [
        Setup {
            name: "force",
            drift: 0.01,
            wave: 0.0,
            force: args.force,
        },
        Setup {
            name: "wave",
            drift: 0.0,
            wave: args.wave,
            force: 0.0,
        },
        Setup {
            name: "wave-force",
            drift: 0.0,
            wave: args.wave,
            force: args.force,
        },
    ];
    let mut summary = csv::Writer::from_path(args.out_dir.join("summary.csv"))?;
    summary.write_record([
        "setup",
        "coupling",
        "mean_viscosity",
        "mean_force_factor",
        "sample_interval",
        "window_power",
        "window_freq",
        "strongest_freq",
        "corrected_snr",
        "p_fdr",
        "verdict",
        "ten_peak_flag",
        "final_ke",
    ])?;
    let mut traces = csv::Writer::from_path(args.out_dir.join("traces.csv"))?;
    traces.write_record(["setup", "coupling", "step", "kinetic_energy"])?;
    for coupling in COUPLING_VALUES {
        let viscosity = coupled_viscosity(&bridge, &imbalance, (args.tau - 0.5) / 3.0, coupling);
        let cells = viscosity.len() as f64;
        let mean_viscosity = viscosity.iter().sum::<f64>() / cells;
        let mean_force_factor = viscosity
            .iter()
            .map(|nu| 1.0 - 0.5 / (0.5 + 3.0 * nu))
            .sum::<f64>()
            / cells;
        let selected = setups
            .iter()
            .filter(|setup| !on_cuda || setup.force == 0.0)
            .collect::<Vec<_>>();
        #[cfg(feature = "gpu")]
        let run_one = if on_cuda { run_trace_cuda } else { run_trace };
        #[cfg(not(feature = "gpu"))]
        let run_one = run_trace;
        let results = std::thread::scope(|scope| {
            let runs: Vec<_> = selected
                .iter()
                .map(|setup| scope.spawn(|| run_one(&args, setup, &viscosity)))
                .collect();
            runs.into_iter()
                .map(|run| {
                    run.join()
                        .unwrap_or_else(|_| Err(anyhow::anyhow!("a run panicked")))
                })
                .collect::<Result<Vec<_>>>()
        })?;
        for (setup, trace) in selected.into_iter().zip(results) {
            for (i, ke) in trace.iter().enumerate() {
                traces.write_record([
                    setup.name.to_string(),
                    format!("{coupling:.3}"),
                    (i * n / 32).to_string(),
                    format!("{ke:.17e}"),
                ])?;
            }
            for stride in SAMPLE_STRIDES {
                let interval = stride * n / 32;
                let samples: Vec<f64> = trace.iter().step_by(stride).copied().collect();
                let (freqs, power) = compute_power_spectrum(&samples);
                let (window_freq, window_power) = freqs
                    .iter()
                    .zip(&power)
                    .filter(|(f, _)| (*f - ALIASED_GHOST_FREQ).abs() < FREQ_TOL)
                    .map(|(f, p)| (*f, *p))
                    .max_by(|a, b| a.1.total_cmp(&b.1))
                    .context("no bin in the window")?;
                let peaks = find_peaks(&freqs, &power, 10);
                let test = check_ghost_rigorous(&samples, ALIASED_GHOST_FREQ, FREQ_TOL, 0.05);
                summary.write_record([
                    setup.name.to_string(),
                    format!("{coupling:.3}"),
                    format!("{mean_viscosity:.6e}"),
                    format!("{mean_force_factor:.6}"),
                    interval.to_string(),
                    format!("{window_power:.6e}"),
                    format!("{window_freq:.6}"),
                    peaks
                        .first()
                        .map_or_else(|| "none".to_string(), |p| format!("{:.6}", p.freq)),
                    format!("{:.4e}", test.corrected_snr),
                    format!("{:.4e}", test.p_fdr),
                    test.verdict.to_string(),
                    check_ghost(&peaks).is_some().to_string(),
                    format!("{:.6e}", trace.last().copied().unwrap_or(f64::NAN)),
                ])?;
            }
            summary.flush()?;
            println!("{} coupling {coupling:.3} done", setup.name);
        }
    }
    traces.flush()?;
    Ok(())
}
