Review record: gororoba_cli_physics: sampled trend-blind cubic control families of the associator increment (gororoba-open pull request 345)

Scope. The pull request adds two control families, trend-blind-window and trend-blind-slot, to the
staples-cubic-baselines binary for the associator feature of C-1741. Each family is the exact
null space of the first-variation window or slot conditions, solved in modular integer arithmetic,
with the canonical and relabeled associators fenced out; 19 seeded members per family are scored at
the point stage and the first three in 100 paired whole-file bootstrap draws. It adds the
predictions file committed before any scored run, the point and bootstrap records, the results file
with the verdict of each prediction, and an ignored exploratory test that measures the norm share
of each member on the per-block sign variants of the associators.

Review. Tier T3 (over 300 changed lines, hard numerics). Three local passes, each by codex as
reviewer and agy as adversarial reviewer on one brief (db2a3a6e, 84bebaaa, b9e7ec70), then two further
readers the owner asked for at 0142be9d: muse-ember-1.1-free through opencode with tools, and
glm-4.7-flash as a single prompt without tools (no free GLM route with tools answered). The Advisor
read last at 60351af5. reconciliation.txt lists 30 rows, each checked against its cited source:
19 fixed, 8 boundary, 2 refuted, 1 checked without change.

Result. Both first-pass readers recomputed the verdicts from the committed records, and no later
reader moved one: T0 and Q1 hold; W1 to W5 and Q2 to Q5 fail. The reviews changed the reading, the tests and
two measurements. The reading is scoped to the 19 point members and the three bootstrapped members;
the isotropic reference of the norm-share measurement uses the dimension of the sampled space; the
committed-record test regenerates the digests and both response arrays of every record from the
family seeds.

Open. Admission outside resume checks digest format and distinctness and does not bind a digest to
a form; resume and the committed-record test bind them. Resume trusts the scores of its own output
directory. The runs use one linear head at one fold. Whether a member's gain comes from an
associator component is open; a same-fold ablation would test it.

Validation. Hosted CI is the validation authority: run 49004013771 at 60351af5 concluded success,
and the shard that holds staples-cubic-baselines ran the committed-record test. 9472a016 changes one
doc comment after it. On a compute host at 60351af5: the binary's tests (27) and the library filter
(23, 1 ignored) passed, clippy with -D warnings was clean. Stable rustfmt with the repository
configuration reports 99 hunks in the main copy of the binary and 116 in the branch copy; nightly
rustfmt and dprint were not run, and hosted CI runs no format check.
