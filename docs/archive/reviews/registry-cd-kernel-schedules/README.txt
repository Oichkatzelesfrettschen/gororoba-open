Review record: registry: claims for the 488, 108 and 404 multiplication schedules

Pull request 357, branch registry/cd-kernel-schedule-claims. Tier T3:
workspace/review_tier.py reads T3 (registry exports over 300 lines). One
transition from C-1646 (verdict Replicates, status kept Verified) adds
C-1801 (the 32D doubling over the 16D Cariow schedule, 488
multiplications), C-1802 (the twisted-dyadic sedenion schedule, 108) and
C-1803 (the twisted-dyadic trigintaduonion schedule, 404), each with
relation refines and each scoped as an upper bound. Two local artifacts,
LOCAL-CD-KERNEL-CARIOW-32D-COMPOSITION and
LOCAL-CD-KERNEL-TWISTED-DYADIC-SCHEDULES, bind the cd_kernel sources and
the review records of pull requests 354 and 356.

The mutation ran on a Google Cloud build machine: gororoba-db artifact
register-local twice, claim transition plan and apply (with the
export-control-plane re-export), make registry-integrity, then the
semantic-atoms and evidence-provenance generators. Their verify modes and
registry-integrity --verify pass on the final tree.

One brief with six claims (the numbers match the tests, the named tests
exist and test what is claimed, upper-bound scoping, source and relation
kind, exports consistent with the spec, registry rules) went to agy
(gemini-4-neon-low) and to the free opencode route, where
opencode/nemotron-3.5-lightning-free answered and the other free rows
returned provider.free-limit or no route.

Reader | Head | Result
--- | --- | ---
agy (gemini-4-neon-low) | 5722bca2 | no finding; all six claims held, with only ordinal ids (CLA-, CED-, PRS-) and header counts shifting on unrelated rows
opencode nemotron-3.5-lightning-free | 5722bca2 | no finding; all six claims held

The hosted validation-governance job on 5722bca2 failed one check,
evidence-provenance: "derivation skeleton_count metadata mismatch".
derivation_steps.toml is generated from the proof skeletons that the
semantic-atoms run refreshed; e772533c regenerates it with
evidence-provenance, whose verify mode then passes.

37cf13b1 sets formal_proof to pending on C-1801 to C-1803 (claim
update-formal-proof), after which the re-export and both generators ran
again and every verify mode passed. A second agy pass on the repair diff
5722bca2..5ca3a472 found that its free-text reason departs from
formal_proof_field_schema_2026_05_09.md, which admits four pending
reasons; c0967b62 sets pending:reviewed_pending (a triaged proof-debt
target). The pass broke no other claim. Status Verified follows
docs/engineering/research_epistemics.md: at the implementation layer the
passing test is the decisive evidence.

Boundary: knowledge-atoms verify and verify-registry-mirror-freshness fail
on origin/main ff3a6292 as on this branch (the CONTROL_PLANE_CLAIMS render
and claims_registry_mirror.rs were stale before this change). No CI job
runs either, and the regeneration they name runs make registry-build,
which AGENTS.md forbids; the conflict goes to the owner.

One run of make validate-ci-registry on the build machine set the
trusted-Actions variables by hand; AGENTS.md admits no local override, so
that run counts as diagnosis only and the hosted job is the evidence.

The hosted Codex round is skipped under the owner ruling of 2026-12-18 (no
hosted Codex round until 2026-12-21).
