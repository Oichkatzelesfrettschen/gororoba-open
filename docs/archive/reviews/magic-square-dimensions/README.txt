Review record: algebra: shared E8 coordinate basis and Freudenthal-Tits dimensions

Pull request 342, branch magic-square-dimensions. Tier T3 by size (839
changed lines). The round reads head ba726b37 against origin/main 36cfac8c.
Codex (gpt-6.2-sol, high) and Neon (gemini-4-neon-high) read one brief. Both
derive by hand the 240 roots, the E8 Cartan table of the shared basis, the
72-root E6 subsystem with its Cartan matrix, and all sixteen Tits dimensions
(rows 3 8 21 52 / 8 16 35 78 / 21 35 66 133 / 52 78 133 248).

Finding | Reader | Disposition
--- | --- | ---
Under --no-default-features --features lie, test builds import physics-gated modules (exceptional_bridge tests, mult_table tests). | Neon | Fixed by inspection: the Cayley-plane test, its import and the mult_table test module require the physics feature. No CI job builds the lie-only test configuration, so the fix stays unbuilt there.
The compatibility table keeps the legacy cell (2, 3) at A2 while (1, 27) moves to F4; both old values are wrong. | Neon | Fixed: legacy inputs 1 and 3 name the real and complex columns everywhere, (2, 3) now gives A2xA2 of dimension 16, and a test pins seven legacy inputs with explicit names and dimensions.
Public compatibility outputs change: (1, 27), Jordan dimensions 6, 9 and 15, verify_symmetry on unknown pairs, the E8 compatibility simple roots 6 and 7 with their Cartan entries, and the octonionic isometry label. | both | Boundary: each change corrects a wrong value (the old eighth simple root had odd minus parity and lies outside E8); no workspace caller reads them, and the pull-request body lists them.
The Atlas comparison checks the published Cartan table and the root set, while the simple-root vectors of atlas-embeddings 0.1.1 form an eight-node path. | Codex | Fixed in documentation: the bridge states that its Cartan check reads the published table and that a simple-root correspondence needs its own check. The source of atlas-embeddings 0.1.1 (src/e8/mod.rs, simple_roots) lists e_i - e_(i+1) for i = 1..6, e_7 + e_8 and the all-minus half-root, whose Gram matrix is the eight-node path A8; the inconsistency is upstream.
E6 weights and the Casimir input depend on the ambient frame. | Codex | Fixed: e6_simple_roots and highest_weight_27 name the frame of crate::e8_basis.
The heterotic split returns labels, and its documentation called it the standard-model gauge plus a GUT. | both | Fixed in documentation: the method describes the SU(3) x E6 subgroup chain of the standard embedding and points to the root-level split; the new branching test carries that split.
Tits documentation: Der(C) = 0 justified by commutativity, Der(J3(A)) written for parameter b, H3 and J3 mixed, sp(6) beside sp(3). | both | Fixed.
The Atlas module documentation advertises edge counts and reports sign classes. | both | Fixed.
e8_basis.rs lacks the SPDX header and its own tests. | both | Fixed: the GPL-2.0-or-later header of the crate, and two core-feature tests (240 distinct norm-two roots containing the simple roots; Gram matrix equal to CARTAN).
simple_coordinates truncates a float sum to an integer. | Neon | Fixed: it rounds; the sums are exact half-integer products today.
Sibling tables in lie/kac_moody and lie/e7 still repeat E8 literals. | Neon | Boundary: outside the modules this change unifies; a follow-up moves them onto e8_basis.
A positional consumer of the root list exists (experimental_protocols rod_id). | both | Refuted as a regression: the new generator keeps the old loop order, so every index keeps its root.

Both readers propose the branching of E8 over E6 x A2. The new test
lie::e6::root_system::tests::e8_roots_branch_over_e6_and_a2 bins the 240
roots by the A2 Dynkin labels (x0 - x1, x1 - x2) and requires 72 E6 roots,
the six A2 roots and six fibers of 27 over the weights of 3 and its dual.

Cross-repository follow-up: gororoba-math rocq/open/theories/E6CartanDerivation.v
and E8CartanDerivation.v mirror the earlier Rust simple roots (read on
origin/main): the last E6 vector and the eighth E8 vector carry seven minus
signs and one plus, an odd parity outside the E8 root system, and both files
cite the Rust tests by name. Their theorems stay true for their own vectors;
their mirror comments no longer match this crate.

Builds and tests run on GitHub Actions; this host takes none.
