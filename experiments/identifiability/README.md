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

This experiment is prepared on branch `chat-2026-09-09-identifiability`. It is intentionally not merged into `main` without review and native-build integration. The branch is based on main commit `e036a72b87b9915847cde2ed1908f319cc67eeca`; later main changes must be reconciled before merge.

The branch currently adds only an isolated prototype, tests, result metadata, and integration documentation. It does not modify existing physics crates or canonical registry state.
