//! E-027 v2: does the velocity of a slow shear flow follow the imbalance of its viscosity field?
//!
//! A sedenion field gives an imbalance density F per cell and a viscosity
//! nu = nu_0 exp(-lambda (F - 3/8)^2). A shear flow u_x = U sin(2 pi y / N) runs through that
//! viscosity, held by a force or left to decay. The control has the same mean viscosity in
//! every cell, so a coefficient it shares with the full field comes from the force pattern.
//! Comparison fields move the imbalance along y, change the signs of the basis elements, or
//! replace the product signs by random ones. Other fields put the same waves on other basis
//! units, or turn the field against the force.

use anyhow::{Context, Result, ensure};
use clap::Parser;
use gororoba_algebra::construction::cayley_dickson::cd_basis_mul_sign;
use lbm_3d::solver::LbmSolver3D;
use lbm_3d_cuda::{LbmSolver3DCuda, Precision};
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use rayon::prelude::*;
use sign_imbalance::bridge::{ImbalanceViscosityBridge, SedenionField};
use sign_imbalance::spatial_correlation::{
    grid_partition_3d, pearson_correlation, regional_means, spearman_correlation,
    velocity_magnitude_field,
};
use std::cmp::Ordering;
use std::f64::consts::TAU as TURN;
use std::path::{Path, PathBuf};

const DIM: usize = 16;
const NU_BASE: f64 = 1.0 / 3.0;
/// Speed of the slow runs; at 0.002 the Mach number is 0.0035.
const SLOW: f64 = 2e-3;
/// Force amplitude and step counts of the runs of 2026-02-13.
const FIRST_FORCE: f64 = 5e-4;

#[derive(Parser, Debug)]
#[command(name = "e027-topology-v2")]
#[command(about = "E-027 v2: velocity of a slow shear flow against the imbalance of its viscosity")]
struct Args {
    /// Grid sizes per axis of the correlation runs
    #[arg(long, value_delimiter = ',', default_value = "16,32,64")]
    grids: Vec<usize>,

    /// Grid sizes per axis of the speed runs
    #[arg(long, value_delimiter = ',', default_value = "16,32,64,128")]
    speed_grids: Vec<usize>,

    /// Coupling strengths of the correlation runs
    #[arg(long, value_delimiter = ',', default_value = "1,10,100")]
    lambdas: Vec<f64>,

    /// Re-signed and random fields, each, up to 32 cells per axis; larger grids take a quarter
    #[arg(long, default_value = "80")]
    surrogates: usize,

    /// Fields with the waves on randomly permuted imaginary units; above 0 also the two turned fields
    #[arg(long, default_value = "0")]
    permuted: usize,

    /// Compare cell by cell too, as one region per cell
    #[arg(long)]
    cells: bool,

    /// Seed of the comparison fields
    #[arg(long, default_value = "20261226")]
    seed: u64,

    /// Run the flows on the CPU solver
    #[arg(long)]
    cpu: bool,

    /// Output directory
    #[arg(long, default_value = "data/e027/v2-velocity")]
    out_dir: PathBuf,
}

/// Sedenion field of the runs of 2026-02-13: waves in six components and noise in all.
fn sedenion_field(n: usize) -> SedenionField {
    let mut field = SedenionField::uniform(n, n, n);
    let mut state = 42_u64;
    let mut noise = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state as f64) / (u64::MAX as f64) * 2.0 - 1.0
    };
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                let s = field.get_mut(x, y, z);
                let [xn, yn, zn] = [x, y, z].map(|c| c as f64 / n as f64);
                s[1] = 0.3 * (TURN * xn).sin();
                s[3] = 0.2 * (TURN * 2.0 * yn).cos();
                s[5] = 0.15 * (TURN * xn + TURN * zn).sin();
                s[7] = 0.15 * zn;
                s[9] = 0.1 * (TURN * 3.0 * xn).cos();
                s[11] = 0.1 * (TURN * yn * 2.0).sin();
                for component in s.iter_mut() {
                    *component += 0.05 * noise();
                }
            }
        }
    }
    field
}

