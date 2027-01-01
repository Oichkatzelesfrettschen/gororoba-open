# Registry agent guide

Root `AGENTS.md` carries the prohibitions; this file carries the procedure.
`docs/engineering/registry_canonical_architecture.md` describes the four layers
(SQLite -> compatibility files -> Rust mirrors -> docs) and
`docs/engineering/repo_audit_metric_taxonomy.md` the audit metrics.

## Mutation workflow

1. Edit through `gororoba-db` (crate `crates/gororoba_db/`) against
   `registry/canonical/control_plane.sqlite3`.
2. Regenerate the derived sets: `make registry-export-markdown`. It runs
   `provenance export-control-plane` first, and the Rust mirror emitter and then
   `generate-latex` last; between them it refreshes the compatibility lanes,
   rebuilds the knowledge atoms (through `registry-artifact-scrolls`) and
   regenerates `registry/conflict_markers.toml` and the `registry/lacunae.tsv`
   pair (`registry-integrity`). `generate-latex` writes the claims, insights and
   experiments appendices of `docs/latex/`, and `make registry-verify-mirrors`
   compares them, and the mirrors, with the registry. Each run appends its record
   to `control_plane_runs`, so the database changes on every run. The hosted
   lane runs `knowledge-atoms verify` and the mirror freshness check, not
   this target, so a derived TOML that lags the database or the document tree
   can pass it.
3. Commit the SQLite delta and every file the target regenerated in one
   commit.

## Source paths of converted documents

`source_markdown` names the Markdown file that a row was converted from. It is a
provenance record and the key that joins a document to its derived rows
(`artifact_scrolls`, `book_docs`, `knowledge_atoms`, `semantic_atoms`), and the
registry row holds the text. One rule covers every registry:

- The value is a repository-relative path without `..`, unique within a document
  list. It stays as recorded, so it is never cleared or repointed when the file
  is gone.
- The file need not exist, and no reader follows the value as a link. To cite the
  document, name its registry ID.
- An empty value marks an external-source dossier whose transcription moved out of
  the repository.

`crates/book_docs/tests/source_markdown_identity.rs` checks the form and the
uniqueness.

## Open and resolved files

Claims and lacunae export as TSV pairs. `registry/claims.tsv` holds the claims
that wait on a verdict, and `registry/claims_resolved.tsv` holds every claim
whose status is Verified, Established, Refuted, Superseded or begins `Closed/`.
`registry/lacunae.tsv` and `registry/lacunae_resolved.tsv` split the same way on
the status resolved; a wont_fix gap stays open. The exporter files each row by
its status, so a row moves when its status changes; none of the four is edited
by hand.
Code reads a pair through `provenance_store::read_registry_text`, which returns
both files as one TOML document. Four TOML registries are pairs of the same kind,
`<name>.toml` with `<name>_resolved.toml`, and the reader refuses a row in the
wrong file:

- `insights` resolves verified, superseded and cross-validation-complete; an
  insight without a status stays open. The exporter writes both files.
- `claims_atoms` files each atom by the status of its claim. `semantic-atoms`
  writes both files.
- `claims_tasks` and `claim_tickets` resolve DONE and REFUTED. Both are edited by
  hand, so a row whose status changes moves in the same commit.

`zero_divisor_claim_tiers.toml` keeps the conjectural rows and its `_resolved`
partner the proved and tested ones; no code reads that pair.

The text `registry/claims.toml` in conflict markers names the claims lane, not a
file: the id of each conflict gap hashes it.

A save that stops halfway leaves a `.staged` file, and the reader refuses the
registry until it is gone. `registry/source_manifest.toml` names lane files, each
file of a pair it names in its own entry; unmigrated lanes it names stay hand-authored canonical inputs.

## Destructive import

`gororoba-db build` calls `build_fresh`, deletes the database file and reloads
only manifest lanes. Transition events, the relations they allocate and the
revision log have no lane, and removing the file issues no DELETE, so the
append-only triggers never fire. `crates/provenance_store/src/reimport_guard.rs`
refuses when history exists unless `--allow-transition-history-loss` is passed.

## Typed contracts

- `gororoba-db claim set-evidence --spec <contract.toml> --actor <actor> --reason <reason>`
- `gororoba-db artifact record-retrieval --spec <receipt.toml>`

Both append canonical history; follow steps 2 and 3 afterwards.
`ClaimEvidenceSpec` in `provenance_store::claim_evidence` defines the fields;
`depth_status = "not_assessed"` requires an omitted `lift_depth` and a rationale.
