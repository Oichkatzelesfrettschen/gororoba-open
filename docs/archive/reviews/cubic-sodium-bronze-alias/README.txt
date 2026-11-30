Review record: cubic sodium tungsten bronze alias

Change: crates/materials_core/src/optical_database/cross_reference.rs
Head under review: 47553e36

Reviewers chosen by the owner: no local reviewer, no red team. The
Advisor reviewed last; the hosted Codex round follows.

Finding addressed: metadata_for_structure("tungsten_bronze_na_x_wo3_cubic")
returned cs_wo3_metadata(). The crystal table records the name as
Pm-3m Na_xWO3, a cubic and so optically isotropic phase, while the Cs
bronze metadata is hexagonal and uniaxial negative. The name now
resolves to None, as wurtzite_zno and the BaTiO3 names do under the
helper's same-composition, same-phase contract. The coverage floor
drops from 45 to 44.

Advisor items:
1. Consumers of the list outside the crate: none; the only reference
   outside cross_reference.rs is the re-export in optical_database.rs.
2. Registry or docs text quoting the pairing count of 45: none found.
3. The first clippy run printed the exit status of tail. Rerun with
   output to a file: exit 0, empty output.
4. Test count: 756 library tests passed, 1 ignored, plus 1 doctest,
   which reconciles with the 757 reported for the validity-window
   change. The residual-risk note on the metallic Drude response was
   cut back to the absence of a sourced accessor, since no source for
   it was opened.

Open follow-up: a sourced Na_xWO3 accessor (measured dielectric
function at a stated x), tracked in the infrastructure work ledger.
