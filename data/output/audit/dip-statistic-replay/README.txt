Hartigan dip replay for catalog masses and survey Fourier powers

The retired statistic gives 3/32 for the eight squared midpoints
x_i = ((i+1/2)/8)^2. The unimodal CDF F(x)=sqrt(x) on [0,1] passes
through the midpoint of each empirical jump. Its maximum CDF distance
is 1/16. This bounds the actual dip above by 1/16 and falsifies the
retired statistic. Hartigan and Hartigan define the distance in
doi:10.1214/aos/1176346577. The independent replay uses the corrected
AS 217 implementation in diptest 0.10.0 under NumPy 2.5.5.

Run the typed reference entry point from the repository root with CPython
3.13, diptest 0.10.0 and NumPy 2.5.5 visible to the embedded interpreter.

  cargo run --locked --profile validation -p gororoba_cli_physics \
    --features reference-dip --bin mass-clumping -- --reference-replay .

For a virtual environment, point PYO3_PYTHON at that environment's Python
and add its site-packages directory to PYTHONPATH before building and
running. The command prints the reference JSON. It checks both digests
and reconstructs the exact CSV from the tracked EH-0070 holding when the
external catalog cache is absent. The MaNGA input is at data/results/e183/.
The replay uses 10,000 same-size uniform draws with seed 7281.
The values are pointwise Monte Carlo p-values.

MaNGA powers (C-1421)

The 6,995 plateifu records give linear-scale dips of 0.001950, 0.001922,
0.001781 and 0.002364 for CD, G2, J3O and sl2. All four p-values equal
1.0, so this run gives no pointwise rejection. It refutes the reported
value near 0.46 and its universal-rejection conclusion. The archived
coefficient-of-variation ratio CD to mean controls is 0.9912, below
its 1.5 threshold. The moments use population centering and scaling
(ddof = 0) on linear power re^2 + im^2. The excess kurtoses of 283.7, 288.1,
294.7 and 280.4 also reproduce. These are descriptive moments of
the retained records. A hypothesis about the cause of the power
distribution needs independent galaxy-level controls.

The fixed equal-weight direction accounts for 98.977 percent of the
log-power variance. The fitted first component accounts for 98.999 percent. The CD log power minus the mean of the three control log
powers removes a common multiplicative gain identically. Its observed
dip is 0.001781 with uniform-reference p = 1.0. This control alone leaves the source of the common
factor unidentified.

Combined catalog point summaries (E-008)

The 176 selected rows from the four releases include all 35 confident
GWTC-3 event-version identifiers. The point-summary replay gives linear-scale
dip p-values 0.0215, 0.0007 and 0.0003 for primary, secondary and chirp
mass. Log mass gives 0.2460, 0.0329 and 0.0206. The primary mass result
thus changes at a nominal 0.05 threshold. Nonlinear coordinates can
change density modes. The previous CSV preserves the superseded
statistic and rejection labels. This replay concerns point summaries.
Population inference requires event posterior samples and a selection
model, as described in arXiv:2409.14143.

GWTC-3 mixture (C-007)

The report at 6e3181a1e:registry/claims.toml records that a two-Gaussian
fit to 35 events gained 6.82 BIC units unweighted and 29.12 selection
weighted. One width reached its bound. Two components can describe a
unimodal density. The event CSV survives. The executable fit, injection inputs and fit
outputs remain absent from the inspected repository history. The combined-catalog test uses a larger, overlapping cohort and
does not reproduce the earlier weighted mixture fit. Published GWTC-3 population
inference reports structure in chirp mass under its own assumptions
(doi:10.1103/PhysRevX.13.011048). Reproducing the original fit and
counting the modes under explicit selection and scale choices would
test C-007 directly.
