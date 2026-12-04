Review record: identifiability_compiler: synthetic positron-source map and projector cutoff
(pull request 332)

Scope. A synthetic forward map from five nuisance directions (laser energy, focus, converter
thickness, acceptance, acceptance edge Ec) and one target direction to 40 binned counts, with the
identifiable fraction of the target under three weightings and a scan of the finite-difference
step. The map is fitted to no measurement and is no evidence about a physical source.

Reviewers. codex (gpt-daybreak-blue-latest, high) and agy (gemini-4-hydrogen-high), read-only, on
one brief at head ce67357d, by source reading. The Advisor reviewed last.

Findings.
1. codex, agy: the relative cutoff 1e-5 acts on weighted columns that are not normalized, so a
   change of unit of the Ec column can change the retained rank while the span stays the same, and
   no singular value or cutoff sweep supported the value. Checked by prediction S9, written before
   the code: under the unnormalized rule the Ec column times 1e-6 moves the family A shift fraction
   from 0.2453, 0.2790, 0.2236 to 0.5067, 0.6308, 0.6390 (identity, Poisson, relative). Fixed: a
   rank rule on unit-norm columns, invariant under the rescaling to 2.5e-16; the relative singular
   values are recorded (three of order one, then 1.9e-10 to 3.3e-10 and 6.0e-13 to 7.0e-13 at
   h = 1e-4), and the fraction is constant over the cutoffs 1e-7 to 1e-3 (S11).
2. codex, agy: the residual target - N (N^+ target) divides by the retained singular values and
   subtracts nearly equal vectors. Fixed in the new rule: r = t - U_r (U_r^T t) with one
   re-orthogonalization pass. Prediction S12, that the in-span gain fraction times h then stays
   below 1e-15 for h from 1e-8 to 1e-3, failed: it holds for h <= 1e-5 and reads 1.5e-14 to 2.1e-14
   at h = 1e-4 and 1.5e-11 to 2.1e-11 at h = 1e-3. Recorded as failed, with the derivation: for a target equal to a unit-norm
   column the rank-r residual is at most the first dropped singular value, which scales as h^2;
   the fraction over the fourth relative singular value is 0.78, 0.70 and 0.64 at h = 1e-4.
3. agy: "stable in h" held only on the steps tried (1e-3 to 1e-5). Checked by prediction S10: with
   normalized columns the fraction agrees with the reference to 2.2e-7 at h = 1e-3, 1e-4, 1e-5 and
   1e-8, and at h = 1e-1 it lies below it by 0.30, 2.3 and 4.9 percent, where the truncation
   direction exceeds the cutoff. The results state the window.
4. codex, agy: S8 compared values that both existed when it was written. Fixed: the results and the
   test name it a retrospective check; the prediction file keeps its bytes.
5. codex, agy: the results named one commit for runs made at three. Fixed: three run tables.
6. agy: the tests of the failed S1 and S4 clauses asserted intervals fitted to the measured
   numbers. Fixed: S1 asserts the invariant fraction times h; S4 asserts a nonzero difference below 5
   percent between consecutive steps from h = 1e-3 to 1e-8. The committed first-run rows give 0.26
   to 2.78 percent, so the observation 0.3 to 1.3 percent in the follow-up predictions file
   understated the jitter; that file keeps its bytes and the results state the measured range.
7. codex: the follow-up hypothesis says the five finite-difference columns span three directions
   exactly. Boundary: that file is a committed prediction and keeps its bytes; the results state
   that the five exact derivatives span three directions and the finite-difference columns add two.
8. agy: the Ec step was formed as (1 + h) - 1; the y column was built twice; weight_rows did not
   guard its inputs. Fixed. The direct step moved first-run rows at h = 1e-3 only (18 scan rows by at
   most 2.0e-5 of the value, their 18 control rows at the 1e-16 round-off level, 3 follow-up
   rows); the committed rows stay and the moved values are appended. The parent compared its own
   run line by line with the committed rows.
9. codex: the brief called the difference a forward difference. Refuted for the change: the code
   and the result files say central difference; the wording was the brief's.

Dispositions both reviewers proved by reading the source: the map and its targets match the first
predictions file; the gain target lies in the nuisance span by construction; the weighting scales
target and nuisance rows alike; the analytic columns are exact derivatives and span the five
parameter derivatives of family A; S1 and S4 are reported as failed without softening; nothing
presents the map as calibrated, as held-out validation or as evidence about positron production.

