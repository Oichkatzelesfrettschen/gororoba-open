# E-027: does the flow follow the algebraic imbalance?

Evidence for claims C-675 and C-676 on the repaired lattice-Boltzmann solvers. `predictions.txt` holds the
predictions, written before the runs they concern, and their outcomes. The program is
`crates/gororoba_cli_physics/src/bin/e027_topology_v2.rs`.

## Answers

- **C-675.** The coefficient near -1 in the reports of 2026-02-13 compares the imbalance F with the viscosity nu(F)
  computed from it. No speed enters. Measured at lambda = 10 with 3 regions per axis, speed and imbalance correlate at
  +0.46, +0.51, +0.52 and +0.53 on grids of 16, 32, 64 and 128 cells per axis. A uniform viscosity alone gives +0.41 to
  +0.44, because F varies along the axis of the force. With 5 regions per axis the coefficient is between -0.24 and
  +0.02, and with 2, which leaves 8 regions, it is +0.99 or more. No setting comes near -1.
- **The product does not matter here.** The same algebra in a basis with some e_i replaced by -e_i, and tables of
  random signs, give coefficients of speed from -0.80 to +0.78 at 3 regions per axis, 95 percent of them between
  -0.60 and +0.63 (360 fields on 16 to 64 cubed, lambda = 10). The value of the original field lies inside that range.
- **C-676.** The top speed follows the laminar law A/(nu k^2) (1 - exp(-nu k^2 n)), k = 2 pi/N, with the mean viscosity,
  within 8.1 percent in all 32 runs. In steady flow the exponent of N is 1.97, 1.99 and 2.00. With the step counts of
  the claim (100 at 16 cubed, 500 above) it falls from 2.00 over 1.43 to 0.53. The 2/3 of the claim is one point of that crossover.

## What decides the flow

Let the force be A sin(ky) along x, let a = 2 <u_x sin(ky)> be its amplitude in a slow steady velocity, and let
nu_eff = A/(k^2 a). This is not the ratio to the top speed, which local thin cells raise. With w = 2 cos^2(ky) and angle brackets for the mean over a periodic grid,

    1/<w/nu>  <=  nu_eff  <=  <w nu>.

Upper bound: the steady velocity minimizes <nu |grad u|^2>/2 - <f u> over velocities without divergence. The trial
field a sin(ky) gives <w nu>. Lower bound: the stress (A/k) cos(ky) balances the force, and the dissipation of any
balanced stress bounds the true one from above; this gives <w/nu>. Both need slow flow (no advection), a periodic box
and positive viscosity. Every run that stayed finite lies between them. Two consequences:

- Only the weighted mean of nu and of 1/nu matter for the bounds. The sign table enters through the values of F alone.
- Cells at the crests of the force hardly count, since the shear and w vanish there. Cells at its zeros carry the
  largest weight, 2.

Five of the 100 random fields at lambda = 100 on 32 and 64 cubed diverged. Their lowest viscosity is at most 1.2e-6,
where the BGK collision has almost no stability margin.

## Exact facts about the imbalance

- With equal weights the density is 1/2 in every dimension from 4 to 64. The reference value 3/8 of the viscosity law is
  not the value of this index; F stays near 0.55, above 3/8, so nu falls monotonically with F. That forces the rank
  coefficient of -1 between F and nu.
- With unequal weights the density depends on the basis: sign changes of basis elements move one field value between
  0.45 and 0.55. It is a property of the chosen basis, not of the algebra.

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
| `128/`, `cpu/` | the same tables at 128 cubed, and on the CPU solver at 32 cubed |
| `solver-timing.txt` | time of a CPU step, whole grid against slabs |
| `source-map.toml` | commands and digests |

## Not measured

One weight vector, one force direction and one viscosity law were run on the original field. Speed was compared by
region, not cell by cell. Changes of flow topology were not tested.
