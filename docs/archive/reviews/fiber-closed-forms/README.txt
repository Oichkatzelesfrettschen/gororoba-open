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
  Fixed: the claim left; one free row remains to test each six-term form.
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
