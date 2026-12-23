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

A third reader, grok 4.7 high (owner's choice), read 473946cd and attacked the
timing for iterative work, against measured run times.

8. grok, a stale manifest blocks a pull request until a long run ends, since
   the guide prescribes a dispatch with full=true: fixed. A make target
   rewrites the digests from the tree in under a second; run on the stale
   manifest of 2abe34d9 it gives the bytes the producer wrote in run
   50959703008. A dispatch without full audits the tip where a result can
   change; run 51114701054 took 14.5 minutes and 19.9 job-minutes.
9. grok, the nightly schedule lacks the Casimir audit, so a push run that a
   later push cancels leaves a gap until the weekly run: fixed. Each schedule
   selects the lane.
10. grok, the digest step adds about 5 seconds to the critical path: boundary.
    It stands on that path and takes under one second on the hosted runner
    (run 51130209035, one-second resolution).
11. grok, the guide says that proof jobs never run on a pull request, and
    proofs.yml does on its own paths: fixed in the guide.
12. grok and Savant, the check trusts the list in the manifest, so a dropped or
    reordered entry passes: boundary. The producer replay on main compares the whole file.
13. grok, a narrower binding than the whole Cargo.toml and Cargo.lock, the
    18.8-minute proofs workflow on pull requests that change Cargo.lock, and
    the 10.9-minute light-4 shard: boundary. Each is separate work outside
    this diff.

agy and Savant read the refresh target and the nightly routing at 15753a31;
both hold all five claims.

14. Savant, a failed git diff leaves every routed lane off, since bash turns
    errexit off in a function that a condition calls, so the fallback that
    selects every lane never runs: fixed in both routers. With a failing git
    diff the old code exits 0 with each lane false, and the new code selects
    the lanes and fails the step.
15. Savant, that fallback would put the audit on a pull request: fixed. It
    follows the event rule.
16. Savant, an interrupted write or an unreadable file leaves a wrong manifest:
    boundary. sha256sum reads each file first, git holds the last manifest,
    and the policy step and the replay reject a wrong one.
17. Savant, the record calls the lane a 10-minute lane beside a 14.5-minute
    run: boundary. The job takes 9.9 minutes and the run 14.5.
18. Advisor, no hosted run covers the later edits, the contract document names
    one writer of the manifest, and the pull-request text describes a part of
    the change: fixed. A dispatch with full=true runs on the final head.

grok could not read the visibility of the repository without a network; the
GitHub API gives public for gororoba-open. The Advisor read d1ad5fd7 last and
found no defect in the code.

Findings: 18. Fixed 9, boundary 8, confirmation 1.

The recipe accepts the current manifest and rejects a stale one, a missing
file, a missing digest, a missing path, a doubled digest, a malformed digest, a
manifest without entries and an absent manifest.
