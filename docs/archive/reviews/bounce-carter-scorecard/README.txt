Review record: bounce model with one Friedmann equation, Carter constant with mass, scorecard with measured uncertainties

Tier T3 (workspace review_tier.py). Raw reports stay in ignored files.

Readers of the code and the texts: gemini-4-neon-high (fix first), then opencode-go/iceman-contributor-free on the fixed
head. The paid DeepSeek reader did not run: its weekly allowance was spent. The registry transitions and their exports were
made after both readings.

1. The paper kept a paragraph that contradicts the refit, and real-cosmo-fit printed "strong evidence" (Neon). Survives:
   the paragraph and the verdict text state equal fits and the penalty of one parameter.
2. Edge inputs of the public chi-square and fit functions gave NaN, and the optimizer could panic (Neon). Survives: guards.
3. The bound on q was looser than an 80-node quadrature in z resolves (Neon). Survives: the distance is integrated in
   ln(1+z).
4. The Carter tests passed a wrong constant shifted by a multiple of the squared mass (Neon). Survives: a massive
   equatorial orbit, whose constant is zero, now pins the term; the mutation Q + 10 m^2 fails that test alone.
5. Old weights and old PDG numbers stood beside the new ones, and one sigma was misrounded (Neon). Survives: fixed. The
   quark ratios now use the final averages of PDG 2024 review 60, equations 60.6 and 60.9.
6. spectral_index_bounce contradicts the source it named (Neon). Survives: removed, with its two outputs.
7. The selection from 207025 pairs needs a null test (Neon). Survives: test_3blade_scan_match_rate_of_random_targets. Its
   prediction was written down before the run, and every rate fell in the predicted range.
8. q = Omega_m a_b^3 was stated as exact beside a cosmological constant (Neon). Survives: the module states the second
   term, Omega_Lambda a_b^6.
9. The data do resist a bounce close to last scattering (Neon). Survives: the paper and C-1825 give the rise of
   chi-square at two held values of q, and the output is retained.
10. A help text named a subcommand that does not exist (Neon). Survives: removed.
11. The rates did not say at which error they were counted (Iceman). Survives: the scorecard and the document name it.
12. The null test scores a grid, and a generated appendix of another experiment holds the old name (Iceman). Boundary: the
   scan that chose the published pair scores the same grid; the appendix belongs to its own record.

Transitions: C-441 is superseded by C-1825 and C-1499 by C-1826. The registry database was changed by gororoba-db, and the
exports come from make registry-export-markdown. The file data/csv/bounce_cosmology_fit_results.csv keeps its bytes; the
source map of the fit names it as output of the former expression.