/// The field with its imaginary components on randomly permuted units.
fn permuted_field(field: &SedenionField, rng: &mut ChaCha8Rng) -> SedenionField {
    let mut order: [usize; DIM] = std::array::from_fn(|i| i);
    for i in (2..DIM).rev() {
        order.swap(i, rng.random_range(1..=i));
    }
    let mut permuted = field.clone();
    for s in &mut permuted.data {
        let source = *s;
        *s = std::array::from_fn(|i| source[order[i]]);
    }
    permuted
}

/// The field with its axes turned: the value at (x, y, z) moves to (z, x, y), `turns` times.
fn turned(n: usize, field: &[f64], turns: usize) -> Vec<f64> {
    (0..turns).fold(field.to_vec(), |field, _| {
        (0..field.len())
            .map(|cell| field[(cell % n * n + cell / (n * n)) * n + cell / n % n])
            .collect()
    })
}

/// Signs of a multiplication table whose first row and column are those of a unit.
type Table = [[i32; DIM]; DIM];

fn algebra_table() -> Table {
    std::array::from_fn(|i| std::array::from_fn(|j| cd_basis_mul_sign(DIM, i, j)))
}

/// The same algebra in the basis s_i e_i with s_0 = 1.
fn resigned_table(rng: &mut ChaCha8Rng) -> Table {
    let table = algebra_table();
    let s: [i32; DIM] = std::array::from_fn(|i| if i > 0 && rng.random::<bool>() { -1 } else { 1 });
    std::array::from_fn(|i| std::array::from_fn(|j| table[i][j] * s[i] * s[j] * s[i ^ j]))
}

/// Random signs with e_i e_j = -e_j e_i, as in the algebra.
fn random_table(rng: &mut ChaCha8Rng) -> Table {
    let upper: [[bool; DIM]; DIM] = std::array::from_fn(|_| std::array::from_fn(|_| rng.random()));
    let sign = |positive: bool| if positive { 1 } else { -1 };
    std::array::from_fn(|i| {
        std::array::from_fn(|j| match i.cmp(&j) {
            _ if i == 0 || j == 0 => 1,
            Ordering::Equal => -1,
            Ordering::Less => sign(upper[i][j]),
            Ordering::Greater => -sign(upper[j][i]),
        })
    })
}

/// Weighted share of index triples i < j < k with negative sign product.
fn imbalance(field: &SedenionField, table: &Table) -> Vec<f64> {
    let mut triples = Vec::new();
    for i in 0..DIM {
        for j in i + 1..DIM {
            for k in j + 1..DIM {
                let negative = table[i][j] * table[j][k] * table[i][k] < 0;
                triples.push((i, j, k, negative));
            }
        }
    }
    field
        .data
        .par_iter()
        .map(|s| {
            let (mut negative, mut total) = (0.0, 0.0);
            for &(i, j, k, is_negative) in &triples {
                let weight = (s[i] * s[j] * s[k]).abs();
                total += weight;
                if is_negative {
                    negative += weight;
                }
            }
            negative / total
        })
        .collect()
}

/// What drives the shear flow.
#[derive(Clone, Copy)]
enum Drive {
    /// Force A sin(ky) from the start speed U sin(ky).
    Force { force: f64, start: f64 },
    /// No force.
    Decay { start: f64 },
}

struct Flow {
    n: usize,
    cpu: bool,
}

impl Flow {
    fn wavenumber(&self) -> f64 {
        TURN / self.n as f64
    }

    fn row(&self, cell: usize) -> usize {
        cell / self.n % self.n
    }

    fn wave(&self, amplitude: f64) -> Vec<[f64; 3]> {
        (0..self.n.pow(3))
            .map(|cell| {
                let phase = self.wavenumber() * self.row(cell) as f64;
                [amplitude * phase.sin(), 0.0, 0.0]
            })
            .collect()
    }

