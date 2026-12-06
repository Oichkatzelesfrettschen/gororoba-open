Review record: controls: temporal double switch and inverse-problem ambiguity pair
(pull request 337)

Scope. Two calibration controls of established results: the ideal temporal double switch
Z1 -> Z2 -> Z1 as a wave-action transfer map in optics_core, and an ambiguity pair (two
nonnegative inputs with equal readings) with a separating-channel verdict in the
identifiability compiler. Neither is a new effect; the microwave data of Moussa et al. (2023,
doi:10.1038/s41567-023-01975-y) stay an untested external comparison.

Reviewers. codex (gpt-daybreak-blue-latest, medium) and agy (gemini-4-neon-medium, red team),
read-only, on one brief at head 773893b5, by source reading and isolated python3 arithmetic. Both
derived r = ln(Z2/Z1)/2 from continuity of D and B with amplitudes a = sqrt(Z) D, the single-switch
power (Z2 - Z1)^2 / (4 Z1 Z2), beta = i sinh(2r) sin(phi), the fixtures 0, 9/32, 9/16, 0 and the
phase-blind sum 9/32. The Advisor reviewed last.

Findings.
1. agy: the binary's report applied the held-out channel to the normalized null split
   (0.5, 0, 0.5), (0, 1, 0), a quarter of the fixture, and printed
   NotIdentifiableFromAvailableData. The run on the compute workstation printed that verdict.
   Fixed: ambiguity_fixture is shared by the report and the tests, and the report prints the null
   split beside the fixture; the rerun prints Separated { channel: 0, significance: 4.0 }.
2. codex, agy: negating switch_squeeze survived every test, since each power is even in r and the
   complex check recomputed its expectation through switch_squeeze. Fixed: the expected entry uses
   (ratio - 1/ratio)/2 directly, and a test pins r = ln(2)/2 and beta = 0.75 i at phi = pi/2.
3. codex: ambiguity_pair claimed None at full column rank while it reads a numerical kernel, and a
   response with no columns reached the SVD. Fixed: the documentation states the numerical rank and
   the reading agreement, a response with no columns returns None, and tests cover a tall rank-2
   response and the zero response.
4. codex: separating_channel accepted a NaN or negative threshold and non-finite channels. Fixed:
   both are rejected, with tests.
5. codex: the identifiability README described the 2026-09-09 branch in the present tense as
   unmerged. Fixed: the section states that history in the past tense.
6. agy (nit): the padded matrix was called square for tall inputs. Fixed: renamed padded.
7. Advisor: the module cited a volume, page and figure of Moussa et al. that no opened source
   carried. Fixed: OpenAlex resolves the DOI to Nature Physics 19(6), 2023; the module cites the
   DOI and drops the unopened figure number.
8. Advisor: the readings of the pair agree to within sqrt(cols) times the smallest singular value,
   since the pair is rescaled by the largest null-vector entry. Fixed in the documentation.
9. Advisor: the rustdoc lane was unrun locally. The matrix formulas in doc comments are now code
   spans, and cargo doc with -D warnings passes for both crates.

Validation after the fixes, on the compute workstation (rustc 1.97.0, sccache wrapper disabled):
rustfmt exit 0; cargo clippy -p optics_core --lib --tests -- -D warnings exit 0; 7 temporal_switch
tests passed; cargo clippy -p gororoba_cli_physics --bin identifiability-compiler --tests
-- -D warnings exit 0; 24 identifiability-compiler tests passed; RUSTDOCFLAGS="-D warnings"
cargo doc --no-deps --document-private-items exit 0 for optics_core and the identifiability-compiler
binary; the binary run exit 0.
