Review record: licenses of the extracted paper texts

Scope: the license record of paper texts, one saved article page and paper
figures under data/output/audit. The first change removes two texts, one
figure and three publisher error pages. The second removes three figure
sources and four rendered copies of the same figures.

Readers of b579a740: agy Gemini (Neon low) and agy Claude Sonnet, 2026-12-23.

1. One saved article page has no row (both). Fixed: a page row.
2. Paper figures have no row (Sonnet). Fixed: twelve figure rows. The figure
   of arXiv:1008.0540v1 has no reader in the tree and is removed. Three
   figure sources feed extraction programs. The second change
   removes them; each program takes a directory argument that holds a copy.
3. SHA256SUMS lists absent files (Sonnet). Kept: both lists already name
   files that moved to the documents repositories, and record the bytes of
   the original intake.
4. ansatz-and-history-audit.toml names an absent text (both). Kept: a
   retained record pins that file by digest; cited_table holds the numbers.
5. The Cloudflare page publisher-langevin.html has no row (Sonnet). Kept:
   it holds no article text.
6. Two CSV tables have no row (agy). Kept: they hold numbers and no
   article text.
7. The removed files stay in earlier commits (Sonnet). Outside the scope of
   this change.
8. data/retention/scientific-payloads.json lists PDFs of the same papers
   (Sonnet). Kept: it lists digests and holds no document bytes.
9. The license page of the Langevin text is not retained (Sonnet). Kept:
   the row names its address and the date of the read.

Readers of the second change: agy Gemini (Neon low) and agy Claude Sonnet,
2026-12-23.

10. The test builds of two CUJET programs include the removed stream at
   compile time (Sonnet). Recorded in the use line of its row: a copy at
   the original path serves the tests too. No CI step builds them.
11. The CUJET number tables are absent from the tree (Sonnet). Confirmed:
   the tree holds extraction/summary.toml and the digests of the tables,
   before and after the change. The optics numbers stay in
   vector-extraction.txt.
