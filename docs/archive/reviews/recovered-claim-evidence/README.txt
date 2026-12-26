Review record: evidence for claims whose cited files left the tree

Tier T3 (workspace review_tier.py: over 300 changed lines, most of them derived data and claim corrections). Raw reports
stay in ignored files. The registry database is not yet changed: data/output/audit/cayley-dickson-algebra-claims/specs holds
the content corrections that a later commit applies.

First reader: gemini-4-neon-high on 827338125 (fix first).

1. The source map gave figures of C-082 that no retained file or test holds, and said the script of C-075 ran unchanged.
   Fixed in 7e137c7bc: the map names the source of each old figure and the package paths the script needs. The rerun of
   C-082 is now retained (cayley-dickson-recovered-reruns/result.json), with the fit to 1024.
2. The list of what the Staples files do not hold was incomplete. Fixed in 7e137c7bc: it names the 815 days, the
   scramble seed and support, and the permutation.
3. Both new tests accept the negated, the opposite and the split sign rules. Fixed for the negated and the split rules, and
   for a rule with one changed sign, by the identity census (02276154a), which fails on each. Boundary for the opposite
   rule: conjugation maps it to the same algebra, so no identity tells them apart.
4. The comment on f64 left out the bound on the significand, and the module text stopped at 64. Fixed in 7e137c7bc and
   dee011a7a. Boundary: the test of the mean overlaps closed_forms_equal_enumeration on the count from 4 to 64 and
   extends it to 256.
5. Digests, schema and paths: no finding.

Reader of the verdicts: claude-sonnet-5-6 on the 234 claims first marked as holding. It read all of them and disputed a
clause in 28. Taken over: 27, of which nine were recomputed with separate code (clause_checks.script.txt) and the others
from the retained figures or in further_checks.script.txt. Boundary: C-284, whose 1/sqrt(D/2) is stated as an approximation
and lies 9 to 14 percent low.

Second reader in the review order: opencode/flint-v1.1-free on db89afa93 (fix first).

6. 62 corrected statements are wrong. Refuted: the reader took the notes of verdicts.tsv, which describe the old statement,
   as faults of the new one; for C-205 it calls "for generic pairs" wrong because the note reads "for generic pairs only".
   A check that some cited file holds each stated figure at its rounding followed from it. It found figures of lost
   runs that no file holds: seven more statements lose or replace them (C-194, C-195, C-239, C-291, C-320, C-326, C-384),
   C-271, C-352, C-382 and C-383 cite the file that holds theirs, and 24 claims move from "holds" to "correct". The sizes
   of violations are recomputed with their definition (violation_sizes), and the Moufang ratio is counted exactly
   (moufang_exact), which replaces an unretained 1.466 at 1024 by 1.4710.
7. Nine corrections have no row in verdicts.tsv. Boundary: they belong to cayley-dickson-recovered-reruns, to
   staples-cluster-bootstrap and to C-400, as source-map.toml states.
8. Six claims are not rerun and five are refuted. Boundary: this is the result; they change status in the registry.
9. 542 paths of the old locators are absent. Boundary: their absence is the reason for the corrections.

Third reader: gemini-4-neon-high on d7010eaa3 (fix first). It read all 82 corrected statements, tested 74 of them and 45 of the 180
marked as holding, and checked the 44 reasons. Each figure below was recomputed with separate code (reader_checks) before a
statement took it.

10. C-388 calls the norm of the difference a relative error. Fixed: named as the norm for unit vectors.
11. C-181 is false at dimensions 1 and 2, and its figures had no retained file. Fixed: it starts at 4, with recomputed figures.
12. C-393 gave means over general unit elements for a statement on imaginary ones. Fixed: 1.34 to 1.75 and 0.41 to 0.12.
13. C-162 calls elements with annihilator 0 zero divisors. Fixed.
14. C-185 kept old deviations that C-258 and the retained run contradict. Fixed: 0.091, 0.093, 0.058 and 0.030.
15. C-194 calls distances between products a spread of norms. Fixed.
16. C-394 and C-413 need the absolute value, and C-413 the ratio to the norm. Fixed.
17. C-213, C-214, C-143, C-149, C-152, C-164, C-205, C-210, C-251, C-264, C-288, C-316, C-134 and C-137 leave out unit,
    nonzero or generic elements, or the pairs meant. Fixed.
18. C-110 gives three ranks of a tensor with four indices. Fixed: four ranks.
19. C-234, C-223, C-197, C-253 and C-358 state sample means outside the exact bounds. Fixed.
20. C-258 and C-281 call the mean ratio unbiased. Fixed: the squared ratio has mean 1.
21. C-352 writes the commutator identity with the product. Fixed.
22. C-236, C-250 and C-299 give the wrong name to their identity. Fixed: middle Moufang, right Bol, middle Moufang.
23. C-212 calls geometric growth bounded, and C-287 states a growth that belongs to normal entries. Fixed.
24. C-126 states ratios with other denominators than the cited file. Fixed: denominators named, figures recomputed.
25. C-150 and C-372 were edited but marked as holding, and C-150 kept the limit 1.45. Fixed: both marked as corrected, limit
    sqrt(2).
26. C-158, C-159, C-268 and C-346 each hold a false clause. Fixed.
27. C-256, C-186, C-138, C-175, C-199, C-265, C-332 and C-350 cite files without their figures. Fixed: the first six cite a
    file that holds them; the sizes of C-332 and C-350 did not reproduce and are replaced.
28. C-240, C-329, C-360, C-396 and C-184 need a qualifier or a plain form. Fixed.
29. The reasons for C-006, C-050 and C-067 leave out a surviving table and the origin of the rerun scripts. Fixed.
30. The formula for the Moufang ratio holds for every level, with a derivation. Boundary: the statement keeps the counted
    dimensions until a proof is checked; the two parts of the count agree with the derivation at 16, 32 and 64.

The Advisor on e746bde73 (fix first). The registry change was reverted and replayed on the corrected files.

31. The bracket ratios of C-126 came from a script that used two vectors twice. Fixed: nine independent vectors give 1.95 to
    1.99, as the old statement had it.
32. The check of item 6 accepts any number of a cited file and lets an old figure match itself. Fixed: two checks compare each
    figure with the retained value of the same quantity and dimension, within four standard errors. 40 statements
    marked as holding take retained values. The figures still without a holder are limits, bounds, exact counts and lists.
33. C-358 and C-388 state figures beside the exact ones. Fixed.
34. The bytes of the recovered C-050 script were in the tree. Fixed: removed; its digest stands in the reason.
35. C-131 is refuted and C-139 corrected for the same false clause. Fixed: both are refuted.
36. The proof was cited by name alone. Fixed: file, digest and commit stand in source-map.toml.
37. C-122 cites sampled figures for an exact formula. Fixed: alternativity_exact counts it at 8 to 256.
38. The locator of C-400 is an arXiv identifier. Fixed: it is the link to the paper. An earlier disposition left it, and
    claims-verify then failed on it in the full CI run.

The hosted Codex round on 63cc1518c, one finding.

39. source-map.toml lists digests of 11 transition files that do not match. Fixed: the list was refreshed while the files
    of the earlier replay were present. It now covers the evidence that exists before the registry change, and the
    registry holds the digest of each transition file (claim_transition_events, transition_spec_sha256).

The Advisor on 7a73e671f set four points on the verdicts. Fixed in bed362de8: figures without a stated definition were tried
under several readings, so C-150 and C-372 hold with their definition named and C-192 is not rerun; each figure that differs
carries the disposition of its claim; the rate at which the second reader overturned the first pass is stated.
