Review record: claims that cite deleted tests

Readers of e6d6fc523: agy (Gemini) and DeepSeek. A third reader (Mistral) ran out of time and left no answer.

Both recomputed the counts with scripts of their own and confirm clifford_basis_product, the counts behind C-551, C-556,
C-560, C-561 and C-583, the table of C-1341 and the commands of E-002.

Repaired:
- C-1836 called 84 planes at dimension 32 lifted; 42 are, and 42 repeat them in the upper half
- C-1529 rested on a test without an assertion; it is Provisional
- C-720 stated an energy above the ideal-mirror value, from a function whose reflection root and measure are wrong; it is
  Refuted, and C-1837 states what the tests of casimir_lifshitz_energy hold
- the matrix test accepted a sign other than 1 and -1 and a blade outside the algebra
- the composition law, the Jordan product and the squares at dimension 4 were tested at one point; a basis decides them now
- C-546 to C-550, C-553, C-563, C-591, C-613, C-615, C-868, C-876, C-1242, C-1243 and C-109 claimed more than their tests
- C-1831 and C-1834 did not cite the test of their last sentence
- the reason for C-1315 now names jacobi_backend_sweep, which compares whole spectra and no null space

Kept:
- the bound 0.03/r^2 in test_hamiltonian_constraint_vacuum_painleve is a measured one; C-875 no longer states it
- casimir_energy_density stayed in optical_database.rs at that commit. It is removed since; the digest of the file in
  data/output/audit/vacuum-composition/model-input-SHA256SUMS belongs to an older state