    /// Velocity after each of the step counts; it includes half the force of the step.
    fn run(&self, viscosity: &[f64], drive: Drive, stops: &[usize]) -> Result<Vec<Vec<[f64; 3]>>> {
        let n = self.n;
        let (force, start) = match drive {
            Drive::Force { force, start } => (force, start),
            Drive::Decay { start } => (0.0, start),
        };
        let (density, velocity) = (vec![1.0; n.pow(3)], self.wave(start));
        let force_field = self.wave(force);
        let mut done = 0;
        let mut fields = Vec::new();
        let mut keep = |u: Vec<[f64; 3]>| {
            fields.push(
                u.iter()
                    .zip(&force_field)
                    .map(|(u, f)| [u[0] + 0.5 * f[0], u[1], u[2]])
                    .collect(),
            );
        };
        if self.cpu {
            let mut solver = LbmSolver3D::new(n, n, n, 1.0);
            solver
                .set_viscosity_field(viscosity.iter().map(|nu| 3.0 * nu + 0.5).collect())
                .map_err(|e| anyhow::anyhow!("viscosity field: {e:?}"))?;
            solver.rho = density;
            solver.u = velocity;
            solver.reinitialize_from_macroscopic();
            if force != 0.0 {
                solver
                    .set_force_field(force_field.clone())
                    .map_err(|e| anyhow::anyhow!("force field: {e:?}"))?;
            }
            for &stop in stops {
                solver.evolve(stop - done);
                done = stop;
                keep(solver.u.clone());
            }
        } else {
            let mut solver = LbmSolver3DCuda::new(n, n, n, 1.0, Precision::FP64)?;
            solver.set_viscosity_field(viscosity)?;
            solver.initialize_custom(&density, &velocity)?;
            if force != 0.0 {
                solver.set_force_field(&force_field)?;
            }
            for &stop in stops {
                // A step stores the velocity it reads, so one step more shows the state at the stop.
                solver.evolve(stop + 1 - done)?;
                done = stop + 1;
                solver.sync_to_host()?;
                keep(solver.u.iter().map(|u| u.map(f64::from)).collect());
            }
        }
        Ok(fields)
    }

    /// Amplitude of sin(ky) in the x velocity.
    fn amplitude(&self, u: &[[f64; 3]]) -> f64 {
        let sum: f64 = u
            .iter()
            .enumerate()
            .map(|(cell, u)| u[0] * (self.wavenumber() * self.row(cell) as f64).sin())
            .sum();
        2.0 * sum / u.len() as f64
    }

    /// Central difference of the x velocity along y, signed by the shear of the wave.
    fn shear(&self, u: &[[f64; 3]]) -> Vec<f64> {
        let n = self.n;
        (0..u.len())
            .map(|cell| {
                let y = self.row(cell);
                let base = cell - y * n;
                let slope = u[base + (y + 1) % n * n][0] - u[base + (y + n - 1) % n * n][0];
                0.5 * slope * (self.wavenumber() * y as f64).cos().signum()
            })
            .collect()
    }

    /// Steps after which exp(-nu k^2 t) falls to exp(-folds).
    fn steps(&self, viscosity: f64, folds: f64) -> usize {
        (folds / (viscosity * self.wavenumber().powi(2))).ceil() as usize
    }

    /// Bounds 1/<w/nu> and <w nu> on the effective viscosity of slow flow, w = 2 cos^2(ky).
    fn bounds(&self, viscosity: &[f64]) -> (f64, f64) {
        let (mut compliance, mut resistance) = (0.0, 0.0);
        for (cell, nu) in viscosity.iter().enumerate() {
            let weight = 2.0 * (self.wavenumber() * self.row(cell) as f64).cos().powi(2);
            compliance += weight / nu;
            resistance += weight * nu;
        }
        let cells = viscosity.len() as f64;
        (cells / compliance, resistance / cells)
    }
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

fn difference(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(a, b)| a - b).collect()
}

