# Review record: root multiplicities of E_N by gravity-line level

Three readers. GLM 5.3 (reasoning high) and Mistral 5 Flash (reasoning max) read commit 79bcf7a3f with one brief of six claims,
each with a program of its own; Mistral reported after an interruption at 11 minutes. Iceman, a free OpenCode Go model, read
1f4b9753b with the dispositions of the first two; the paid row ahead of it was closed by its allowance.

| Finding | Reader | Verdict | Action |
|---|---|---|---|
| Capping the multiples in `support` at 3 passes every test | GLM | survives | tests at levels 12, 13 and 15 of E_9; the mutant fails |
| Nonnegative coordinates are used and unstated | Mistral | survives; the property holds, since level 1 generates the positive part | the module text states it with the reason |
| `level(0)` panics in an inner assertion | GLM | survives | `level` asserts a positive level and documents it |
| `mtheory_level_decomposition` has no cost guard | GLM, Mistral | survives as a documentation gap | the growth of the support and the time is documented |
| The assertion messages print `E_{n}` literally | GLM | refuted: the macro captures `n` | none |
| `is_tripotent` accepts 0.5 at a tolerance of 0.4 | GLM | holds; the comment says "up to tol" | none |
| "Norm 2 gives coefficient 1" passes every test | Mistral | survives | see the next row |
| Conjecture: every positive vector of norm 2 is a real root at N = 11 | Iceman | refuted: (1^9, 3, 3) at level 5 has multiplicity 0, and a reflection gives it a negative coordinate | a test holds the vector; the mutant fails |
| A negative outer multiplicity passes silently | Iceman | survives | an assertion |
| The time grows faster than the support | Iceman | survives | the comment says "at least as fast" |
| The cited Lean theorem is on an unmerged branch of gororoba-math | GLM | survives | that pull request merges first |
| i128 overflow | all | none at tested levels; the largest numerator or denominator there is 46 (GLM) | none |
