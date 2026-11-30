Review record: materials: Cs0.33WO3 model from the Cs0.3WO3 fits of Hussain et al. 1997 (gororoba-open pull request 320)

Scope. The pull request replaces the Cs0.33WO3 uniaxial Drude parameters, which
had no recorded source (one reviewer read them in Kim et al. 2016 supplementary
Table S2, an estimate from Hussain at an assumed 25 percent doping; 37610, 25650,
1750 and 2700 cm-1 convert to the retired 4.663-4.664, 3.180, 0.217 and 0.335 eV;
the supplement itself was not opened here), by the Cs0.3WO3 column of
Hussain, Gruehn and Ruscher 1997 Table 5 in the code's unscreened convention;
removes the unsourced 4 eV oscillator; narrows the validity window to the measured
0.074-2.48 eV; labels the model Cs0.3WO3 as the nearest measured surrogate for
nominal Cs0.33; and corrects claims C-709 and C-715.

Review. Owner's choice: codex (gpt-daybreak-blue, high), grok and agy
(gemini-4-hydrogen-high) as reviewers; agy (gemini-4-neon-high) and opencode
(opencode-go/glm-5.3) as red-teamers, all on one brief, read-only (git status
clean after the round). reconciliation.txt lists every finding, the check made
against the source and the commit that answers it, or the ledger row that carries
it when it lies outside this change.

Independent check added after the round. Sato, Terauchi and Adachi 2019 (BIB-0450)
measured Cs0.33WO3 carrier plasmons by EELS at 1.2 eV (ab plane) and 1.8 eV (c
axis). The new parameters put the loss-function peaks at 1.237 and 1.849 eV
(within 3 percent); the retired ones gave 1.117 and 1.587 eV. A test holds the
peaks within 5 percent of the measurement.

Validation (a compute host): cargo clippy -p materials_core --all-targets
--profile validation -- -D warnings clean; cargo test -p materials_core --lib
753 passed plus the new tests (11 cs_wo3 tests pass); regeneration exit 0, 23 of
23 mirrors, pragma integrity_check ok; database against main changes only C-709,
C-715, their six revisions, the sequence counter and six export-run rows (plus the
full-text-search shadow tables). Hosted CI is the validation authority.
