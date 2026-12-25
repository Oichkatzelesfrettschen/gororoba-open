Two-minute checks on pull requests, long checks at night

Predictions, written before the first run of pr.yml (2026-12-25):
- A pr.yml run ends within 60 s of its runners' start; policy, spelling and nightly-gate each stay under 45 s.
  Falsifier: a job of this pull request above 60 s.
- The first ci.yml run on main takes between 25 and 70 minutes, and every selected job group ends in success.
  Falsifier: a red group, or a job at its own limit.

Baseline (2026-12-24): 21 successful pull-request runs of ci.yml had a median of 981 s and a maximum of 2246 s, and
17 of proofs.yml a median of 1151 s and a maximum of 1977 s.

Readers and findings
