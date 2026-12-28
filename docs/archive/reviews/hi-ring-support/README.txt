Ring support under sign reversal and spectral adjacency

The T3 brief tests threshold coupling, sign symmetry, neighbor indexing,
selection, defaults and interpretation against 4f48d2edb. Gemini Neon
high reads de498d316 and raises F1 to F4. Nemotron Lightning reaches its
time limit on b9380ef15 without a verdict. Sonnet high through agy reads
b9380ef15 and raises F5 to F9. The acting review checks the code, log
and matched outputs. The edge RMS has no artificial numerical floor.
The mask requires at least two finite negative edge samples.

| ID | Ruling | Evidence | Disposition |
|---|---|---|---|
| F1 | confirmed | The original audit discarded paired means. The new table reports 867 negative means and 1709 absolute changes above 10 km/s. The report binds 33 cube hashes and drops the historical comparison. | Fixed in b9380ef15. |
| F2 | confirmed | The threshold uses negative edge samples. Baseline drift and position-dependent noise can change both selections. | Boundary. Use a sensitivity comparison only. |
| F3 | confirmed | One beam can exceed five pixels. The adjacent rule operates on a single sightline. | Boundary. Report only the measured support counts. |
| F4 | confirmed | The new code validates every ring, distinguishes output galaxies from support and retains empty selections. | Fixed in b9380ef15. |
| F5 | confirmed | The local log dates the prediction to 05:48:10 UTC on 2026-12-28. Both prediction and results enter version control together. | Record the timestamp and classify as exploratory. |
| F6 | confirmed | A retained pair is a subset of single-channel support. Equality can refute strict decrease. | The overlap fractions carry the useful comparison. |
| F7 | confirmed | The unit test covers adjacency. A separate full command replay agrees with the four extraction tables for all 29 populated objects and four empty selections. | Retain the numerical integration check and input digests. |
| F8 | confirmed | An invalid ring aborts the audit before creating a potentially incomplete CSV. | Keep the whole-run failure. The log names the current cube. |
| F9 | confirmed | The 33 output rows include four with zero positive counts and 29 with positive support. IC 2574 lacks a cube. | The current output reproduces the census. |

On Linux with Rust 1.97.0 and fitsio 0.21.1, an isolated crate containing
the extractor and catalog modules passes ten extractor tests and Clippy
with warnings denied. The release build runs the command recorded in
reports/hi_ring_support.toml with a fresh output. A separate four-pass
reduction negates samples after estimating noise and explicitly masks
unpaired channels before computing moments. All per-object support counts
agree. The paired counts and negative counts match the signed CSV totals.
Workspace Clippy passes for the extractor with euclid-catalog enabled.
