Review record: gororoba_algebra: determinant and Cayley-plane adapter on the stored Albert layout (gororoba-open pull request 407)

Tier T3 (workspace review_tier.py: over 300 changed lines, most of them derived registry exports). Prediction and
falsifier were written before the first Rust run: the present determinant gives -160 against -88 on one integer element
and breaks the cubic identity on 56 of 512 unit triples; the run met both, and the three tests pass on the correction.

Readers: gemini-helium-medium on c7d4d05c7 (proceed), gemini-4-neon-high on 4239c264c (proceed),
opencode-go/deepseek-v4.1-flash, reasoning high, on a5923def9 (proceed, no finding).

1. octonion_geometry.rs drew a layout its own constructor contradicts, and its adapter copied x_2 unconjugated (Helium).
   Survives: fixed in 2e5cb0bf6 with a test that fails on the former adapter and passes on the new one.
2. The doc of the complexified type called each element Hermitian with real eigenvalues, while 12 of the 21 surveyed
   elements have |Im det| = 2 (Neon). Survives: fixed in 8e53b8f6d; the doc says which cubic the solver takes.
3. The doc of the complexified det lacked the formula, and a test comment gave the mean of the other survey (Neon).
   Survives: fixed in 8e53b8f6d.
4. The catalog and lane digests of the E-205 output were stale (Neon). Survives: fixed in a5923def9 by the direct edit
   that the E-054 replay used; SQLite holds no digest column.
5. docs/latex holds the former claim texts (Neon). Boundary: generate-latex writes those files, and no gate or export
   target of this change runs it.
6. The formula, the exactness of the f64 comparisons, the callers, the registry diff and the numbers of both surveys were
   recomputed and confirmed by Neon and DeepSeek.

The Advisor tool was unavailable to the session after the third reader (2026-12-25).
