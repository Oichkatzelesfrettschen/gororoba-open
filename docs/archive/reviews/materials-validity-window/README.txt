Review record: materials: validity-window marks and cesium bronze indices from the model (gororoba-open pull request 321)

Scope. MaterialEntry::within_validity states whether a real photon energy lies
in an entry's validity window; the validity_range_ev documentation states that
evaluation outside it, or on the imaginary axis, extrapolates; the
demo-optical-titanates tables mark each out-of-window value with an asterisk
and a legend. cs_wo3_metadata replaces refractive indices 1.90 and 1.95 with a
positive sign, cited to "Takeda et al. (2008)", by the Table 5 Cs0.3WO3 model's
Re n at 2.110 eV: 2.020 ordinary, 1.369 extraordinary, birefringence 0.651,
negative.

Review. Owner's choice: no local reviewer and no red-teamer; the Advisor
reviewed last, then the hosted Codex round. Findings and their answers:

1. The citation was identified by a title-word search only, so a 2008 Takeda
   paper under another title could have been missed. Checked: a Crossref
   author search for Takeda in 2008 returns one J. Am. Ceram. Soc. paper,
   Takeda, Kuno and Adachi 91, 2897 (doi:10.1111/j.1551-2916.2008.02512.x),
   read in full; it treats rare-earth hexaborides and does not mention
   tungsten bronze. Takeda and Adachi 90, 4059 (2007), read in full, reports
   transmittance and extinction and no refractive index. Neither source holds
   the retired indices.
2. The grep for the retired indices was narrow. Checked with
   git grep -nE "1\.90|1\.95" -- registry docs filtered for cesium, bronze and
   tungsten: the one hit is the pull request 320 review record that names the
   defect.
3. The mark covered --material and not --compare. Fixed in cf6a57b9.
4. The alias tungsten_bronze_na_x_wo3_cubic resolves to the hexagonal cesium
   metadata, so a cubic sodium bronze query now reads negative uniaxial
   indices. Confirmed, pre-existing. Boundary: infrastructure ledger DOC-149.
5. The pull-request body named the site a copy came from. Fixed: the body now
   states only that both papers were read in full.

Validation (a compute host): cargo clippy -p materials_core
-p gororoba_cli_physics --all-targets --profile validation -- -D warnings
clean; cargo test -p materials_core --profile validation 757 passed; rustfmt
--check on the three changed files clean; demo --material cs_wo3 and
--compare cs_wo3,srtio3 print the marks. Hosted CI is the validation
authority.
