# Identifiability experiment compiler

This experiment integrates the 2026-09-09 nuisance-orthogonal distinguishability analysis with gororoba-open.

For target signature `t`, nuisance design matrix `N`, and whitening metric `W`, define `r = (I - P_N)t` and `I_eff = r^T W r`.

The computational result is conditional on the declared nuisance family. No finite nuisance basis proves that every conventional mechanism has been excluded.

## Executed synthetic results

- Symmetry/commutator design: identifiable fraction 0.995361, principal angle 84.479 degrees. At a deliberately modest synthetic amplitude, Monte Carlo power was 0.75975 at an empirically calibrated two-sided 1% false-positive rate.
- Boundary-differential design: initial identifiable fraction 0.228671, principal angle 13.219 degrees; after plausible cross-condition nuisance expansion, the surviving fraction collapsed to 0.00199202. This falsifies the present design as robustly identifiable.
- Exact target-shaped nuisance injection in the commutator experiment collapses the surviving fraction to 5.37e-16, as required.

`results_summary.csv` records the selected-design run performed in the chat compute environment. The compact Rust kernel (`crates/gororoba_cli_physics/src/bin/identifiability_compiler.rs`) reproduces the model families and falsification invariants, but does not reproduce the greedy schedule-selection/Monte-Carlo pipeline that generated every CSV field.

## Run the compact prototype

`cargo run -q -p gororoba_cli_physics --bin identifiability-compiler`

`cargo test -p gororoba_cli_physics --bin identifiability-compiler`

The kernel computes the nuisance projection through the truncated SVD
pseudo-inverse in `nalgebra`, so rank-deficient nuisance families are handled.

## Ambiguity-pair control

`ambiguity_pair` splits a null vector of a response matrix into its positive and
negative parts, which are two distinct nonnegative inputs with equal readings.
`separating_channel` takes candidate channels, ordered cheapest first, with one
standard error each, and returns the first channel whose reading difference
exceeds the threshold, or `NotIdentifiableFromAvailableData`. That verdict states
that the available channels cannot tell the pair apart; it does not show that the
difference between the inputs is absent.

The fixture is the response with rows (1, 1, 1) and (0, 1, 2): the spectra
(2, 0, 2) and (0, 4, 0) both read (4, 4), and the held-out channel (1, 0, 1)
reads 4 against 0. Candidate rows inside the measured row space, and a held-out
channel whose error exceeds the separation, return the not-identifiable verdict.
The control proves the toy distinction only. A real detector needs its published
response matrix or documented bins, whitening by the measurement covariance, and
removal of nuisance directions such as a common normalization, none of which the
control models.

## Repository integration

Do not duplicate physics already present in `quantum_core` and `materials_core`. The next physical experiment must use the repository's Lifshitz and optical-material forward models, then build nuisance tangent vectors and experiment schedules around those predictions.

Claims in this directory are staging artifacts. Canonical claim state remains in the repository control-plane/registry workflow.

## Integration branch

The experiment first landed from branch `chat-2026-09-09-identifiability`, based on main commit `e036a72b87b9915847cde2ed1908f319cc67eeca`. That branch added an isolated prototype, tests, result metadata and integration documentation, and changed no existing physics crate or canonical registry state.

## TESS planetary scaling and recoverability

Run `cargo run -p stats_core --example planetary_selection` and
`cargo test -p stats_core --example planetary_selection`. The example
compares weighted median regressions with fixed temperature hinges. Positive
weights multiply both sides of the check loss. A scalar median orders by
radius and returns the first radius reaching half the weight. A linear
program can return another minimizer at an exact half tie.

Yaptangco, Mulders and Parashivamurthy (arXiv:2612.13843v1, sections 2-6,
Tables 2-3) report 673 objects and 664 comparison stars. Equation 4 gives
exp(-28/(2*673)) = 0.979412499 for the loss ratio. The reduction is about
2.06 percent. The four tail counts (7, 2, 44, 108 per 1000) condition on
the generating model. They supply neither posterior odds nor a local
slope estimate. Section 3's weight ordering needs an implementation check.
The example uses 17 synthetic hosts with three planets each, constant
inclusion 0.05 and fixed breaks at 4000 and 6500 K. It checks a straight
line against a constructed plateau. The bootstrap resamples whole hosts.
The single cool hinge omits the hot slope. These choices preclude a
survey replication claim.

Retrieve the April 2025 TOI snapshot, cuts, control IDs, injection outcomes
and code or fit settings before replication. Record MAST product versions,
TIC to Gaia DR3 crossmatches, unresolved companions and stellar mass errors.
Check joint covariate overlap and excluded TOIs. Refit completeness inside
host resamples. Reconcile the injected impact range with geometric inclusion
and vary eccentricity. Compare smooth curves and mixtures on held-out hosts.
Report empty cells, extreme weights and boundary crossings separately.

A shared radius curve admits simultaneous shifts of growth and loss within
the physical restrictions. Couple counts below 1.8 Earth radii to the
selected population. Even full bin counts can hide direct versus sequential
currents. One edge resolves the three-edge example. An age cohort needs
independent control of formation and sources before it can represent time
evolution. Compare irradiation histories and core cooling at matched mass,
period, age and composition. For energy-limited escape the absorbed power
is efficiency times incident XUV flux times absorbing area. Divide by
binding energy per unit mass at the chosen escape radius with a tidal
correction. A cubic radius term assumes equal absorption and escape radii.
Withhold extrapolation outside calibrated stellar tracks. Freeze predictions
and nuisance bounds before separate Kepler/K2, later TESS or dynamical-mass
tests. An added channel must retain separation after its own calibration.

The general decoder, rank gain, testing, positive selection and pathway
proofs live in gororoba-math at `lean/GororobaMath/ObservationFibers.lean`,
commit `d90fe99bc93fde293a04f105f506b8394eadd63d`, SHA256
`71dbc6347ab6e4e427cd65604afaba6b43527291f515d22ea113bb6e99ed26e3`.

A second synthetic comparison varies completeness from 0.2 to 0.7 by
host and holds out all planets of hosts 1, 5, 9, 13 and 15. It scores
original weighted absolute loss on those five hosts after training on
the other twelve. Reject an empty split or a design missing an independent
column at singular value tolerance 1e-10. The solver rescales all positive
weights together. A minimum to maximum ratio at or below machine epsilon
withholds the fit. This guard alone cannot guarantee conditioning.
