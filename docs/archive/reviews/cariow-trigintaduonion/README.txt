Review record: cd_kernel: evaluate trigintaduonion sub-products with the Cariow 2013 schedule

Pull request 354, branch cd_kernel/cariow-trigintaduonion-sub-products. Tier
T3: workspace/review_tier.py prints "303 changed lines (T3 from 301)" on the
repaired head 236d75dd (the first-round head 80626ced had 296, T2). The first
round reads head 80626ced against origin/main 0099e982. agy
(gemini-4-neon-low) and opencode (opencode-go/subq-savant-1.4-free) read one
brief; opencode-go/muse-ember-1.1-free refused with provider.no-route. Savant
could not read paths outside the worktree (the workspace guides and the Rocq
source), so its verdict on the Rocq statement rests on the registry text of
C-1646. Further readers were offered through the question tool at T3; the
owner chose the pair alone. The hosted Codex round is skipped under the owner
ruling of 2026-12-18 (no hosted Codex round until 2026-12-21).

Prediction, recorded before any run: bitwise equality with mul_standard on
all 1024 basis pairs and on integer inputs in [-8, 8], and every component
within 64 * eps * |x| * |y| on uniform [-1, 1) inputs. The tests check f64
value equality, which identifies -0.0 with 0.0, so value equality is
confirmed and bitwise equality stays untested. GitHub Actions run
50518610705 passed all five new tests (rust-validation light-6). The
wall-clock ratio was not measured: nextest hides the output of a passing
test.

Finding | Reader | Disposition
--- | --- | ---
The 64 * eps rounding constant is a sampled margin, not a worst-case bound; a crude count gives several hundred eps. | both | Fixed: the test comment labels the constant an empirical margin for the seeded sample.
"Bit for bit" overstates f64 equality: result[0] = -result[0] can turn 0.0 into -0.0. | agy | Fixed: the comments say the paths agree exactly as real values.
The Rocq theorem proves the schedule, not the Rust transcription. | Savant | Fixed: the comments credit the theorem with the schedule and the basis-pair tests with the product identity; exhaustive basis agreement of a bilinear map is complete evidence for the 32D real identity.
cariow_speedup keeps the label C; at dim 64 the ratio is a lower bound on the speedup. | both | Fixed.
"target" survives in the cariow_repo_bound summary and the table header. | Savant | Fixed: "count".
The module doc writes the doubling formula as AC - DB*. | both | Fixed: AC - D*B, the form of arith::cd_multiply_into.
clippy::assertions_on_constants rejects assert!(488 < 1024) (CI job clippy -p cd_kernel). | CI | Fixed: the line is gone; assert_eq!(488) carries the check.
docs/lions_commentary_cd_kernel.md claims a 4-to-3 recursive reduction with O(N^1.58). | Savant | Boundary: the file is registry document DOC-0098, whose sha256 registry/knowledge_sources.toml records, so a correction runs through gororoba-db with a re-export; a follow-up carries it.
The wall-clock ratio assertion can flake on a loaded runner. | both | Boundary: the assertion now times the Cariow path; it keeps the 3x ceiling of main and makes no speed claim.
The count tests compare constants derived from one constant. | Savant | Boundary: the 488 is structural (four calls, C1636_cariow2013_multiplier_count); an instrumented scalar would need a generic rewrite of the proved schedule's transcription.

Both readers state, as a hypothesis, that the four sub-products share no
general multiplication (the monomial families (a,c), (d,b), (d,a), (b,c) are
pairwise disjoint), so 488 stands for this schedule; sharing H(a), H(b) and
H(conj c) = 2 c0 1 - H(c) saves additions only. A count below 488 needs a
direct factorization of the 32x32 sign table.

A second agy (gemini-4-neon-low) pass on the repair diff 80626ced..236d75dd
found no defect: the repair changes comments, one string literal and the
removed constant assertion only.

Builds and tests run on GitHub Actions; this host takes none. The repair
head is 236d75dd.
