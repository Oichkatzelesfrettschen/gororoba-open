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
