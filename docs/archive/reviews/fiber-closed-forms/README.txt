Closed forms of the fiber counts and the texts around them: review
==================================================================

Tier T3, pull request 447. The brief challenges six claims: the forms give
the census counts; the text separates fit from test; the corrected claims
agree with the claims and tests they name; the exports state one content;
the cited tests exist where the claims say; and the two code edits are
right.

First reader
------------

Gemini Neon high read 8d0198e2b. It counted n = 4 to 64 again from the
doubling rule and found the same integers. The dispositions refer to the
commit that replays the text corrections from main.

- The checker was a Python file, which this repository does not track.
  Fixed: two unit tests of dimensional-census replace it.
- The roadmap file was edited by hand, so the database kept the old text.
  Fixed: the change goes through gororoba-db planning.
- The roadmap called the ratio explained and eta a 2-bit invariant.
  Fixed in both texts.
- The README claimed the fit unique among fourteen terms it did not name.
  Fixed: the claim left.
- The README stated the 1/n offsets without the condition that the forms
  hold for every k. Fixed.
- C-524 claimed equal sizes at all dimensions. Fixed: at every dimension
  computed.
- C-524 cited no test for n = 256. Fixed: the new tests read every
  retained row.
- C-443 and C-482 cited the test file for library functions, and C-813
  kept the old path. Fixed.
- C-529, C-535, C-588 and C-1342 name tests that no crate holds. No
  change here; a work item covers them with C-406.
- C-570 says exactly 0.25 while one of its tests allows 0.001. No change:
  test_antidiagonal_parity_theorem_dim128 reads exact equality.
- Neither Makefile caller of motif-summary writes all five component
  tables; both read the retained ones. No change: the tables are tracked,
  and a missing one now fails.
- The Baire control still runs and writes its constant column. No change:
  the retained table keeps its columns, and a comment states what they
  hold.

Second readers
--------------

DeepSeek V4.1 Flash high (paid) and Mistral 5 Flash max read 188ae8861
separately. DeepSeek counted n = 32 and 64 from the doubling rule in a
program of its own and found the same integers. Both evaluated the forms
exactly at every retained dimension, and found that the identity
F(0,1) + F(1,0) + F(1,1) = 3 F(0,0) holds term by term.

- I-018 and the roadmap called F(1,0) = F(1,1) universal (DeepSeek).
  Fixed: at every dimension computed.
- Both texts said the three nonzero classes hold unequal counts, while
  two are equal (DeepSeek). Fixed: they do not hold equal counts.
- C-524 called the counts at 512 predicted, which C-531 had recorded
  before (Mistral). Fixed: 1024 alone is the prediction.
- The README said one row was left to test each form with six terms
  (DeepSeek). Fixed: the fit has one equation more than unknowns.
- The new test located the tables through CARGO_MANIFEST_DIR (both), and
  its comment named a data path (DeepSeek). Fixed: repo_root and C-524.
- Nine claims cite boxkites.rs without a test name (Mistral). Each name was
  searched in the file: C-481 named the wrong file for both functions.
  Fixed. C-1341 names
  a field assessor_fraction that boxkites.rs does not hold. The one field
  of that name, in harmonic_halos.rs, is set to 4/7 and 1854/3036 at
  dimensions 32 and 64, which its comment calls FBF; whether it is the
  quantity the claim puts at 0.5 is open, and a work item covers it. The others cite the module without a name, or a function it
  holds; their statements were not audited.
- The edge table repeats a citation by its bare file name (Mistral). No
  change: the export did so before.
- docs/latex/arxiv and registry/markdown_export hold the old texts
  (DeepSeek). No change: both are snapshots of an earlier state, and
  paper-build writes under docs/latex/out alone.
- test_eta_cohomology_and_klein_four_fibers does not assert the equality at
  dimension 16, and C-524 cites it (DeepSeek). No change to that test: the
  new tests read F(1,0) = F(1,1) = 13 at 16 and at every retained row.

Advisor
-------

The Advisor read the code, the audit files and the text changes on
2026-12-30, last of the local readers. The rows it could check hold; it
asked for the row above, for a narrower statement on C-1341 and for the
tests of both changed packages: cargo test --release --locked of
gororoba_cli_algebra and gororoba_cli_physics exits 0.
