SALSA calibration, tracers and receiver controls

The T3 brief tests dimensional consistency, signal and reference ordering,
candidate selection, repeated exposures and the identifiability of
native powers. The acting audit checks area signs, shared standards,
the mask denominator and power rescaling before the independent reports.

Gemini Neon high reads 17903c65e and raises F1 through F6. The gain
transfer in 89ef13a25 uses the same spectra with disjoint scoring cells.
DeepSeek V4.1 Flash free reads d328cce82 and raises F7 and F8. Both
readers check the table digests. The acting reconciliation recomputes
the region and cluster cuts, repeat ratios, latitude counts, temperature
sweep and transfer on the committed values.

| ID | Ruling | Evidence | Disposition |
|---|---|---|---|
| F1 | confirmed | The 7 degree transfer stays within 1 percent while the ideal factor rises to 1047.42 Jy/K. | Fixed in d328cce82 with three within-survey checks and an explicit analysis tolerance. |
| F2 | confirmed | Six clusters pass and four extra regions qualify outside half power. | Fixed in d328cce82 with vHI selection, all alternatives and the angular boundary. |
| F3 | confirmed | The sign uses increasing channel frequency for both tunings. | Fixed in d328cce82 with explicit ordering. |
| F4 | confirmed | The 31 pointings include eight repeat pairs. Every finite opposite correlation is positive. | Fixed in d328cce82 with repeats, latitude and bias. Bandpass curvature remains one possible cause. |
| F5 | confirmed | A reciprocal transform can distinguish two perturbations that preserve a single mean. | Fixed in d328cce82 with the one-channel restriction, common rescaling and paired permutations. |
| F6 | confirmed | A 343 K coefficient gives 0.872 K target error. Window fits select 336 and 355 K. | Fixed in d328cce82 with reciprocal transfer checks. These numbers describe the fitted response. |
| F7 | confirmed | The target join needs angular4.csv. The three degree counts follow directly from ghost.csv. Censoring omits mask trajectories. | Fixed with the verification inputs and explicit scope of the original reduction. |
| F8 | confirmed | All three kernels use circular Gaussians. | Boundary. A measured pattern could change the diffuse conversion and tracer weights. |
## New findings
None.
VERDICT: proceed
