Two-minute checks on pull requests, long checks at night

Predictions, written before the first run of pr.yml (2026-12-25):
- A pr.yml run ends within 60 s of its runners' start; policy, spelling and nightly-gate each stay under 45 s.
  Falsifier: a job of this pull request above 60 s.
- The first ci.yml run on main takes between 25 and 70 minutes, and every selected job group ends in success.
  Falsifier: a red group, or a job at its own limit.

Baseline (2026-12-24): 21 successful pull-request runs of ci.yml had a median of 981 s and a maximum of 2246 s, and
17 of proofs.yml a median of 1151 s and a maximum of 1977 s.

Readers and findings
Reader: opencode Iceman contributor (free Go row; the paid DeepSeek row was closed by the allowance gate at 79 percent),
on 1c22dc1a0.
1. A branch dispatch cannot find origin/main, since the checkout is shallow. Refuted: the checkout of validation-core
   and validation-policy sets fetch-depth: 0, which fetches every branch.
2. A pull request can merge without a compile or a test of its own head. Boundary: this is the owner's rule of
   2026-12-24 (2 minutes, longer work at night); a dispatched ci.yml run on the branch covers a change that needs it.
3. ci/check_ci_limits.sh passes a workflow whose trigger key is quoted. Fixed in d6ace0091, with a self-test case.
4. The rustdoc check of directly changed crates runs on dispatched branch runs alone. Boundary: docs-publish.yml builds
   the full rustdoc after each green nightly run.
The reader of the same script in gororoba-pkgbuilds found two more cases: jobs written before the trigger, and the
trigger key spelled as a boolean. Both fixed in d6ace0091, with self-test cases (16 of 16 pass).

Measured: the first pr.yml run ended 35 s after its first job started (spelling 32 s, policy 21 s, nightly-gate 20 s);
the prediction of 60 s held.
