CGPS numerical review

The brief asks each reader to verify the table digests and find
counterexamples to the measurement, geometry and receiver claims.
The first pass checks compact positions, depth statistics, units and
control counts. The second adds the alternative baseline and WISE
evidence. Its repeat checks the ceiling and radial calculations.

The acting check precedes independent reading. It flags velocity
selection at S201, excess depth, displaced triggers, conditional
aperture conversion and loss of rejected attempts.

Neon high reads 6ec13a902 twice (F1 to F5 and F11). A tracking-state
change invalidates the initial run. The repeat verifies all eight tables.
Sonnet high fills the second seat after a shared free usage limit.
The read on 1b091936a leaves a stray untracked file and fails the
cleanliness check. F6 to F10 retain the substantive findings.
The clean repeat on c88d6ac96 confirms all ten table digests, the
radial counts and all five ceiling tests (F12 to F15). The acting
reconciliation checks the corrections at 188ddfb2e against the tables.

| ID | Ruling | Evidence | Disposition |
|---|---|---|---|
| F1 | confirmed | aperture.csv and flux.csv imply eta_A/eta_mb under simple coupling. | Fixed in 1b091936a and c88d6ac96. |
| F2 | confirmed | Source 4 enters the outer annulus of a shift of 8. | Fixed in 1b091936a with a 40 pixel check against other peaks. |
| F3 | confirmed | BMAJ and BMIN are absent. Source 14 changes classification on smoothing. | Boundary: 1b091936a reports conditional screens only. |
| F4 | confirmed | The S201 distance uses velocity. Two other peaks overlap WISE group radii. | Fixed in 1b091936a with wise_overlap.csv. |
| F5 | confirmed | Channel 17 reaches -25.18 K. A tenth of the measured contrast stays below 10 K. | Fixed in 1b091936a with a separate channel-18 reduction and threshold analysis. |
| F6 | confirmed | The updated six positive controls in 74 supersede the original five in 76 for the preferred diagnostic. | Fixed in c88d6ac96. |
| F7 | confirmed | Source 6 lies close to unity. The -42 intersection varies from 4 to 11. | Fixed in c88d6ac96 with continuous inputs and a ceiling sweep. |
| F8 | confirmed | Six rays extend beyond 2.5 degrees. | Fixed in c88d6ac96 with separate inner counts. |
| F9 | confirmed | Low continuum positions measure background texture. | Fixed in c88d6ac96 with the control scope. |
| F10 | falsified | The 1.243 ratio follows from geometry and the pilot diffuse factor. | Refuted: aperture.csv uses no S201 measurement. |
| F11 | falsified | The uniform aperture diffraction estimate assumes a particular illumination. | Refuted: study.toml leaves the actual five-degree response unmeasured. |
| F12 | confirmed | The old and new outer depths are 46.39 and 46.46 K. | Fixed in 188ddfb2e. |
| F13 | confirmed | Source 1 fails at -42 in smooth_cont. | Fixed in 188ddfb2e. |
| F14 | confirmed | At -42 the intersection depends on the exploratory ceiling. | Fixed in 188ddfb2e with the summary range. |
| F15 | confirmed | The public tree carries input digests. | Boundary: the external replay verifies all eight inputs against fits.sha256. |
## New findings
None.
VERDICT: proceed
