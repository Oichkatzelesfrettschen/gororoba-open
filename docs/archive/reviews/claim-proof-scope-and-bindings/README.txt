Review record: registry: supersede four falsified claims, bind 29 to proofs (gororoba-open pull request 409)

Tier T3 (workspace review_tier.py: over 300 changed lines, most of them derived registry exports). Raw reports stay in
ignored files.

Readers: gemini-4-neon-high on 847481fb7 (fix first), opencode-go/deepseek-v4.1-flash, reasoning high, on the resolved
head 331aff10b (proceed, no finding). Both recomputed the four counterexamples, compared the claims files with main cell
by cell, and read the bound theorems at gororoba-math 4070f5249.

1. C-1787 and C-1792 named a hand-picked subset of their theorems, without the lemmas on left alternativity, the
   transfer to the real tower and the second proof file (Neon). Survives: every binding of a claim that the gororoba-math
   claims ledger records as proved now follows the ledger's reference column. The same step binds 20 Verified claims
   whose cited script is in no commit.
2. Four notes worded in this change cited the ledger as their source, and nine notes ended in two periods (Neon).
   Survives: fixed; five notes worded here cite no source for their wording.
3. C-1806 had an empty formal_proof, the note of C-018 spoke of a file its binding no longer names, and the new schema
   sentence sat badly with the one on the pin (Neon). Survives: fixed.

Before the first reader, the Advisor stopped an earlier draft that was never committed. It rewrote C-878, C-1132 and
C-1735 in place under their Verified status, and it added notes that named absent files; the extractor of evidence edges
turns each path in a note into an edge. The three claims took the typed transition instead, and those notes were dropped.

The Advisor ruled last among the local readers, on 5b403ee8e: the change is sound. It set three checks, each run before
the hosted round. Pull requests 412 and 413 leave the database alone, and 410 replays after this one. The pull-request
workflow does not run the registry verify targets, so three of them ran locally (knowledge atoms, artifact scrolls and
evidence provenance, exit 0) and the body says what did not run. No registry file holds a digest of this record.

Pull request 407 landed first and edits the same database, so the mutations were replayed on main 8f6e33759 by the same
generator. The same cells change, and the specifications differ from the reviewed ones in the four timestamps alone.
