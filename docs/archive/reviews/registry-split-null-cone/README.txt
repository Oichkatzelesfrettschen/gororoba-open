Review record: cd_kernel: bench the mod-p nullity fold and record the split null cone

Pull request 380, branch cd-kernel/level-fold-bench. Tier T3 (registry exports
over 300 lines). A transition on C-812 (verdict Replicates, status kept
Verified) adds C-1805 with relation refines, and a content correction gives
C-812 locators the tree holds. The bench gains the mod-p nullity group, and
the SIMD module states the target features its f64x4 products need.

The mutation ran on a Google Cloud build machine: gororoba-db artifact
register-local, claim correct-content, claim transition plan and apply, claim
update-formal-proof, then make registry-export-markdown. It ran twice. The
second run started from the registry of main, so the branch holds one
transition.

One brief with five claims went to two readers of 34e01cc8.

Reader | Route | Result
--- | --- | ---
agy (gemini-4-neon-low) | agy-review.sh | 5 findings; it ran the two mod-p tests
opencode subq-savant-1.4-free, high | opencode-redteam.sh | 9 findings; its shell was denied, so it checked by reading

Finding | Reader | Disposition
--- | --- | ---
formal_proof takes external: for a sibling repository, which the schema defines for published literature | both | Accepted: the schema document defines the locator external:gororoba-math:PATH@COMMIT#THEOREM, and says why its commit differs from ci/gororoba_math.pin
SplitNullCone.lean does not prove the case of nonzero norm, and the row does not say so | both | Accepted: the boundary names AlternativeIdentities.lean, normInv_mul_mul_of_le_three, for it, and where_stated cites that file
the falsifier leaves out the bound at every level, and the exercised one names F_3 octonions alone | both | Accepted: both are restated
d/2 is no nullity at d = 1 | Savant | Accepted: the statement says that no element of dimension 1 has norm 0
the evidence of C-812 names a registry file and tests the tree does not hold | Savant | Accepted: it cites the taxonomy report and the census test
the module has run-time dispatch in its avx2_primitives calls | Savant | Accepted: the note separates the two
the f32 product claims twice the throughput through f32x8, which no line uses | both | Accepted: the comments say that its leaves are scalar
arith.rs calls the flat SIMD product faster without its condition | Savant | Accepted: it points to the target features
the artifact id LOCAL-CD-KERNEL-SPLIT-NULL-CONE is not registered | agy | Refuted: table artifacts of control_plane.sqlite3 holds it; no TOML export lists local artifacts by id
the claim pins another commit than ci/gororoba_math.pin | Savant | Boundary: that pin serves the Rocq checks; 9a8b4f0f is a fully gated commit

Neither reader found a fault in the elimination, the overflow bound, the
operands on the null cone or the timed loops.

The comment and schema findings are fixed in 83587fc7, the registry findings
in bce40bfd. Both readers name four of the ten rows, so 5 and 9 findings
make ten.

The owner was offered further readers on bce40bfd and chose none
(2026-12-22). The Advisor read that head with the dispositions above and
overturned none. Its points:

Point | Disposition
--- | ---
C-1805 refines C-812, but its norm is the sum of squares, so it says nothing about the split-signature algebra over the reals | Boundary: the schema lists the relation kinds without a definition. Over a field with a square root of -1, such as the complex numbers, the two algebras of dimension 8 are isomorphic. Over the reals the sum of squares has no zero, C-1805 gives nullity 0 there, and C-812 and its census of the split signature stand on their own
the claim names its proofs by path and commit without digests | The digests at 9a8b4f0f: SplitNullCone.lean e5b77cb3930a0aadd0fd3813b823f411f793921b3071c31545793679a76c0ad8, AlternativeIdentities.lean 5f5d928d10765e3e23d7dbd0a8a4429878b4a06ee4301a4dd4bf0ca88af8be25
