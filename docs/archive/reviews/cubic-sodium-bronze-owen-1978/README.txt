Cubic Na0.94WO3 optical model from Owen, Teegarden and Shanks (1978)

Observation. After the cubic sodium bronze alias stopped returning the
hexagonal Cs bronze record, metadata_for_structure
("tungsten_bronze_na_x_wo3_cubic") returned None, and no optical model of
cubic Na_xWO3 existed in the database.

Source. J. F. Owen, K. J. Teegarden and H. R. Shanks, "Optical properties of
the sodium-tungsten bronzes and tungsten trioxide", Phys. Rev. B 18, 3827
(1978), doi:10.1103/PhysRevB.18.3827. Read on the page:
- p. 3827: single-crystal cubic Na_xWO3, 0.52 < x < 0.94, polarization-
  modulation ellipsometry 1.0 to 5.5 eV.
- p. 3828: x from the lattice constant, a = 0.0818x + 3.7850 Angstrom; room
  temperature; surfaces exposed to air.
- p. 3832: Eq. (1) eps1 = 1 - omega_p^2/(omega^2 + 1/tau^2) + eps1_b,
  Eq. (2) eps2 = omega_p^2/[omega tau (omega^2 + 1/tau^2)],
  omega_p^2 = 4 pi N e^2/m*, N from the lattice constant with one free
  electron per sodium atom; fit range 1.0 to 2.4 eV.
- p. 3835, Table I, first row (Drude model alone, x = 0.94): tau 0.37e-14 s,
  m*/m0 0.89, eps1_b 3.4.

