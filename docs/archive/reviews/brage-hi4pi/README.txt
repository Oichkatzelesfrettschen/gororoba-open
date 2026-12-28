Archived Brage and HI4PI comparison

The T3 brief asks for counterexamples to the geometric registration,
receiver mask, velocities, numerical precision, control selection and
reduction stability. The acting assessment identifies the repeated
tile header, missing spectral labels and beam degeneracy. It records
those limits before the independent readings.

Gemini Neon high reads d4c6e4a71 and raises F1 through F4. Nemotron
3.5 Lightning reads 406e062c1 and accepts the center, label and
control changes. The spectral metadata question F5 prompts a separate
check against the Cartesian archive. Gemini Neon high reads the
registration delta at 9b4d4c81c and raises F6 and F7. The acting
reconciliation tests both against the retained arrays. The bright
channel results include the extrema across the entire chosen window.

| ID | Ruling | Evidence | Disposition |
|---|---|---|---|
| F1 | confirmed | Excluding receiver bin 4096 changes the +12 km/s sample from -0.196 to +0.279. Neither maximum moves. The positive wing remains. | Fixed in 406e062c1 with center.csv and the wing limit. |
| F2 | confirmed | The two largest Brage samples differ by 0.202 percent of peak. | Fixed in 406e062c1. |
| F3 | confirmed | The shared weights and finer center weights give relative discrepancies of 6.57e-10 and 4.19e-5 respectively. | Fixed in 406e062c1 with distinct labels and integer frame indices. |
| F4 | confirmed | Both longitude controls clear 0.8. Their negative peaks differ from Brage by 10 km/s. Seven degrees beats six on the full window. | Fixed in 406e062c1 with overlap, mask and width limits. |
| F5 | confirmed | Individual HiPS tiles lack spectral WCS. The Zenodo VRAD header predicts a 300-plane offset. All seven beam comparisons favor that registration. | Addressed in 9b4d4c81c. Both products share the same survey. |
| F6 | confirmed | Quiet channels dilute the RMS. The 130 degree bright subset reaches 2.40 percent RMS. The central maximum difference occurs at plane 142. | Fixed in 9ae2310c2 with signed residuals and three explicit masks. |
| F7 | confirmed | Integer plane labels and shorter floating point fields retain the velocity match within 1e-8 km/s. Physical uncertainties exceed the printed correlation precision. | Fixed in 9ae2310c2 with integer planes, inclusive bounds and the precision caveat. |
## New findings
None.
VERDICT: proceed
