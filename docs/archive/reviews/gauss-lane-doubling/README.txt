Review record: lane-major three-product doubling apply

Reviewed 2026-12-23, tier T3 by workspace/review_tier.py. One brief
handed each reader the pull request's text as the claims and six ways
to refute it (a wrong result or a passed check that should fail, a
check that cannot fail, an equivalence that breaks, an unsupported
number, registration, unsafe or unchecked code).

Readers:

- agy gemini-4-neon-low (workspace/agy-review.sh), head 90278f2d: no
  findings.
- opencode opencode-go/subq-savant-1.4-free#high
  (workspace/opencode-redteam.sh --visibility public), head 90278f2d:
  four findings, static read.
- opencode opencode-go/deepseek-v4.1-flash (owner's standing choice for
  this queue), head 050f48d1: no findings.

Findings and dispositions:

1. The CorrectionForm variant docs gave the step total (6m - 4, 5m - 3)
   beside the top products, which reads as the top's own count, and the
   module doc named 6m - 4 alone. Holds as a wording defect. Fixed in
   050f48d1: each variant states the top count (3m - 2, 2m - 1) and the
   step total apart, and the module doc names the shared form.
2. The pull request stated equality with cd_multiply "on integer
   operands"; the code's contract is operands whose intermediates are
   integers below 2^53. Holds. The pull request text is narrowed to the
   code's contract; the code is unchanged.
3. The bench doc said "to a relative 1e-12" for a guard that compares
   each component against 1e-12 of the largest dense component. Holds.
   Fixed in 050f48d1 (doc text). The guard stays a pre-timing sanity
   check; the exact comparison is the basis test against
   left_mult_operator.
4. The timing result stood in a pull request comment, and the bench
   workflow runs the test binary with several test threads. The first
   half holds: the table moves into the pull request text. The second
   half is accepted as a stated limit: the times are minima of 7 runs
   on shared hosted runners and rank the candidates only; the
   multiplication counts are the exact claim.

Checked by the second reader and holding: 3*108+77 = 401, 3*108+92 =
416, 3*404+157 = 1369, 3*404+188 = 1400; the scratch length
(5m + 1) * lanes; the basis test's oracle is cd_multiply-based and
independent of the schedule.
