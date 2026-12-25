Review record: tripotent_topology: zero-divisor witness and the Jordan identity range

Pull request 404. Tier T2 by workspace/review_tier.py (one Rust file, over 100 changed lines).

Readers, each on one commit and one brief. Gemini Helium (medium) read 4473f8336 with seven claims. DeepSeek v4.1 flash and
Hy4 flash, free OpenCode rows, read ba33e2853 with the first pass's dispositions. Gemini Helium (medium) read the fixes of
f3a7af4d1 as a delta. The Advisor read 718085266 with every disposition. Each reader ran the tests in a scratch crate that
compiles the changed file against a copy of the recursive cd_multiply, and an exact integer check of the identity over all
basis 5-tuples.

Finding | Reader | Verdict | Action
--- | --- | --- | ---
A triple product without the conjugate passes every test | Helium | survives | fixed in ba33e2853: a direct assertion on {e_1, e_1, e_1}
The 16D assertion reads one component of the defect | Helium | survives | fixed in ba33e2853: all sixteen components
The module text writes a bare "16D" | Helium | survives | fixed in ba33e2853
A conjugate that also negates the real part, or skips components 8 to 15, passes every test | DeepSeek | survives; the stated mechanism (a global sign) holds for a real middle argument only | fixed in f3a7af4d1
The Jordan tests exercise a test-local helper | DeepSeek | survives | fixed in f3a7af4d1: triple_product is public and is_triple_tripotent calls it
A tolerance of 1e-9 on exact integer products | DeepSeek, Hy4 | survives | fixed in f3a7af4d1: 1e-12
"Holds on the 8D subalgebra" rests on two instances | Hy4 | survives | fixed in f3a7af4d1: all 32768 basis 5-tuples, through a table of the 512 basis products
The scratch crate lacks the workspace lint levels | DeepSeek | survives, outside the repository | the scratch manifest sets them; clippy exit 0 on Rust 1.97.0
The cited Lean theorems cannot be checked in the worktree | DeepSeek | refuted as a defect: gororoba-math holds Tower.mul_mul_self_eq' in FlexibleLaw and Tower.mul_mul_self_eq_self_iff in PotentCounts, namespace CayleyDickson.Tower | none
A conjugate that skips e_8, or components 11 to 15, passes the three sampled middle arguments | Helium, delta | survives | fixed in 718085266: {e_1, e_k, e_1} for every k
(x + x) / 2 overflows where (p p*) p does not, above half the largest f64 | Helium, delta | boundary: both tests return false there for any tolerance in use | none
A mutant that ignores tol passes, since every test passes 1e-12 | Hy4 | boundary: correct at the tested tolerance | none
Intra-doc links and lints beyond clippy::all are unverified outside the workspace | Helium, delta | boundary: the scheduled workspace run decides | a dispatched run on the branch head
The earlier comment called (3 e_1 + 4 e_10) / 5 a zero divisor | Advisor, on the merged pull request 398 | survives | this pull request: nullity 0, and (e_1 + e_10) / sqrt 2 as the witness
The first workspace compile is unproven by a scratch crate on another toolchain | Advisor | survives | the scratch crate rerun on Rust 1.97.0: 9 passed, clippy exit 0

Mutants killed by the tests at 718085266, each run in the scratch crate: no conjugate; every component negated; components
1 to 7 only; e_8 skipped; components 1 to 10 only; the arguments of the third term swapped, in both identity tests;
is_triple_tripotent computed as p^3.

Conjectures the readers raised, each checked by the exact integer computation (numpy int64, all 16^5 basis 5-tuples):

- Helium: a nonzero defect of the identity on a basis 5-tuple (a, b, x, y, z) has one component, at index
  a xor b xor x xor y xor z. Holds on all 147840 violating tuples.
- Helium: four times the defect takes the absolute values 4, 8 and 12 alone; it vanishes when a = b and when all five
  indices are 8 or above. Holds.
- Hy4: the left kernel of e_1 + e_10 equals its right kernel. Holds: both have rank 4 and their join has rank 4.
- Hy4: the identity holds on every 8D octonion subalgebra of the 16D algebra. Holds (proved after pull request 404). A
  subalgebra of a real Cayley-Dickson algebra satisfies the identity exactly when its product is alternative, and every
  octonion algebra is alternative. The whole algebra satisfies it exactly at dimensions 1, 2, 4 and 8. Lean proof in
  gororoba-math at commit 950cb12f201d58f65dbf5e79e0e5544b19c0f627:
  lean/GororobaMath/CayleyDickson/JordanTripleIdentity.lean,
  sha256 05321902737a48ec34a6feae4bed7bb0a8c81f075562ba9912b4427a7bd61a1e,
  theorems CayleyDickson.Tower.jordanTripleOn_iff_isAlternative and CayleyDickson.Tower.jordanTripleOn_univ_iff. Their
  product is twice {x, y, z}, which multiplies both sides of the identity by 4. The computation agrees: of the 15 spans
  of 8 basis elements closed under the product, 8 satisfy both the identity and the alternative laws and 7 satisfy
  neither; the span of indices 0 to 3 with 12 to 15 is one of the 7, with 5568 nonzero defect
  entries and 96 nonzero entries of the linearized left alternator.
