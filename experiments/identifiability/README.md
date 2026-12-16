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

### Frozen transit contrasts

Yaptangco, Mulders and Parashivamurthy (arXiv:2612.13843v1) motivate
a separate test on a contemporary catalog. The April 2025 snapshot, TLS
decisions, 664 controls and injection records remain unavailable.
The creation-date cut retains later revisions. Including FP, FA and APC
tests disposition sensitivity only. Neither branch recovers TLS dropouts.

Run the following queries in CSV format at
https://exoplanetarchive.ipac.caltech.edu/TAP/sync on the TOI and Planetary
Systems Composite Parameters tables. The December 16, 2026 inputs have
8,183 and 6,166 rows respectively. Verify these SHA256 digests before
comparing with the retained output. A changed snapshot defines a new run.

```sql
select tid,toi,tfopwg_disp,st_tmag,st_teff,st_rad,pl_orbper,pl_rade,toi_created,rowupdate from toi order by tid,toi
select pl_name,tic_id,gaia_dr3_id,pl_orbper,pl_rade,st_mass,st_masserr1,st_masserr2,st_age,st_met,pl_bmasse,pl_bmassprov,pl_insol from pscomppars where tic_id is not null order by pl_name
```

```text
aafd64a8acc5956b54ebf665cd801fa47061bbf5d1d51b4683a3a04efd1e2abe  toi.csv
b805ddf1491236a5249592f445122babed6e2c4f55e1d70662d5fa576b73b10d  ps.csv
d649f00dfbb11e83a6bb7c724e085c0b12776a26faae4ec5762b0a877f31a971  dose.csv
```

Generate headerless dose.csv with fwl-mors 26.10.6 and Zenodo 15729101
fs255_grid.tar.gz (SHA256
622eba978edf3cbef891a3cfe4780c3cdbcae39899a758e8d39a7138a002a6b7).
For i = 2 through 25 at Mstar = i/20 in solar units, generate Star
tracks at rotation percentiles 5, 50 and 95 in order. Set AgeHZ to
1000 Myr in paramsDefault for the auxiliary habitable zone calculation.
The default 5000 exceeds the last track age 4930.71 at 1.25 solar masses.
The first 69 rows agree byte for byte at both reference ages.
Linearly interpolate LxTrack + LeuvTrack in AgeTrack on 1024 equal log
intervals from 10 to 1000 Myr. Integrate by trapezoids in linear time
and multiply by 31557600e6 seconds per Myr. Write mass, percentile,
energy in erg, absolute fractional change at 512 intervals relative to
1024, and the literal luminosity unit erg s^-1. The maximum change is
0.00002137. Solar energies rise from 6.34e45 to 3.47e46 erg.
The numerical check concerns quadrature only.

Build with `cargo build -p stats_core --example transit_history --profile validation`.
Run the binary from the directory holding all three files. Compare stdout
with [the retained contrasts](transit-history.txt). Run the finite controls
with `cargo test -p stats_core --example transit_history --profile validation`.
They separate clipped counts with residues on a restricted domain, oscillator
sampling times, relative phase and global sign, switching order at fixed
histogram, and independent calibration of a target-shaped nuisance. Two
ordered binary draws have equal-prior optimum error 6/18 versus the
product-overlap lower bound 4/18. These are ideal mathematical controls.

The frozen comparison holds out whole TIC hosts divisible by five.
Unit-weight median fits predict log Earth radii from temperature with
fixed 4000 and 6500 K hinges against flat, linear and quadratic rivals.
The mass comparison requires unique reciprocal period matches within
0.1 percent on the same TIC and one-to-one NASA Gaia DR3 labels.
This checks catalog identity within the composite table only.
Of 896 candidates, 505 lack a match, six lack parameters and 31 fail
support checks. The 354 retained planets have common mass-error support.
All fits use an intercept. The formation baseline uses log stellar mass.
Each rival adds one freely signed predictor. The three rotation cases use
-log(1 + E/1e46 erg divided by squared orbital distance in AU), interpolating
energy in mass. This scales incident dose for a fixed circular orbit.
Cooling uses inverse square root period with a negative sign, migration
uses log period in days and mixing adds a cool-host indicator below 4000 K.
These features test predictive shape. They cannot estimate escape rates,
internal power, migration histories or mixture fractions.

Compare Eq. 2 inverse geometry a/(Rstar-Rp) with unit weights, a/(0.9 Rstar)
for the impact cut and the two reported stellar mass endpoints. Orbital
distance neglects planet mass. The endpoint runs move all masses together.
Every comparison conditions on inclusion and lacks detector completeness.
The fixed fits use 1000 paired held-out host resamples with ChaCha8 seed
355 and order statistics 25 and 975 of weighted absolute log loss differences.
A preferred target requires a negative upper endpoint against every rival.
Neither prediction survives. The hinge minus flat interval spans
[-0.008498, 0.007757] on 182 hosts. Median rotation minus formation spans
[-0.001010, 0.000188] on 68 hosts. These intervals omit training uncertainty
and share a holdout. Reserve independent surveys for further predictions.

The label guard rejects shared or conflicting known Gaia labels before
temperature scoring. TIC-only rows remain subject to unknown aliases.
The mass subset also rejects missing labels on companion records.
Geometry combines TOI stellar radius with composite stellar mass.
The outcome enters its own geometric weight. The largest whole-sample
host share stays below 1.66 percent across these runs. This diagnostic
cannot bound leverage in future catalogs or identify excluded planets.