/// Pearson and Spearman coefficients; both are NaN when a value is not finite, since a rank
/// exists for any order a diverged flow leaves.
fn coefficients(a: &[f64], b: &[f64]) -> [f64; 2] {
    if a.iter().chain(b).all(|value| value.is_finite()) {
        [pearson_correlation(a, b), spearman_correlation(a, b)]
    } else {
        [f64::NAN; 2]
    }
}

/// Share of the grid shifts of the imbalance whose |r| with the observable reaches the measured one.
fn shift_p_value(
    n: usize,
    n_sub: usize,
    imbalance: &[f64],
    observable: &[f64],
    rng: &mut ChaCha8Rng,
) -> f64 {
    const SHIFTS: usize = 999;
    let regions = grid_partition_3d(n, n, n, n_sub);
    let observed = regional_means(observable, &regions, n, n);
    let coefficient = |field: &[f64]| {
        pearson_correlation(&regional_means(field, &regions, n, n), &observed).abs()
    };
    let measured = coefficient(imbalance);
    let shifts: Vec<[usize; 3]> = (0..SHIFTS)
        .map(|_| std::array::from_fn(|_| rng.random_range(0..n)))
        .collect();
    let reached = shifts
        .par_iter()
        .filter(|&&shift| coefficient(&shifted(n, imbalance, shift)) >= measured)
        .count();
    (reached + 1) as f64 / (SHIFTS + 1) as f64
}

/// The field moved by a periodic shift along x, y and z.
fn shifted(n: usize, field: &[f64], shift: [usize; 3]) -> Vec<f64> {
    (0..field.len())
        .map(|cell| {
            let at = [cell % n, cell / n % n, cell / (n * n)];
            let from: [usize; 3] = std::array::from_fn(|axis| (at[axis] + n - shift[axis]) % n);
            field[from[2] * n * n + from[1] * n + from[0]]
        })
        .collect()
}

struct Tables {
    flow: csv::Writer<std::fs::File>,
    correlation: csv::Writer<std::fs::File>,
}

/// One imbalance field at one coupling: forced and decaying runs against the uniform control.
struct Case<'a> {
    flow: &'a Flow,
    kind: &'a str,
    index: usize,
    lambda: f64,
    imbalance: &'a [f64],
    cells: bool,
}

