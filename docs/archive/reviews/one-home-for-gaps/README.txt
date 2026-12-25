Review: the lacunae pair is the one home of the gaps (pull request 418), tier T3.

Readers, in order: agy on gemini-4-neon-high, at 035f0c570; opencode-go/deepseek-v4.1-flash at high, at
1bb363351 (verdict: proceed); the Advisor, before the pull request was marked ready.

Findings of agy, and what became of each:
- A gap was dropped when its claim turned Provisional, and L-1658 with it. Fixed: any status outside Partial,
  Inconclusive and Theoretical resolves the gap, and L-1658 is back.
- A resolved row lost its claim_refs, source_refs and priority; L-463 lost C-451. Fixed: it keeps them.
- The 14 rows of the dropped table lost the status they had there. Fixed: the description names it.
- A row titled as a claim gap whose claim does not exist was dropped. Fixed: it is carried forward.
- When a claim returns to an unresolved status, the live row replaces the resolved one. Kept: one id has one row,
  and the file's history holds the earlier text.
- source_manifest.toml bound the pair to the dropped table, and the Makefile listed the pair as input of the
  database build. Fixed.
- path_is_tracked does not normalize a path and marks a pattern such as x_{N}.csv unverified. Kept: a pattern names
  no file, and no recorded path holds ./, .., // or a # suffix.
- Documents still named registry/claims.toml. Fixed, and their digests regenerated on a hosted runner.

The Advisor found no defect in the change and asked for two boundaries to be stated:
- A resolved row keeps the first status it names, so a claim that goes from Refuted to Provisional still reads Refuted
  there; the claims registry holds the present status.
- A hand-written row with the title of a claim gap gives way to the live row while its claim is unresolved. The 300
  rows hold none: every row with that title comes from the claim scan or from its history.

DeepSeek confirmed the six claims of the brief. It noted that the one conflict marker with a new key starts with an
empty historical_marker_ids; the program assigns that field, and the earlier row is in the file's history.
