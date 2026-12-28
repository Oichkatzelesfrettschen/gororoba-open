Hydrogen spectrum and optical velocity review

The T3 brief asks each reader to falsify the units, Doppler sign, legacy
velocity conversion, archive representation, selection and downstream
assumptions against 1a2323d7e. The scope covers spectral coordinates.
Spatial registration, line masks and mass calibration require separate
evidence. The numerical diff exceeds 300 lines.

Gemini Neon high reaches its time limit on 1c511f4b5 without a report.
Sonnet high reads that head through agy and raises F1 through F6.
Nemotron Lightning reads 92d39f00a on the free route after the fixes
and raises the scope and compatibility points F7 and F8. The acting
review checks each point against the code and fixtures.

F1 covers missing geometry. F2 covers unsupported noise. F3 covers ring
orientation. F4 covers velocity flags. F5 covers filename collisions.
F6 covers the asymmetric Ou errors. F7 covers manifest ownership.
F8 covers missing catalog fields and invalid curve rows.

| ID | Ruling | Evidence | Disposition |
|---|---|---|---|
| F1 | confirmed | validate_geometry checks beam, inclination, angle and systemic speed before the mask. Invalid beam tests cover zero, NaN and negative. | Fixed in 92d39f00a. |
| F2 | confirmed | estimate_rms takes the second moment of negative edge samples. Reversed input agrees. Blank and positive-only grids fail. | Fixed in 92d39f00a. Symmetry and zero baseline remain assumptions. |
| F3 | confirmed | The extractor retains signed estimates. stacking_hi checks the full input for negative speeds. The old minus sign already models westward pixels only. | Fixed consumer in 92d39f00a. General spatial registration remains outside the spectral correction. |
| F4 | confirmed | The FITS regression changes the FELO flag to 258. The loader rejects the conflict. A frequency axis has no velocity convention of its own. | Fixed in 92d39f00a. |
| F5 | confirmed | The normalized stem test excludes NGC 9250 and rejects two matching products. A supplied manifest takes precedence. | Fixed in 92d39f00a. |
| F6 | confirmed | The Ou2024 source identifies positive error first without a comment. The inversion fixture fails. | Fixed in 92d39f00a. |
| F7 | falsified | load_cube_manifest and resolve_cube_path choose the cube in the extractor. The radial CSV parser receives the derived points only. | Keep the manifest at input selection. |
| F8 | confirmed | things.rs preserves missing fields. The extractor checks systemic speed and derives velocities from the cube. parse_hi_rotcurves fails malformed data while survey_crossmatch reads only names. | Keep the stricter import boundary. |

Rust 1.97.0 on Linux runs the following catalog command at 92d39f00a.
cargo test --locked --offline -p data_core --features fits --profile validation --lib catalogs::

391 tests pass. A separate minimal diagnostic crate runs the copied
catalog and extractor modules with fitsio 0.21.1. Its 23 library tests,
nine extractor tests, one recovery test and one cutout comparison pass.
The comparison repeats the nine extractor tests. Counting them once
gives 34 checks. The largest deviation from the WCS reference over
2611 channels in 33 cutouts is 9.20e-11 km/s. Clippy with -D warnings
passes on that isolated crate. Native paired SALSA exports remain open.
