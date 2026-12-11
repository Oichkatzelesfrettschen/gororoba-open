Review record: gororoba_cli_physics: lag-order, curvature and wedge controls of the associator increment (gororoba-open pull request 343)

Scope. The pull request adds three control families to the staples-cubic-baselines binary for the
associator feature of C-1741: the 192 relabelings enumerated by lag order and channel class, two
curvature energies (the parity stencil (1, -1, -1, 1) and the second difference (1, -2, 1)) and a
wedge product. It adds three prediction files committed before their runs, the point and bootstrap
records of ten run directories, the lag-order table, and associator_lag_order_results.toml with the
verdict of each prediction.

Review. Tier T3 (over 300 changed lines, hard numerics). Two local passes, each by codex as
reviewer and agy as adversarial reviewer on one brief: pass 1 at 95422fcc, pass 2 at 5227b861. The
owner declined the offer of further readers (2026-12-11). reconciliation.txt lists 28 rows for the
23 reported findings, with the source line each cites, the check made against that line and one
disposition each: 21 fixed, 2 stated as limits in the results file, 1 refuted, 4 boundary. The
repair commits after pass 2 (97cdac90, c3200824, e0e62325, 29999d1b, 40de5281, 26751bf4, a0d12516)
were read by neither local reviewer. The Advisor read last: the diff of those commits in the binary,
the control library and the results file, and the reconciliation. The hosted review reads the
final head.

Result. Both reviewers recomputed the fifteen verdicts from the committed records and none moved.
The reviews changed the reading and the tests. The reading states measured conditional gains:
beside the parity curvature over the bispectrum baseline the associator gain has an interval that
contains zero in every arm, and over the six-feature baseline it stays positive in the
prewindow_rolling arm. The runs establish no predictive advantage specific to the canonical sign
table and do not show that the sign table has no role. Pass 2 showed that the one-channel zero of
the associator holds for channel 0 alone. An account that tied the gain of the bit-exchange coset
to Nyquist content entered in a pass-1 repair and was withdrawn: on a steady field plus a pure
alternation the staples are X_0, X_1, X_0 under every lag order, the flexible law makes their
associator zero, and exact arithmetic on six lag orders agrees, so the coset does not read a pure
alternation. Tests recompute every summary and the lag table from the committed records, compare
each curvature draw with the earlier bootstrap on four shared models, and read the separation,
coset and rank counts off the lag table.

Open. No record binds a digest of its resample or inputs. The source of the gain of the
bit-exchange coset is open, and the shared-roughness account of the redundancy of the associator
and the parity curvature is a hypothesis. The class means, correlations and ratios of the reading
beyond the tested counts are session arithmetic with no script retained. The runs use one linear
head at one fold; the results file names the held-out run that would test the reading.

Validation. Hosted CI is the validation authority: 22 jobs passed at a0d12516 (7 skipped by path),
the last head that changes code; the library ran 132 tests and the job that holds
staples-cubic-baselines ran 73, 24 of them of that binary. The head 5227b861 was never compiled
(its validation job stopped at a tool download). The repository format check (dprint check) was
not run; hosted CI runs none.
