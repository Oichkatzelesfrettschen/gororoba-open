Review record: registry, data_core: rerun four CSV tables, correct the fiber claims, read unmeasured SDSS magnitudes as missing (gororoba-open pull request 446)

Subject: four tracked CSV files held other results than their registry
records. The reruns showed that claim C-572 contradicts the census it cites,
and that the SDSS parser took the export's -9999 for a magnitude.

Tier: T3. Each reader worked read-only on one head with claims and their
falsifiers:
1. The four files equal the rows, sizes and digests of PC-0002, PC-0037,
   PG-0014 and PG-0030.
2. The census digests of the two source catalogs are right, and no current
   file states a former number of these tables.
3. The parser maps -9999 to a missing magnitude and changes no other field.
4. C-572 holds for every row of the census and agrees with C-524 and C-570.
5. The exports carry the new texts wherever the old ones stood.

Readers:
- Gemini Neon high, 0bdc84358
- DeepSeek V4.1 Flash high, 0d9628329
- Mistral 5 Flash max, 0d9628329
- the Advisor, last, on d261a86fb and every disposition

After the Advisor, main was merged and the final claim texts were replayed
once on its registry, so that the revision log holds one wording of each.

reconciliation.txt holds each finding and its disposition.
