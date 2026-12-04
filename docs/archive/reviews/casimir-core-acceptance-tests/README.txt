Review record: casimir_core: plate pressures and acceptance tests for the worldline estimator

Pull request: gororoba-open #328, branch casimir-core-acceptance-tests. Commit references are full 40-hex hashes reachable from refs/pull/328/head.

Reviewed head: 37e96ff39d2e8f36ac916cc77babf100bca29e99 (one commit over main). Fix commits: db9036c048b9377e4ddf8de2d3b1b3076587f263 (tests) and a9139e2b06b3071323648a3ee1e81d5aa3aa6498 (rustfmt of the re-export list).

Reviewers that ran (owner selection for this pull request: codex, agy Neon Medium as red team; the Advisor last; hosted Codex after the draft round):
- codex (gpt-daybreak-blue, high effort, read-only sandbox, MCP servers off except arxiv and zbmath): 7 findings.
- agy (Gemini Neon Medium, red-team brief): 6 items, 5 defects; it ran three line-targeted mutants on the compute workstation and restored each file.
- Both read one brief that listed six claims with their falsifiers.

Findings and dispositions (C = codex, A = agy):
1. C5, A1: the stream test rebuilt the energy through theta_sigma_average, the helper under test, so a stream mask inside the helper changed both sides; the mutant at the call site failed only by one unit in the last place, because the test divided where the estimator multiplied. Fixed in db9036c048b9377e4ddf8de2d3b1b3076587f263: the test rebuilds each node from raw ChaCha draws, generate_unit_loop and interaction_hit_mask, in the estimator's multiplication order. Measured: masking the stream in the helper or at the call site now gives -0.0077625 against -0.0067829 (a 14 percent gap); each mutant fails.
2. C4, A2: the hit-mask fixture test never ran an estimator, and its second assertion restated the first. Fixed in db9036c048b9377e4ddf8de2d3b1b3076587f263: a FixedMask geometry runs through casimir_energy_at_point; the three single-or-empty masks give exactly zero energy and error, and the both-bodies mask gives -(t_min^-2 - t_max^-2)/(64 pi^2) within 1e-8. Measured: the scoring mutant (|| for &&) gives -15.83 against 0 and fails.
3. C1, A4: the three resolutions shared seed 8127 and per-loop streams, so their estimates were correlated (A computed a correlation of about +0.16) and the independent-error formula was miscalibrated. Fixed in db9036c048b9377e4ddf8de2d3b1b3076587f263: each run takes its own seed.
4. C2: the monotonic-bias check did not establish the n^(-1/2) exponent. Fixed in db9036c048b9377e4ddf8de2d3b1b3076587f263: the test requires the bias ratio between n = 256 and 1024 to lie in (1.8, 2.1); exponents 0.4 and 0.6 predict 1.74 and 2.30. Measured with independent seeds: 1.95 and 1.98 for 256/1024 and 1024/4096.
5. C3, A (issue 210, item 2): loop-count convergence and the separation derivative of the estimator were untested. Fixed in db9036c048b9377e4ddf8de2d3b1b3076587f263: 2,000 against 200,000 loops shrinks the reported error by a factor in (8, 12.5) with agreement within three errors, and the central difference of the extrapolated estimate at a = 1 +- 1e-3 matches -pi^2/480 within three relative errors. Boundary: with common random numbers the plate estimator scales exactly as a^-3, so the derivative test checks the composition, not an independent Monte Carlo quantity.
6. C7, A3: the 50-seed spread test has weak power against 20 to 30 percent miscalibration (C: 32 percent rejection at 20 percent under-reporting; A: pass probability 0.81 at 1.2). Fixed in db9036c048b9377e4ddf8de2d3b1b3076587f263: the test keeps the issue's literal 50-seed check at 1.3 and adds 200 seeds at 1.15, about three sigma of the ratio's chi-square spread. Measured: 200-seed ratio 1.049.
7. C6: per-loop stream k of scalar_parallel_plates_worldline coincides with quadrature node k of casimir_energy_at_point for equal seeds. Fixed in db9036c048b9377e4ddf8de2d3b1b3076587f263 as a doc constraint on scalar_parallel_plates_worldline: estimates compared as independent take distinct seeds. Neither estimator alone is affected.
8. A5: the pressure functions were missing from the crate-root re-exports. Fixed in db9036c048b9377e4ddf8de2d3b1b3076587f263 and a9139e2b06b3071323648a3ee1e81d5aa3aa6498.
9. Codex's issue coverage (close 209 only) and agy's (210 and 212 open as written) applied to the reviewed head; items 2 to 6 above cover the gaps each named.

Structural hypothesis (both reviewers, independently): the leading relative bias of the plate estimator is C n^(-1/2) with C = -180 zeta(3) zeta(1/2) / pi^4 = 3.2438, from the expected overshoot beta = -zeta(1/2)/sqrt(2 pi) of a discretized Brownian bridge at each extremum and the bridge range moments E[R^3] and E[R^4]. Measured (200,000 loops, independent seeds): sqrt(n) times the bias is 2.750, 3.012, 3.091 and 3.122 +- 0.138 at n = 64, 256, 1024 and 4096, rising toward 3.24 with a falling correction. Status: hypothesis; consistent, not decisive. Falsifier: a converged value excluding 3.2438, or a log(n) residual. Cheapest decisive test: a paired design that subsamples one fine bridge at dyadic resolutions, which cancels most of the variance of the differences.

Gate on a9139e2b06b3071323648a3ee1e81d5aa3aa6498 (compute workstation): cargo fmt --check, cargo clippy --all-targets -D warnings and cargo test -p casimir_core --lib (45 passed) all pass.

Reports: the raw reviewer reports carry local paths and stay outside the repository; this record lists each finding they raised.
