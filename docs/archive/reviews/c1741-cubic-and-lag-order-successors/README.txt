Review record: registry transition of C-1741 (kept Verified) with two Provisional successors

Scope. C-1741 states a positive ROC-AUC increment of the staple-associator magnitude over the
six-feature baseline. Two sets of committed runs bound what that increment supports: the
cubic-control runs (experiments/identifiability/associator_cubic_control_results.toml) and the
lag-order runs (experiments/identifiability/associator_lag_order_results.toml). Transition event
243 keeps C-1741 Verified with its text (verdict SurvivesChallenge) and registers two Provisional
successors by refines: C-1797 (the increment beside the 24 bispectrum columns and a cubic control
with free signs on the associator support, and the rank of the canonical assignment among sampled
relabelings) and C-1798 (the ordering of the 192 enumerated relabelings by lag trend class, the
two stencil energies C_p and C_2, and the interval of the associator beside C_p over the
bispectrum baseline, which contains zero in every arm). Both successors carry an evidence contract
(evidence revisions 135 and 136). data/output/audit/c1741-cubic-and-lag-order-controls holds the
specification, the source map and the two contracts. No run was made for this change; every figure
is read from a committed results file or record.

Reviewers. codex (gpt-6.2-sol, high) and agy gemini-4-neon-high (adversarial), each read-only, on
one brief per pass: pass one on faa78c57, pass two on the diff faa78c57..4405a3cb. The Advisor
read last, before the apply. Commits 119c2b15 and 5939afe9 (the repairs of pass two and of the
Advisor read) and the commit that holds the applied registry were read by neither local reviewer.

Confirmed by both reviewers in pass one: every figure and derived ratio against its results file,
summary and bootstrap draws; the verdict (events 197, 199 and 202 keep a Verified claim under
SurvivesChallenge); the shape (none of C-1633, C-1742, C-1743, C-1744, C-1754 or C-1782 holds
these contrasts; Provisional fits one-fold measurements); every parser field; the falsifiers (each
names a check on committed files); the absence of private facts. Confirmed by both in pass two:
the contracts pass the evidence parser; E-281 as decisive-experiment id with its stated caveat;
depth_status not_assessed with lift_depth omitted; the source map and its twelve digests; the
allocation of C-1797 and C-1798 by proposal-key order.

Findings.
1. codex, agy (pass one): both successors overstate input admission ("E-281 prepared dataset",
   "an admitted archive"). Fixed in 4405a3cb: each statement opens with the E-281 preparation
   path and its seed-42 fold-0 assignment, without the sealed-protocol and sample-order admission
   of E-281, and names an archive whose input identity remains unverified; the look-ahead sentence
   (samples k to k+5 for a label at k+4, daily-file RMS of the complete held-out file) is added.
2. codex (pass one): the transition omits the mixed verdict of the preregistered prediction P2.
   Fixed in 4405a3cb: exercised_falsifier names the lower-endpoint rule and states that the three
   point gains were below 0.001 ROC-AUC, so P2 was mixed and inconclusive for H0 and H1.
3. codex, agy (pass one): averaging unstated. Fixed in 4405a3cb: 19 control seeds at the point
   stage, three in each bootstrap draw, 18 distinct profiles of 192 score functions, 62 to 73
   percent over distinct profiles, point values without an interval.
4. agy (pass one): successor 2 drops the arm legend and the shared-arms limit. Fixed in 4405a3cb.
5. agy (pass one): successor 1 truncates the sign-table sentence. Fixed in 4405a3cb: every control
   that breaks the Cayley-Dickson sign table is of lower order, so the runs attribute the
   increment neither to the sign pattern nor away from it.
6. codex, agy (pass one): falsifier wording. Fixed in 4405a3cb: "matches or exceeds" (a tie
   defeats strict separation), "the reported inclusion of zero in every arm", and a held-out
   clause in both successors.
7. agy (pass one): the provenance assumption names one set of runs. Fixed in 4405a3cb: neither
   set binds a digest of its inputs. codex (pass two): "equal the earlier records bit for bit"
   overreaches. Fixed in 119c2b15: the lag-order runs match the earlier B, B+A, B+S and B+S+A
   ROC-AUCs at the point fold and in all 100 curvature draws.
8. codex, agy (pass one): the source map overstates transcription, omits two summary inputs and
   the chronology of the prediction files. Fixed in 4405a3cb: the method states that the derived
   ratios are computed for the map and that the hosted unit-test run is documented at a0d12516;
   twelve inputs carry sha256; each prediction file states what it followed, and the boundary of
   successor 2 states that the labeled order strings carry the inverse reading of the lag order.
9. codex (pass one): the computational maps of each branch are not enumerated. Fixed in 4405a3cb:
   two evidence contracts (21 and 23 maps after pass two).
10. codex, agy (pass two): the C-1798 contract restricts the bispectrum models to the curvature
    family. Fixed in 119c2b15: every family fits B, B+A, B+S and B+S+A and the same four with one
    control column (the class-0 point record holds B+S+R+A fits); the 97-parameter count applies
    to every family.
11. codex, agy (pass two): the contracts omit the log transform of the baseline and associator
    columns and the 1e-30 guard of the stencil denominator. Fixed in 119c2b15.
12. codex (pass two): source-map purpose and the key not_stated. Fixed in 119c2b15: the purpose
    names the preparation path, and the key reads limits.
13. codex (pass two): the artifact id resolves to no row. Boundary: registration is the first
    step of the apply; the plan resolved it.
14. Advisor: unresolved_assumptions[0] kept "the E-281 prepared dataset". Fixed in 5939afe9.
15. Advisor: pipes in a statement. Refuted as a blocker: 227 statements of registry/claims.toml
    hold a pipe; the claim-atom export escapes it as it does on 261 lines at the base.
16. Advisor: "add more" against "at or above" of the source key. Refuted: the strict count over
    the relabeled point records is 4 of 19 in every arm with no tie.

Result. The plan matched the prediction recorded before the apply: event 243, C-1797 for the
cubic key and C-1798 for the lag key, two refines relations (ids 140 and 141), status delta
Provisional +2, and the row of C-1741 byte-identical before and after (sha256 of the row
593823b8...61a2c0 on both sides). The committed specification equals the applied one: its sha256
ba2c8f11f2a159dfaf4c5eaf00e9f29c902a5a90af9009530d69b3af51171aea equals transition_spec_sha256 of
event 243 in registry/claim_transitions.toml. The transition timestamp equals the apply time. One
deviation from the predicted file set: registry/knowledge_sources.toml also changes (digests,
sizes and link counts of the regenerated sources). Evidence class of both successors: measured,
at one fold, on an archive whose input identity is unverified; no formal proof.

Validation (a compute host, under the shared lease): gororoba-db artifact register-local (4
retained paths); gororoba-db claim transition fingerprint, plan and apply (source-state digest
12d2afe6...56e9 and the claim-id maximum 1796 checked; the digest is unchanged by the artifact
registration); gororoba-db claim set-evidence for each contract; make registry-export-markdown,
make registry-integrity and make registry-verify-mirrors (exit 0, zero warnings in their logs).
No test suite, Rocq or Lean ran. Hosted CI is the validation authority.

Residual. One fold and one linear head; the three arms share the fold and the draws. Held-out
folds, epochs and spacecraft are unmeasured for these contrasts, as are conditional gains of a
relabeled associator beside either stencil energy. No record binds a digest of its inputs. The
transition tool lists no experiment id on the event: the runs reuse the E-281 preparation path
without its sealed-protocol admission, so E-281 appears in the contracts as the decisive
experiment with that caveat and not on the event.