Model. eps_inf = 1 + 3.4 = 4.4; hbar gamma = hbar/tau = 0.1779 eV; hbar omega_p
= 5.028 eV, derived (the paper prints m* and N's rule, not omega_p). The
repository's DrudeLorentzParams adds eps_inf and subtracts an unscreened
omega_p^2/(omega^2 + i gamma omega), the convention of Eq. (1).
test_na_wo3_cubic_follows_owen_table_one recomputes omega_p and gamma from
the printed values. The screened plasma energy 5.028/sqrt(4.4) = 2.40 eV is
consistent with the eps1 zero crossing near 2.3 to 2.4 eV in Fig. 1(g)
(x = 0.940), read from the plot.
Validity window: 1.0 to 2.4 eV, the fit range.

Metadata. Isotropic, Pm-3m. n = 0.210 at 2.110 eV is the model's Re n
(k = 1.13; the bronze reflects below its screened plasma energy). Density
7.31 g/cm3 is the X-ray density from the same lattice relation. No Mohs
hardness is published, so hardness_mohs is None (see the hosted review).

Alternatives weighed.
- Camagni, Manara, Campagnoli, Gustinetti and Stella, Phys. Rev. B 15, 4623
  (1977): Drude plus one Lorentz oscillator at x = 0.52, 0.72, 0.85 over
  0.3 to 5.2 eV. Owen et al. (p. 3833) report that Camagni's gamma must be
  multiplied by 10 to reproduce Camagni's own curves, and Camagni does not
  state the crystal structure; held as a lead for a full-range model.
- Lynch, Rosei, Weaver and Olson, J. Solid State Chem. 8, 242 (1973):
  reflectance 0.1 to 38 eV of cubic Na0.65WO3 and Na0.735WO3 with a
  Kramers-Kronig analysis and no fitted parameter table; a cross-check
  source.
- Owen Fig. 6 gives m*, tau and eps1_b at the other six compositions as
  plots only; no plot reading enters the code.

Residual.
- The 5 eV interband band is not modeled; the entry extrapolates above
  2.4 eV and within_validity marks it.
- Owen et al. note that the Drude tau is 2 to 3 times shorter than the dc
  value; their Table I rows with an interband term raise tau to 1.20e-14 s.
- Only x = 0.94 is represented; other compositions need printed values.

Documents. The three papers are filed in the private documents repository,
with their sha256 in its manifest.

Reviews. Local reviewers: none; red team: agy gemini-4-neon-medium (owner,
2026-12-02), read-only on head 25bfdb86 with every MCP server disabled; its
run left the worktree clean. Its claim verdicts: Eqs. (1)-(2) match the code
to 8.9e-16; omega_p 5.028356 eV, gamma 0.177895 eV, n 0.209897 + 1.132418i
and density 7.30696 g/cm3 recomputed. Findings and dispositions:
1. list_materials, the crate-root re-exports and the metadata audit omitted
   the model. Fixed: listed (39 materials), re-exported, audited (43).
2. The structure record tungsten_bronze_na_x_wo3_cubic (a = 3.7866 Angstrom,
   density 7.36, Magneli 1949) states no x, so its cell and the x = 0.94
   metadata differ. Boundary: the cell record is outside this change; the
   cross-reference comment now states the difference, and no caller joins
   the two tables (git grep).
3. hardness_mohs 0.0 is a missing quantity. Boundary: MineralMetadata
   carries f64 only, and its documented legacy sentinel 0.0 is what
   quarantine_legacy_sentinels maps to Missing, which a test asserts.
4. Tests passed without checking Eq. (2), the sign change of eps1, the
   lower window edge, k or the density. Fixed: Eqs. (1)-(2) evaluated at
   1.0, 1.5, 2.0 and 2.4 eV; the damped crossing
   sqrt(omega_p^2/eps_inf - gamma^2) = 2.390 eV asserted with eps1 < 0 at
   2.0 eV and > 0 at 2.4 eV; 0.5 eV outside the window; k = 1.132; density
   recomputed from the lattice relation.
5. DrudeParams.eps_inf = 1.0 inside the Drude term, and Matsubara sums
   below 1.0 eV extrapolate. Boundary: DrudeLorentzParams::epsilon adds its
   own eps_inf and ignores the Drude term's, the convention of every other
   Drude-Lorentz entry; the extrapolation is the residual stated above and
   within_validity marks it.
6. The record named the private repository's layout; the module doc omitted
   the model; a test message said "sodium D line" for 2.110 eV. Fixed all
   three.

Advisor (last). Items and dispositions:
- No CI read on the branch; the test count matched the earlier figure. Read
  once on the final head, with both new tests confirmed by name.
- hardness_mohs 0.0 conflicts with condition_bound_materials.md, which has
  no carve-out for the legacy struct. Put to the owner, who chose a source
  search (2026-12-03). Result: McColm & Wilson (1978) J. Solid State Chem.
  26, 223 and Button, McColm & Wilson (1979) J. Mater. Sci. 14, 159 measure
  Vickers and Knoop hardness of cubic NaxWO3 for x = 0.515 to 0.800 (Button
  Table I, x = 0.800, 200 g Knoop on {001}: 547 +/- 19 kg/mm^2 along <100>,
  809 +/- 36 along <110>); neither states a Mohs value or conversion, and
  neither grew a crystal near x = 0.94. The comment beside the field cites
  the measured Knoop values.
- The color string had no page behind it; it now cites Lynch et al. (1973)
  p. 242, where the color varies strongly with x. temperature_k 300 is
  nominal for the stated room temperature, marked in a comment. Density is
  computed and so labeled.
- The metadata reference did not name the spectrum; it now names the
  ellipsometry, its range and x, and a separate test asserts that wording.
- Stale counts ("38 materials", "42" accessors) and sha256 pins of the
  edited files: none found in registry, docs or crates.

Hosted review (Codex, head eef423ce): one P1, the 0.0 hardness sentinel in
the public field against AGENTS.md. The owner (2026-12-03) chose a typed
field before merge and no temporary exception. Fixed in d796dbcf:
MineralMetadata.hardness_mohs is Option<f64>; Na0.94WO3 and PEDOT:PSS are
None, every sourced value is Some, quarantine maps None to Missing, and
test_mineral_metadata_hardness_is_typed asserts None for the bronze (also
through metadata_for_structure), Some(3.0) and Reported(3.0) for cs_wo3.
No crate outside materials_core, and no other workspace repository, reads
the type; it derives no serialization, so no file format changes. The Drude
fit and the validity window are unchanged. materials_core tests: 760 passed.
