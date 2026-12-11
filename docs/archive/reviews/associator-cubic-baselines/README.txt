Review record: gororoba_cli_physics: bispectrum and random-cubic baselines for the associator increment (gororoba-open pull request 340)

Scope. The pull request adds the staples-cubic-baselines binary, four cubic control families for
the associator feature of C-1741 (free and flexible sign scrambles, relabeled associators,
alternative twists), three prediction files committed before their runs, the point and bootstrap
records of five runs, and associator_cubic_control_results.toml with the verdict of each prediction.

Review. Tier T3 (over 300 changed lines, hard numerics). Three local passes, each by codex as
reviewer and agy as adversarial reviewer on one brief: pass 1 at 49cf078b, pass 2 at 2cc6dfd9,
pass 3 at 4bea27be. The offer of further readers was declined by the owner. The Advisor read the
reconciliation last. reconciliation.txt lists the 88 findings, the source line each cites, the
check made against that line and one disposition each: 54 fixed, 18 stated as limits in the results
file, 1 refuted, 15 boundary.

Result. Every recorded value and verdict was recomputed from the committed records by the pass-3
reviewers. The reviews changed the reading more than the code: the first pass showed that the free
sign scramble breaks the flexible law, the second that the tied-sign scramble still differs from
the associator in perturbative order at a steady field, and the third that order describes family
means only and that every second-order control here keeps the Cayley-Dickson sign table. The
results file states that the runs neither credit the sign pattern nor exclude it, and names the
control that would decide it; the owner placed that run in a pull request of its own (2026-12-11).

Open. summarize() has no unit test beyond the reproduction guard. No record binds a digest of its
inputs. The flexible, relabeled and twist families have point values at one fold and no interval.

Validation. A compute host (Rust 1.97.0): cargo test -p gororoba_cli_physics --profile validation
--lib --bin staples-cubic-baselines at 0b6cc313 (115 and 8 passed, no warning) before the relabeled
and twist runs. Hosted CI is the validation authority: 22 jobs passed at 4d0d3918 (7 skipped by
path), the first head whose test build holds the tests added after the runs.
