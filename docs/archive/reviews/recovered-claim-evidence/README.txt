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

Second reader in the review order: opencode/flint-v1.1-free on db89afa93 (fix first); the paid row and big-pickle had no
allowance left.

6. 62 corrected statements are wrong. Refuted: the reader took the notes of verdicts.tsv, which describe the old statement,
   as faults of the new one; for C-205 it calls "for generic pairs" wrong because the note reads "for generic pairs only".
   A check of every figure of the 271 statements against the files they cite followed from it. It found figures of lost
   runs that no file holds: seven more statements lose or replace them (C-194, C-195, C-239, C-291, C-320, C-326, C-384),
   C-271, C-352, C-382 and C-383 cite the file that holds theirs, and 24 claims move from "holds" to "correct". The sizes
   of violations are recomputed with their definition (violation_sizes), and the Moufang ratio is counted exactly
   (moufang_exact), which replaces an unretained 1.466 at 1024 by 1.4710.
7. Nine corrections have no row in verdicts.tsv. Boundary: they belong to cayley-dickson-recovered-reruns, to
   staples-cluster-bootstrap and to C-400, as source-map.toml states.
8. Six claims are not rerun and five are refuted. Boundary: this is the result; they change status in the registry.
9. 542 paths of the old locators are absent. Boundary: their absence is the reason for the corrections.

The Advisor on 7a73e671f set four points on the verdicts. Fixed in bed362de8: figures without a stated definition were tried
under several readings, so C-150 and C-372 hold with their definition named and C-192 is not rerun; each figure that differs
carries the disposition of its claim; the rate at which the second reader overturned the first pass is stated.