impl Case<'_> {
    fn write(&self, tables: &mut Tables, rng: &mut ChaCha8Rng) -> Result<()> {
        let flow = self.flow;
        let n = flow.n;
        let bridge = ImbalanceViscosityBridge::new(DIM);
        let viscosity = bridge.imbalance_to_viscosity(self.imbalance, NU_BASE, self.lambda);
        let nu = mean(&viscosity);
        let uniform = vec![nu; viscosity.len()];
        let (lower, upper) = flow.bounds(&viscosity);

        // The run starts on the steady flow of the control, so only the difference has to settle.
        let k2 = flow.wavenumber().powi(2);
        let drive = Drive::Force {
            force: SLOW * nu * k2,
            start: SLOW,
        };
        let settle = [flow.steps(nu, 8.0)];
        let last = |mut fields: Vec<Vec<[f64; 3]>>| fields.pop().context("no field");
        let full = last(flow.run(&viscosity, drive, &settle)?)?;
        let control = last(flow.run(&uniform, drive, &settle)?)?;
        // The control removes the finite-wavelength factor of the lattice.
        let effective = nu * flow.amplitude(&control) / flow.amplitude(&full);

        // Decay from 0.02 to 0.12 of an e-fold: after the start, before the shape changes.
        let window = [flow.steps(nu, 0.02), flow.steps(nu, 0.12)];
        let decay = Drive::Decay { start: SLOW };
        let rate = |fields: Vec<Vec<[f64; 3]>>| {
            (flow.amplitude(&fields[0]) / flow.amplitude(&fields[1])).ln()
        };
        let decaying = nu * rate(flow.run(&viscosity, decay, &window)?)
            / rate(flow.run(&uniform, decay, &window)?);

        let head = [
            n.to_string(),
            self.kind.to_string(),
            self.index.to_string(),
            format!("{}", self.lambda),
        ];
        tables.flow.write_record(head.iter().cloned().chain([
            settle[0].to_string(),
            format!("{:.6}", mean(self.imbalance)),
            format!("{nu:.8}"),
            format!("{lower:.8}"),
            format!("{effective:.8}"),
            format!("{decaying:.8}"),
            format!("{upper:.8}"),
        ]))?;
        tables.flow.flush()?;

        let speed = velocity_magnitude_field(&full);
        let control_speed = velocity_magnitude_field(&control);
        let excess_speed = difference(&speed, &control_speed);
        let excess_shear = difference(&flow.shear(&full), &flow.shear(&control));
        for n_sub in [2, 3, 4, 5].into_iter().chain(self.cells.then_some(n)) {
            let regions = grid_partition_3d(n, n, n, n_sub);
            let regional = |field: &[f64]| regional_means(field, &regions, n, n);
            let source = regional(self.imbalance);
            for (name, against, observable) in [
                ("speed", &source, &speed),
                ("control speed", &source, &control_speed),
                ("excess speed", &source, &excess_speed),
                ("excess shear", &source, &excess_shear),
                (
                    "excess shear against viscosity",
                    &regional(&viscosity),
                    &excess_shear,
                ),
            ] {
                let values = regional(observable);
                let [pearson, spearman] = coefficients(against, &values);
                let p = if self.kind == "algebra" && n_sub < n && !name.contains("viscosity") {
                    let p = shift_p_value(n, n_sub, self.imbalance, observable, rng);
                    format!("{p:.3}")
                } else {
                    String::new()
                };
                tables
                    .correlation
                    .write_record(head.iter().cloned().chain([
                        n_sub.to_string(),
                        name.to_string(),
                        format!("{pearson:.6}"),
                        format!("{spearman:.6}"),
                        p,
                    ]))?;
            }
        }
        tables.correlation.flush()?;
        Ok(())
    }
}

fn correlation_runs(args: &Args) -> Result<()> {
    let writer = |name: &str| csv::Writer::from_path(args.out_dir.join(name));
    let mut tables = Tables {
        flow: writer("flow.csv")?,
        correlation: writer("correlation.csv")?,
    };
    let head = ["grid", "field", "index", "lambda"];
    tables.flow.write_record(head.iter().chain(&[
        "steps",
        "mean_imbalance",
        "mean_viscosity",
        "lower_bound",
        "effective_viscosity",
        "decay_viscosity",
        "upper_bound",
    ]))?;
    tables.correlation.write_record(head.iter().chain(&[
        "n_sub",
        "observable",
        "pearson_r",
        "spearman_r",
        "shift_p",
    ]))?;

    let mut rng = ChaCha8Rng::seed_from_u64(args.seed);
    for &n in &args.grids {
        let flow = Flow { n, cpu: args.cpu };
        let field = sedenion_field(n);
        let algebra = imbalance(&field, &algebra_table());
        let library = field.local_imbalance_density_par(DIM);
        ensure!(
            algebra
                .iter()
                .zip(&library)
                .all(|(a, b)| (a - b).abs() < 1e-12),
            "the imbalance here differs from the library's"
        );
        let count = args.surrogates / if n > 32 { 4 } else { 1 };
        let mut fields = vec![("algebra", 0, algebra.clone())];
        // Without comparison sets only the original field runs.
        let shifts = if args.surrogates > 0 { n } else { 0 };
        for y in (0..shifts).step_by((n / 32).max(1)).skip(1) {
            fields.push(("shifted", y, shifted(n, &algebra, [0, y, 0])));
        }
        for index in 0..count {
            fields.push((
                "re-signed",
                index,
                imbalance(&field, &resigned_table(&mut rng)),
            ));
            fields.push(("random", index, imbalance(&field, &random_table(&mut rng))));
        }
        for index in 0..args.permuted {
            let permuted = permuted_field(&field, &mut rng);
            fields.push(("permuted", index, imbalance(&permuted, &algebra_table())));
        }
        for turns in (1..3).take(if args.permuted > 0 { 2 } else { 0 }) {
            fields.push(("turned", turns, turned(n, &algebra, turns)));
        }
        for &lambda in &args.lambdas {
            for (kind, index, imbalance) in &fields {
                // The comparison sets run at the couplings with a visible effect.
                if *kind == "algebra" || lambda >= 10.0 {
                    let case = Case {
                        flow: &flow,
                        kind,
                        index: *index,
                        lambda,
                        imbalance,
                        cells: args.cells,
                    };
                    case.write(&mut tables, &mut rng)?;
                }
            }
            println!("grid {n} lambda {lambda}: {} fields", fields.len());
        }
    }
    Ok(())
}

