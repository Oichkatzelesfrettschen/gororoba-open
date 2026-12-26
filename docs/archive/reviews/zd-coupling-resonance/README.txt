Review record: rerun of the coupling sweep behind C-1165

Tier T3 (workspace review_tier.py: over 300 changed lines, most of them traces and derived registry files). Raw reports stay in
ignored files.

First reader: gemini-4-neon-high on 6e20dd011 (fix first). It recomputed all 64 summary rows from the traces, simulated the
BF16 kernel independently, and read the three solver defects as stated.

1. The wave is a sound wave of the fluid, not a lattice mode, so its survival does not refute every reading of the claim. Fixed
   in f313b6095: the transition, the source map and MASTER_SYNTHESIS.tex rest the refutation on the control, which holds no
   resonance, and name the untested question of a true BF16 rounding cycle. The reader holds Refuted to be right.
2. bf16_momentum divided the gain of 4 steps by 5, since a CUDA step stores the fields it reads. Fixed in f313b6095 with a rerun:
   0.7373, 0.4956 and 0.0000, as predicted before it.
3. The CUDA traces ran one step behind their labels, and the lane synchronized twice. Fixed in a2328734 with a rerun of the sweep:
   the ratio stays 1.027 and every verdict stays.
4. The status note of C-1165 still said "Verified". Fixed in f313b6095, and in C-113, the only other refuted claim of the recent
   transitions with such a note. Boundary: last_verified has no command that changes it.
5. The damping exceeds nu k^2 by 8 to 16 percent, and the bound needs the center of the periodic window. Fixed: a dated note in
   predictions.txt, with the prediction kept as written.
6. Wording: the peak at f = 0.2 against the strongest power, the precision of the reruns, the CUDA kernels against the CPU solver,
   the rows of the control sweep, the times of the predictions and a rounded frequency. Fixed in f313b6095.
7. The count of samples in a comment, an unchecked tau, trailing white space. Fixed in a2328734 and f313b6095. Boundary: the CUDA
   lane runs one setup per coupling, so its thread scope holds one run.
8. Beside the change: the fallback kernel of kernels.cu inverts 1/tau too, the force loop of phase1_collision_range covers all
   cells per slab, and phase2_streaming stores the velocity without the half force, a constant shift of 0.08 percent here.
   Boundary: recorded with the solver defects for a change of their own. Two stronger tests, a grid-scale mode on repaired
   BF16 kernels and a wave of a hundredth of the amplitude: Boundary, both belong to the question that this rerun leaves open.

Second reader: opencode/iceman-free on f313b6095 (fix first). It recomputed
the window powers and ratios and confirmed that each CUDA sample is the state of its label. It holds Refuted to be right.

9. The new note of C-113 names no evidence. Fixed: it names the transition and the folder.
10. The damping excess is 36 and 16 percent, not 16 and 8. Fixed: both are right for their method. A least-squares fit of one
    damped cosine gives 16 and 8, the logarithm of the swing 35 and 15, and the rate rises along the trace; the note gives all.
11. A window power was rounded to 3.0915 in place of 3.0913. Fixed.
12. "Constant kinetic energy" has no retained trace behind it. Fixed: the text derives it from the strongest peak, 2.7e-50 at an
    energy of 9e-5, and the source map says that the old run kept no trace.
13. The verdict column alone misleads on rows without a maximum in the window. Fixed: the source map states the rule.

Last local reader: the Advisor on d7a1920b5 (Refuted stands).

14. The cuda lane was not rerun after the move of the shared functions. Fixed: its FP32 sweep gives a table that is byte for
    byte first-rerun-fp32.csv.
15. MASTER_SYNTHESIS.tex says "mean energy" where only the final energy is retained. Fixed.
16. Text that states the result elsewhere. Fixed: registry/new_claims.toml, an intake file of 2026-03-25, still called C-1165
    verified; it now carries the status and the note of the registry. A search for the words found no other place.
17. C-1165 stands under the solar-wind experiments E-114 and E-117. Boundary: the id first named a claim on Pioneer and
    Voyager densities. It was given a second time on 2026-03-25 (44432c671), and the first claim was dropped after 2026-03-29.
    The repair is recorded for a change of its own.
18. The compiler version, the time of the C-113 transition and the large diff of claims_evidence_edges.toml. Refuted: the pinned
    compiler is 1.97.0, the transition is of 2026-12-26, and without the running numbers the diff holds only C-1165 and C-113.

Hosted reader: Codex on c87a1f2e4 (one finding).

19. The new module has no SPDX header. Fixed: reference.rs carries the MIT identifier of its crate.
