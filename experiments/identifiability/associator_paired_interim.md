<!-- SPDX-License-Identifier: MIT -->

# Conditional associator refits on THEMIS-A

Snapshot on 2026-12-13 at 21:51 UTC. All six decisions are pending.
The first 34 paired file draws cover all three slot calibrations.
The window family has yet to produce a draw. Each row requires 100 draws.

| Family | Calibration | Completed | Positive observed | Mean gain in ROC AUC | Decision |
|---|---|---:|---:|---:|---|
| Slot | daily_file | 34 | 34 | +0.0006005521 | Pending |
| Slot | frozen_training | 34 | 34 | +0.0003371576 | Pending |
| Slot | prewindow_rolling | 34 | 34 | +0.0003785268 | Pending |
| Window | daily_file | 0 | Unobserved | Unobserved | Pending |
| Window | frozen_training | 0 | Unobserved | Unobserved | Pending |
| Window | prewindow_rolling | 0 | Unobserved | Unobserved | Pending |

The 102 results reuse 34 draw indices. The three arms share the file
resamples. Each row still needs at least 98 positive gains out of 100.
With 34 positives, each slot arm needs at least 64 of its remaining 66.
Do not extrapolate from this prefix. A final count below 98 in any row
fails the joint [forecast](associator_conditional_predictions.toml)
at edeec4db. Report all six counts even on failure.

## Two different contrasts

Registry claim C-1799 remains provisional. On seed 42 fold 0, the
[original point comparison](associator_trend_blind_family_results.toml)
compares the gain from the associator A over the six-feature baseline B
with the gain from each random cubic R over B. Its earlier bootstrap
uses only seeds 1000 through 1002. The mean ranking over 19 controls
and the exception at slot seed 1004 remain point observations.

The new statistic conditions on the bispectrum S and a control R.
For each seed i from 1000 through 1018, subtract the file-weighted
ROC AUC of B+S+Ri from that of B+S+Ri+A in the same draw. Average
these 19 differences with weight 1/19. Count the draw once if this
average is strictly positive. A tie contributes zero to the count.
Even a successful conditional forecast leaves uncertainty in the
original marginal ranking and cannot establish a physical mechanism.

## Reproduction and limits

[The retained table](../../data/output/audit/associator-conditional/paired-prefix.tsv)
contains all 80 AUCs, the training RMS, original JSON digest and mean
gain per observed family, calibration and draw. Its SHA-256 is
`f9fc88792b53af72a3d29e54de7e8fbea49d8d30e0f973198a1caa01bce2de16`.
The [preparation record](associator_conditional_results.toml) binds the
scores, file map and catalog. The runner SHA-256 is
`b9df65e588fa05182b4c02357bcb665ac9bd5eb5a58d0d04b32fef67fdb0869c`.

For each row, match the arm and draw to the corresponding bootstrap
JSON under data/output/audit/associator-trend-blind-families/slot.
The training RMS agrees and all 16 shared AUCs agree within 1e-6.
The ordered control hashes match the corresponding 19-member point
record. Recompute each gain from the AUC columns before rounding.
Decimal and binary calculations agree within 1e-14. The final report
requires both families, full draw coverage, successful runner and
verifier exits and reconciliation of the six counts against the raw
summaries. Keep this dated snapshot separate from that report.

The forecast SHA-256 at edeec4db is
`9414328ac0085e8286801c05e6ca69ba8806b9363156dcf40659e9f751dd6d30`.
Draws run from 0 through 99. Each draw and arm crosses 20 control
choices (absent or one of 19 seeds) with both binary switches A and S.
This gives 80 AUCs. The earlier three controls plus absence give 16.
The smallest slot gains in table order are +0.00041790, +0.00020596
and +0.00020884. The anchor tolerance never sets a sign. The threshold
describes resampling stability and supplies neither a p-value nor a
confidence interval.
