Review record: the Casimir audit manifest and its input check

Pull request 381, branch casimir-audit-manifest, tier T3 (it edits the ci
workflow and the Makefile). Two readers, agy on
gemini-4-neon-low and the free opencode-go/subq-savant-1.4-free reader, read
two briefs: the manifest at a29ad817 (five claims) and the check at f0a56503
(six claims). Hosted ci run 51114701054, a dispatch at a29ad817, passes
validation-casimir-audit on the rebound manifest. The recipe reads 24 entries
from it, and a pin search over three sibling repositories finds nothing.

Owner decision (2026-12-22): a pull request compares the 24 recorded digests,
and the 10-minute audit lane stays off pull requests as #259 set it.

Findings and dispositions

1. agy, manifest: all five claims hold, every digest and the identity
   recomputed: confirmation.
2. Savant, manifest: claims 1 to 3 undecided, since its sandbox runs no hash
   and no diff: boundary. agy and the hosted lane decide them.
3. agy and Savant, check: an entry without a path reuses the path of the entry
   before it: fixed. The path is cleared at each entry, and a digest without a
   path fails the count.
4. Savant, check: a second digest in one entry can hide a missing one in
   another: fixed. The path is cleared after each digest.
5. Savant, check: the collector contract does not pin the always() condition:
   boundary. Every earlier step of the job but the checkout continues on error,
   and a failed checkout fails the job.
6. Savant, check: one message covers an absent manifest and an incomplete one:
   boundary. awk names a file it cannot open on the line before.
7. Savant, check: the refresh route omits the directory inside the artifact:
   fixed.

Findings: 7. Fixed 3, boundary 3, confirmation 1.

The recipe accepts the current manifest and rejects a stale one, a missing
file, a missing digest, a missing path, a doubled digest, a malformed digest, a
manifest without entries and an absent manifest.
