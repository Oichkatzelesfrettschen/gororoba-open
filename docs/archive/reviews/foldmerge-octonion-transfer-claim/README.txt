Review record: refuted FoldMerge transfer onto the octonions (C-1804)

Change: transition event 248 splits C-1804 (Refuted) from C-611. C-1804 reads
the FOLDMERGE candidate of RPT-035 as a transferred A-infinity structure on
the octonions with m_1 = 0 and m_2 the octonion product, which the arity-three
Stasheff relation excludes. gororoba-db claim transition applied it, and the
exporters wrote the registry files. Tier T3 (review_tier.py: line count of the
generated exports).

Readers on one brief of seven claims:
- agy gemini-4-neon-low, head b911b958: all seven hold.
- opencode subq-savant-1.4-free, head b911b958: three hold, one holds in part,
  three unverified because its sandbox denies git and sha256; six findings.
The owner chose no further reader. The Advisor read last.

Dispositions:
1. Savant: the octonion half of the refutation cited a script of another
   repository. Fixed in 31c6b720: the rationale cites
   THM-LEGACY-MinimalUncurvedObstruction and names the triple
   (e_1, e_2, e_4).
2. Savant: m_1 = 0 and m_2 the octonion product are a reading of RPT-035, not
   its words. Fixed in 31c6b720: the rationale names the reading it refutes,
   and the unresolved assumption keeps a deformed transfer outside.
3. Savant: where_stated named the whole export. Fixed in 31c6b720: it reads
   registry/reports_narratives.toml (RPT-035).
4. Savant: C-1804 carries no status_note. Boundary: SuccessorClaimSpec of
   crates/provenance_store/src/claim_transitions.rs has no such field; the
   event rationale holds the reason.
5. Savant: a vacuous clause on the octonion subalgebra. Fixed in 31c6b720:
   the triple generates the octonions and lies in no quaternion subalgebra.
6. Savant: registry/markdown_export/claims_registry_mirror.rs counts 1408
   claims. Boundary: the lag predates this change, whose regeneration does not
   write that file.
7. Advisor: does the cited theorem cover the octonions. Confirmed:
   minimal_uncurved_multiplication_associative of gororoba-math
   rocq/open/theories/MinimalUncurvedObstruction.v quantifies over any carrier
   with m_1 = 0; its sedenion witness is a separate lemma.
8. Advisor: main moved by f4c061ad. Confirmed harmless: it touches no path
   under registry/.

Hosted Codex, one round on 07ebbd90: clean comment at 2026-12-22T01:14:54Z.

Merge with 47580a24: pull request 370 edited the same database, so the merge
takes main's bytes for the thirteen registry paths and replays the transition
from its spec. The C-611 fingerprint is unchanged. The diff against main has
the size of the reviewed one (15373 insertions, 15130 deletions); the
timestamp, the spec digest and last_verified carry the new run.

Verification at 31c6b720 and again on the merge:
- registry-integrity --verify and registry-verify-artifact-scrolls: pass.
- A comparison of the exports with main, after renumbering: the claim
  atoms and evidence edges gain only the C-1804 rows; the knowledge files
  shift source_line and claim_refs.
- GitHub Actions at 31c6b720: 32 checks pass, 7 skip by path.
