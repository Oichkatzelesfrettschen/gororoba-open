Review record: claims and gap registries exported as open and resolved TSV pairs

Pull request 406, branch registry/open-resolved-tsv, against main 4a6709a7e.
Tier T3 (workspace/review_tier.py: over 300 changed lines, an agent
instruction path, and claim text that holds the words secret and submission).
The first pass reads head 7ef14ad70: agy (gemini-4-neon-high). The second reads
the resolved head ca0eedd7a with the first pass's dispositions: opencode
(deepseek-v4.1-flash, high). Both end with "fix first". The Advisor reads
79c5fe736, holds the fixes of both passes as written, and asks for the checks
listed below. Raw reports stay in ignored files.

Claims put to the readers

1. The four TSV files hold every field of the 1,618 claims and 273 gaps of the
   old files, apart from source_refs of four gaps generated from claim status.
2. Each row sits in the file its status selects.
3. Writing a pair and reading it back returns the same document.
4. Every program that read or wrote either old file now uses the pair.
5. Keeping the text registry/claims.toml as the claims lane name preserves the
   id of every conflict-derived gap.
6. The importers behave as before on a pair.
7. The documentation states what the code does.

Both readers confirmed 1, 2 and 5 with comparisons of their own. Claims 3, 4, 6
and 7 failed in the points below.

Finding | Reader | Disposition
--- | --- | ---
registry-integrity tested lacunae.tsv alone and would drop 167 resolved gaps when it was missing. | agy | Fixed in ca0eedd7a: registry_present fails on half a pair.
gororoba-db build tested one file of each pair, and could delete the database first. | agy | Fixed in ca0eedd7a: both pairs are tested before build_fresh.
A pair that exists and does not parse still failed after build_fresh. | opencode | Fixed in 5a92da27b: both pairs are parsed first; a test covers a misfiled row and a missing partner.
A failure on the second file of a pair left a row that was changing files in neither. | agy, opencode | Fixed in 5a92da27b for a failed write: both files are staged before either is replaced, and a test covers it. Boundary: a failure between the two renames remains; the export freshness check compares both files with the database.
An empty optional text reads back absent, and an absent required text reads back empty. | agy, opencode | Boundary: the importer maps an empty and an absent optional text to the same value, and the exporter writes every required column.
Rows come back in id order. | agy, opencode | Boundary: the module comment states it; the exporter writes in id order.
A repeated id, a value that is no array and a field without a column passed the writer. | agy | Fixed in ca0eedd7a: each is an error, with a test.
The count table of the old gap file is gone. | agy, opencode | Boundary: no program read it.
claims-consolidate missed a link to claims_resolved.tsv and wrote TOML through a link. | agy | Fixed in ca0eedd7a: both files are compared, and a link writes the pair.
registry_check, export_hdf5 and semantic_atoms tested the open file alone. | agy | Fixed in ca0eedd7a.
execution_planning maps the bare text claims.toml to the old path and marks path edges verified without a test of existence. | agy, opencode | Boundary: it reads experiment rows held in the database, which still say claims.toml, and the unconditional mark predates this change. A follow-up row holds both.
87 conflict-derived gaps and 87 markers name registry/claims.toml. | opencode | Boundary: the marker id hashes that text, and registry/AGENTS.md says that it names the lane.
Rows of the experiment, lineage, roadmap, todo, insight and narrative registries name the old file. | opencode | Boundary: they change through the database and its generators, in the follow-up row.
Tests still use single .toml fixtures. | agy, opencode | Boundary: those tests cover the pass-through of a plain TOML path, which the functions keep; the pair has tests of its own in registry_tsv, gororoba_db and claims_consolidate.
The module is larger than a plain ledger needs. | agy, opencode | Fixed in part in ca0eedd7a: the gap files lose their unused detail column. Boundary: 61 claims carry structured fields that the detail column holds, and every consumer parses the TOML form.
README counts, the Closed rule, the monograph and the architecture guide were wrong or named one file. | agy | Fixed in ca0eedd7a.
The architecture guide and the glossary named the wrong writer or the old gap file, and source_manifest.toml claimed to steer the build. | opencode | Fixed in 5a92da27b.
registry/AGENTS.md called every manifest entry a lane that round-trips. | opencode | Fixed: a pair has one entry per file.
Readers outside this repository were not checked. | Advisor | Checked by a search of the default branch of the sibling repositories: ci/claims/expected_sources.py of gororoba-math reads registry/claims.toml at pinned earlier commits, which this change leaves in place. A pin moved past this change needs a pair reader. One note script of the infrastructure repository changes after the merge.
A path rule might skip governance when a resolved file alone changes. | Advisor | Checked: validation-governance runs on every dispatch of ci.yml, without a path rule.
The new module lacked the SPDX header that the root AGENTS.md asks of a new file. | hosted Codex round on 58d964e54 | Fixed: the header line stands first.

The ci run 51714395703 on 58d964e54 is green, the proofs job included.
