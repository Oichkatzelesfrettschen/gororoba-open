# E-027: does the flow follow the algebraic imbalance?

Evidence for claims C-675 and C-676 on the repaired lattice-Boltzmann solvers. `predictions.txt` holds the
predictions, written before the runs they concern, and their outcomes. The program is
`crates/gororoba_cli_physics/src/bin/e027_topology_v2.rs`.

## Answers

- **C-675.** The coefficient near -1 in the reports of 2026-02-13 compares the imbalance F with the viscosity nu(F)
  computed from it (this program computed both; the reports are the git blobs named by the claim). No speed enters.
  Measured in slow steady flow at lambda = 10, on 16, 32, 64 and 128 cells per axis:

  | Speed against F | 16 | 32 | 64 | 128 |
  | --- | --- | --- | --- | --- |
  | 27 regions, Pearson | +0.46 | +0.51 | +0.51 | +0.53 |
  | 27 regions, Spearman | +0.53 | +0.57 | +0.58 | +0.70 |
  | 27 regions, uniform viscosity, Pearson | +0.41 | +0.41 | +0.43 | +0.44 |
  | cell by cell, Pearson | -0.10 | -0.10 | -0.09 | -0.09 |
  | cell by cell, Spearman | +0.05 | +0.02 | +0.01 | +0.01 |
  | cell by cell, uniform viscosity, Pearson | -0.09 | -0.10 | -0.09 | -0.10 |

  The uniform viscosity gives nearly the same values, because F and the speed of the driven wave both vary along y. With
  125 regions the Pearson coefficient is between -0.24 and +0.02, and with 8 it is +0.99 or more. No setting of the
  original field comes near -1. The runs from rest with the first force measure the top speed alone.
- **Other fields.** With the same waves on randomly permuted imaginary units (90 fields) the Pearson coefficient over 27
  regions takes either sign, from -0.85 to +0.84, and follows the value at uniform viscosity. Cell by cell all lie between
  -0.17 and +0.15.
- **No sign of the algebra.** The same algebra in a basis with some e_i replaced by -e_i, and tables of random signs, give
  Pearson coefficients over 27 regions from -0.80 to +0.78, 95 percent of them between -0.60 and +0.63 (360 fields on 16 to
  64 cubed, lambda = 10), and the original field lies inside. For the excess speed it lies inside both sets in 22 of 24
  settings and outside the random one in two. The ratio of effective to mean viscosity is ordinary among the random
  tables (rank 16 to 30 percent) and among the lowest of the re-signed ones (rank 0 to 10 percent). Re-signing keeps the
  algebra, so that is a property of the standard basis. One set of waves was tested; it does not exclude an effect of the
  product in others.
- **C-676.** The top speed follows the laminar law A/(nu k^2) (1 - exp(-nu k^2 n)), k = 2 pi/N, with the mean viscosity,
  within 8.1 percent in all 32 runs. In steady flow the exponent of N is 1.97, 1.99 and 2.00. With the step counts of
  the claim (100 at 16 cubed, 500 above) and lambda = 10 it falls
  from 2.00 over 1.43 to 0.53. The 2/3 of the claim is one point of that crossover.

## What decides the flow

Let the force be A sin(ky) along x, let a = 2 <u_x sin(ky)> be its amplitude in a slow steady velocity, and let
nu_eff = A/(k^2 a). The tables give nu_eff as the mean viscosity times the ratio of a in the uniform control to a in the
full run, which removes the error of the lattice. With w = 2 cos^2(ky) and angle brackets for the mean over a periodic
grid,

    1/<w/nu>  <=  nu_eff  <=  <w nu>.

Upper bound: with D(u) the symmetric part of the velocity gradient, the steady velocity minimizes <nu |D(u)|^2> - <f u>
over velocities without divergence. The trial field a sin(ky) gives <w nu>. Lower bound: the symmetric stress with the
one entry (A/k) cos(ky) in xy and yx balances the force, and the dissipation <|T|^2/(2 nu)> of any balanced symmetric
stress T bounds the true one from above; this gives <w/nu>. Both need slow flow (no advection), a periodic box
and positive viscosity. Every run that stayed finite lies between them. Two consequences:

- Only the weighted mean of nu and of 1/nu matter for the bounds. The sign table enters through the values of F alone.
- Cells at the crests of the force hardly count, since the shear and w vanish there. Cells at its zeros carry the
  largest weight, 2.

Five of the 100 random fields at lambda = 100 on 32 and 64 cubed diverged. Their lowest viscosity is at most 1.2e-6,
where the BGK collision has almost no stability margin. Six fields with a harmonic mean as low stayed finite, so this is a
condition for the divergence and not its whole cause. The program of the run still gave rank coefficients for the
diverged flows. Those 80 entries of `correlation.csv` were set to NaN afterwards, as the program now writes them.

Refuted predictions, with the values in `predictions.txt`: V1 (the regional coefficient equals that of the control), V3 in
part, the second half of V5, V6 (the early decay follows <w nu>) and Y3 (thin cells move faster).

## Exact facts about the imbalance

- With equal weights the density is 1/2 in every dimension from 4 to 64. The reference value 3/8 of the viscosity law is
  not the value of this index. F has a mean of 0.55 and lies above 3/8 in all but a few cells (3 of 4096 at 16 cubed), so nu
  falls with F nearly everywhere. That forces a rank coefficient near -1 between F and nu.
- With unequal weights the density depends on the basis: sign changes of basis elements move the mean over the
  field between 0.41 and 0.59. It is a property of the chosen basis, not of the algebra.

## Prior work

- Guo, Zheng and Shi (2002) give the half-force shift of the velocity that the old CUDA kernels omitted; without it a
  force acts with the factor 1 - 1/(2 tau). The scheme was read in the review arXiv:1801.00504 (Eqs. 45, 49, 50).
- Harmonic and arithmetic means as bounds of an effective coefficient go back to Voigt and Reuss; the weights w for a
  single sine force are derived above.
- The laminar flow is the elementary solution of du/dt = nu u'' + A sin(ky). No source was found for N^(2/3).

## Files

| File | Content |
| --- | --- |
| `predictions.txt` | predictions with their times, and outcomes |
| `speed.csv` | top speed against the laminar law, grids 16 to 128 |
| `flow.csv` | effective viscosity, its bounds and the decay rate, one line per field |
| `correlation.csv` | regional coefficients, one line per field, region count and observable |
| `128/`, `cpu/` | the original field at 128 cubed (lambda = 10), and on the CPU solver at 32 cubed; their speed.csv holds the grids 16, and 16 and 32 |
| `other-fields/` | permuted and turned fields, and the comparison cell by cell (rows whose region count equals the grid) |
| `solver-timing.txt` | time of a CPU step, whole grid against slabs |
| `source-map.toml` | commands and digests |

## Not measured

One viscosity law was run, with waves of six fixed amplitudes. Changes of flow topology were not tested.