/// Top speed against grid size: the setting of 2026-02-13, then steady flow at one small force.
fn speed_runs(args: &Args) -> Result<()> {
    let mut table = csv::Writer::from_path(args.out_dir.join("speed.csv"))?;
    table.write_record([
        "grid",
        "setting",
        "lambda",
        "mean_viscosity",
        "force",
        "steps",
        "max_speed",
        "uniform_law",
    ])?;
    for &n in &args.speed_grids {
        let flow = Flow { n, cpu: args.cpu };
        let imbalance = sedenion_field(n).local_imbalance_density_par(DIM);
        let bridge = ImbalanceViscosityBridge::new(DIM);
        let first_steps = if n <= 16 { 100 } else { 500 };
        for (setting, lambda) in [
            ("first", 0.5),
            ("first", 1.0),
            ("first", 1.5),
            ("first", 2.0),
            ("first", 3.0),
            ("first", 5.0),
            ("first", 10.0),
            ("steady", 10.0),
        ] {
            let viscosity = bridge.imbalance_to_viscosity(&imbalance, NU_BASE, lambda);
            let nu = mean(&viscosity);
            let (force, steps) = if setting == "first" {
                (FIRST_FORCE, first_steps)
            } else {
                (1e-6, flow.steps(nu, 8.0))
            };
            let fields = flow.run(&viscosity, Drive::Force { force, start: 0.0 }, &[steps])?;
            let top = velocity_magnitude_field(&fields[0])
                .into_iter()
                .fold(0.0, f64::max);
            let rate = nu * flow.wavenumber().powi(2);
            let law = force / rate * (1.0 - (-rate * steps as f64).exp());
            table.write_record([
                n.to_string(),
                setting.to_string(),
                lambda.to_string(),
                format!("{nu:.8}"),
                format!("{force:e}"),
                steps.to_string(),
                format!("{top:.8}"),
                format!("{law:.8}"),
            ])?;
        }
        table.flush()?;
        println!("speed at grid {n} done");
    }
    Ok(())
}

fn prepare(out_dir: &Path) -> Result<()> {
    std::fs::create_dir_all(out_dir).with_context(|| format!("create {}", out_dir.display()))
}

fn main() -> Result<()> {
    let args = Args::parse();
    prepare(&args.out_dir)?;
    speed_runs(&args)?;
    correlation_runs(&args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_diverged_flow_has_no_rank_coefficient() {
        let source = [0.1, 0.2, 0.3, 0.4];
        assert_eq!(coefficients(&source, &[1.0, 2.0, 3.0, 4.0]), [1.0, 1.0]);
        let diverged = coefficients(&source, &[1.0, f64::NAN, 3.0, 4.0]);
        assert!(diverged.iter().all(|value| value.is_nan()));
    }
}