Validation. Diagnosis run on a compute workstation at the head that holds the fixes: clippy with
warnings denied exit 0, 16 tests passed, the run exit 0, rustfmt check exit 0, repeated by the
parent after the implementer. Admission is GitHub Actions on the pull-request head.

Advisor. Concurred with the nine dispositions and with recording S12 as failed. It required two
checks of statements taken from the implementer, both made: which first-run rows moved (h = 1e-3
only, control rows included in the count) and the step-to-step jitter of the committed rows (0.26
to 2.78 percent, which corrected the attribution of a 2.03 percent pair to the direct step). It
also asked whether the S12 failure reduces to an identity; the bound above is that identity.

Brief given to the reviewers: gororoba-open pull request 332, synthetic positron-source map in the identifiability compiler

Read first: the workspace agent guide, its reference section "Reviews and merges detail", then the agent guides
of this repository (root and crates) and docs/engineering/research_epistemics.md. Work read-only: change no file
except your report; never commit, push, stash or start a cloud resource; spawn no subagents; call no MCP tool. This
machine is a build host: run no cargo, make, Python or test command here or elsewhere; this repository validates on
GitHub Actions. Reason from the source and the committed result files; hand arithmetic is welcome.

Material: this directory is the worktree of branch `identifiability-positron-synthetic-map` at head ce67357d (fixed
for the round). Read `git diff origin/main...HEAD`. Files:
`crates/gororoba_cli_physics/src/bin/identifiability_compiler.rs` (PositronParams, positron_counts, three targets,
positron_nuisance, Weighting, weight_rows, orth_residual_with_cutoff, analytic nuisance columns, tests) and, under
`experiments/identifiability/`, `positron_synthetic_predictions.toml` (S1 to S5, committed before the code),
`positron_synthetic_predictions_followup.toml` (S6 to S8, committed after the first results and before the second
run), `positron_synthetic_results.csv` and `positron_synthetic_results.toml`.

What the change is: a synthetic forward map from four nuisance parameters (laser energy, focus, converter
thickness, detector acceptance) and one target direction (a structured-target gain) to a vector of binned counts;
the benchmark asks whether the target direction lies in the span of the nuisance directions, under three weightings
(identity, Poisson, relative) and a scan of the finite-difference step h. It is an identifiability test of a made-up
map. It is no model of a real source and no evidence about any algebra.

Claims under review. For each: proved, wrong, or weaker than stated, with file:line.

1. The forward map and its three targets are what the predictions file says they are, and the "spectrum-preserving
   gain" target lies exactly in the nuisance span by construction (so its identifiable fraction is 0 in exact
   arithmetic).
2. The identifiable fraction is computed correctly: orthogonal residual of the weighted target against the weighted
   nuisance columns, divided by the weighted target norm; the weighting is applied to rows consistently on both.
3. S1 failed for the stated reason: forward-difference round-off of order eps/h in the nuisance columns, so the
   computed fraction of the in-span target times h is about 5e-17 across the scan, and not a truncation effect.
4. S4's step-agreement clause failed for the stated reason, and the finding drawn from it is sound: a
   machine-epsilon relative SVD cutoff admits finite-difference error directions into the nuisance span and biases
   the shifted-spectrum fraction low by 0.4 to 7.6 percent, while a 1e-5 relative cutoff or analytic columns give
   0.2452587 (identity), 0.2789690 (Poisson) and 0.2236210 (relative), stable in h.
5. Predictions S6 to S8 were falsifiable when written (name any that could not have failed given the first-run
   data), and the results file reports S1 and S4 as failed without softening.
6. The analytic nuisance columns are the correct derivatives of positron_counts (check each against the formula).
7. The tests can fail: name any tautology. The 1e-5 cutoff is justified by something other than the answer it
   gives (for example the singular-value gap), and the results state how the answer moves with it.
8. Nothing in the code, the result files or the pull-request text presents the map as calibrated to data, as
   held-out validation, or as evidence about positron production.

Also report numerical hazards: cancellation in the projector, a rank decision that depends on the scale of the
columns, a cutoff applied to unscaled columns of very different norms.

Report format: findings ranked by consequence, each with file:line and the smallest change that fixes it; then the
eight claim dispositions; then one unstated consequence worth a prediction, with its falsifier.
