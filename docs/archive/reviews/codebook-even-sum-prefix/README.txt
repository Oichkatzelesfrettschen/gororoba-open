Review record: S_base as a prefix of the even-sum vectors

Pull request 412, branch codebook/even-sum-order, against main bccbf8c96. Tier T2 (workspace review_tier.py). agy
(gemini-helium-medium) read commit 602a5f912; two free opencode rows, Beam contributor and Iceman contributor, read the
resolved commit 3a1d948e4. The Advisor read c61b67f73 last and accepts every disposition, with the wording of one corrected. Raw reports stay in ignored files.

Claims put to the readers

1. No predicate or public function changes behavior.
2. On {-1,0,1}^8 even sum and even weight are one condition, and S_base is the first 2187 of the 3281 even-sum vectors in
   lexicographic order.
3. The tests compile under edition 2024 and pass clippy with warnings as errors.
4. The tests fail on a swapped row, a missing row or a changed digit order.
5. The comments are true and agree with the other comments of the two crates and of cd_kernel.

Evidence

- ci workflow run 51729296083 on 3a1d948e4 (dispatched, scope of the branch): success; its log shows the four new tests passing
  and clippy clean on algebra_analysis and algebra_experimental.
- All three readers enumerated the 6561 vectors in Python and confirm claim 2; agy also compared the five tables row by row.

Finding | Reader | Disposition
--- | --- | ---
Comments that repeat even weight as a separate condition: lambda_predicates.rs (Lambda_4096), lattice_arith.rs, filtration.rs. | agy | Fixed in 3a1d948e4.
The same in codebook.rs, prefix_chain_theorem.rs, cd_external.rs and cd_kernel. | agy, both opencode rows | Boundary: those lines list the conditions the code tests, the summary strings are output of public functions, which claim 1 keeps, and cd_external.rs is pinned by digest in another repository. The lines that derive the conditions from the octonion algebra wait for the decision on claim C-589.
The curated-table test indexed a field without a check. | agy | Fixed in 3a1d948e4: a short line reports itself.
x = |x| (mod 2) used the equality sign. | agy | Fixed in 3a1d948e4.
cd_kernel records Lambda_1024 with 1026 points, while algebra_analysis excludes the two extra points. | agy | Outside this change: claim C-1513 records that predicate as it stands.
super::super of the test module is the crate root, so the imports fail. | Beam | Refuted: super is filtration and super::super is cd_external; the hosted run compiled the module and passed its tests.
A swap beyond row 2048 passes. | Beam | Refuted: load_lattice_points(dim)[..] is the whole table, so a further row fails the length and a swapped one the order.
The weight test in the code is now called implied. | Beam | Boundary: the predicate keeps its behavior; a comment states the implication.
