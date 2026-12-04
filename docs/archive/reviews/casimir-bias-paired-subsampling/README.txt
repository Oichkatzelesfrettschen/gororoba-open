Review record: casimir_core: pure-Rust paired-subsampling record of the plate bias constant (gororoba-open PR 333)

Head under review: 156ebf74. Reviewer, chosen by the owner: agy (gemini-4-neon-medium), on a brief listing claims 1 to 5
below; the Advisor reviewed last. Fixes land in c148c67f; the Advisor asked for an ASCII check of this record.

Findings and their disposition

1. The pairing assertion accepted an unpaired sampler: it required only a positive coarse-fine covariance, which
   independent draws meet about half the time on 20 batches. **Fixed in c148c67f**: the test requires a
   coarse-fine batch-mean correlation above 0.9 (measured 0.979).
2. Flipping the sign of the difference map in every input survives the tests. **Boundary:** the map stays
   unit-triangular and generalized least squares is invariant under any invertible map applied to the data,
   the design and the covariance alike, so the fit is unchanged (agy measured 7.9e-12) and only the conditioning
   degrades. A sign flip in the response alone fails three tests.
3. "Round-trips byte for byte" overstated the test, which compared parsed values. **Fixed in c148c67f**: the test
   also requires format(parse(text)) == text, and the PR body says the parsed values, not the bytes of the
   Python-written file, round-trip.
4. Test tolerance 1e-4 relative where agreement is 2e-12. **Fixed in c148c67f**: 1e-9; the unpaired error 0.01235
   is pinned as well.
5. An asymmetric covariance passed silently, since the Cholesky factor reads one triangle. **Fixed in c148c67f**:
   the fit rejects it, with a test.
6. A leftover `eprintln!` in a test and a level-count check after sampling in the example. **Fixed in c148c67f**.
7. The PR body called the n^-2 shift of 1.7e-3 a model spread above the statistical error; on the Rust record
   and the combined 1.6e7 loops it moves C by +0.5e-3 and -0.6e-3 with delta chi2 below 0.5. **Fixed in the PR
   body**: hypothesis of collinearity, decided by a run that adds n = 32.

Claims 1 to 3 of the brief (GLS reproduction, pairing in the sampler and covariance, the fresh record and its z
scores) were confirmed by an independent NumPy fit and a ten-level chi2 of 9.41 on 10 dof between the two records.

Conjectures carried forward (hypotheses, not run)

- The n^-2 term is absent at n >= 64; one 8e6-loop run with coarse_points = 32 decides it.
- The continuum constant equals -180 zeta(3) zeta(1/2) / pi^4; the combined fit gives 3.243260 +- 0.000676
  (z = -0.82). An analytic O(n^-1/2) defect of E[R_n^4] from the discrete-bridge extremum shift would decide it.
