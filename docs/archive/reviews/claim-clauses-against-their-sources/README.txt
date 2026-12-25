Review record: registry: supersede 15 claims their sources contradict, repair 49 locators

Tier T3 (workspace review_tier.py: over 300 changed lines, most of them derived registry exports). Raw reports stay in
ignored files. The change is made by one generator script that replays the database mutations; each reader read a draft
commit of its output, and the drafts were never pushed.

Readers: gemini-4-neon-high on the first draft (fix first) and on the second (fix first), then
opencode-go/deepseek-v4.1-flash, reasoning high, on the third (fix first, no finding on the transitions). The Advisor
ruled last and stopped the fourth.

1. The locator of C-691 named the last version of its file, which resolves all 34 mappings; the claim counts 31 and 3
   (Neon). Survives: the locator names the version of e3202b182.
2. C-1390 was repointed although its files give 78.6 percent, 304 MB for both kernels and 3378.52 MLUPS (Neon). Survives:
   C-1390 and C-1391 are superseded.
3. The cause given for C-1490 was a commit that did not touch its test (Neon). Survives: the cause is the six-way tie of
   the CKM order rule, and the result in mass order is retained with the patch that gives it.
4. The note of C-677 called the 16^3 report missing; an earlier version of the same path holds it and gives exponents of
   0.355 to 0.388 (Neon). Survives: superseded. A script then compared every number of the 29 blob-bound claims with every
   version of their files. It found no other contradiction; a note on C-679 names the coupling at which its figure stands.
5. C-1508 and C-1392 each state a clause that their source contradicts (Neon). Survives: superseded. The same finding on
   C-1494 is refuted: see 9.
6. C-1505 and C-675 needed a note (Neon). Survives: added.
7. The named tests of C-1476 and C-1477 print only part of the figures (DeepSeek). Survives: the locators name each test
   that prints one. The baseline 3.3 of
   C-1477 comes from two other tests, 3.2881 and 3.3061 for two other lifts, which the locator and the note now name.
8. The notes of C-1491, C-1492 and C-1527 left out figures that no test prints, and the note of C-1413 kept a fitted gamma
   that the run contradicts (DeepSeek). Survives: added.

The Advisor set three blockers on the fourth draft, each checked at the source.

9. C-1494 states the 6D action of J_k. Its test was changed to the 16D action later, and two drafts read the 16D output
   against it. The comparison test prints the 6D rows, whose signs are opposite for k and 8-k, as the claim says.
   Survives: C-1494 stays Verified, names the comparison test and carries a note.
10. The test of C-1508 uses the CKM order rule. Survives: it was run again in mass order, and it prints the same eight
    rows; the patch and the printout now cover it.
11. The source map said that the kernel times of C-1390 were not held, beside the table that holds them. Survives: the
    sentence is gone. Three of the four times are medians in the table, and no FP32 kernel has the fourth.

Outside the readers, the author found that the six claims on the synthetic MaNGA run have their source in the history, that
the retained parity report had a suffix the repository ignores (it is now a .txt file, and a check confirms that each path
named by a changed locator is in the commit), and that the averages of C-1389 are medians.
