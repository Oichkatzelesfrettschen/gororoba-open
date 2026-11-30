Review record: provenance_store: correct artifact identities through a typed spec (gororoba-open pull request 319)

Scope. The pull request adds gororoba-db artifact correct-identities
(crates/provenance_store/src/artifact_identity_correction.rs), applies it to
the canonical database (ASOT-0441 rekeyed to doi:10.1103/physrevb.52.14526;
ASOT-0218 and ASOT-0766 removed), carries the catalog and web lane along, and
corrects the BIB-0204 and BIB-0208 citations with the TiO and Cs0.33WO3
reference strings.

Review. The owner chose no local reviewer and opencode on glm-5.3 as
red-teamer. The red team did not run: OpenCode Go refused glm-5.3 at its 79
percent weekly allowance ceiling, both free OpenCode fallbacks returned the
free-usage limit, Ollama Cloud glm-5.3 answered Unauthorized, and the local
qwen3.8-9b fallback returned 315 characters without findings. In its place the
author diffed the branch database against main table by table: only the three
artifacts' rows, three links rows, one export_runs row and four
control_plane_runs rows differ. The Advisor reviewed last; reconciliation.txt
lists its findings and the commit that answers each.

Validation after the fixes (a compute host): cargo fmt --check, cargo clippy
-p provenance_store -p gororoba_db --all-targets --profile validation -- -D
warnings, and cargo test -p provenance_store --lib artifact_identity_correction
(4 passed); make -o registry/canonical/control_plane.sqlite3
registry-export-markdown exit 0; pragma integrity_check ok. Hosted CI is the
validation authority.
