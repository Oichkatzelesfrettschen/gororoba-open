Record: five static registry mirror snapshots retired
=====================================================

Subject: the removal of five files from crates/data_core/src/registry_mirrors.
They came from the Markdown conversion of commit 8e014d9e. Its converter is
retired: markdown_to_rust now writes mod.rs alone. No emitter of
registry-emit writes these paths, and the hosted freshness check stages 23
other files. They held <U+XXXX> or <EMOJI+XXXX> tokens, so ansi-check
--strict-placeholders exited 2 on them.

Recovery
--------

Commit 131ed01c holds every byte; "git show 131ed01c:PATH" prints a page.
PATH is crates/data_core/src/registry_mirrors/ plus the name below.

  docs_insights.rs
    blob a55fe97d144817a39bf3a1fd37f41d35f18db930
  docs_phase1_remaining_roadmap.rs
    blob aa5a4fc8c671cad41369aca7570323d10f4a7d34
  docs_synthesis_pipeline_progress.rs
    blob 502b31a556268b60ade90329af79ddbbad464a87
  reports_convos_claim_candidates.rs
    blob 4d8932c13ee465fed9a6d9d5f4c59acbde2e6120
  data_papers_intake_..._lambda_synthesis_experiments_ci_cd_architecture.rs
    (the one name that ends so)
    blob 32b6abd72405d1d92c1bfe40992c63debaf0c76c

What the tree still holds
-------------------------

Measure: distinct six-word sequences of each page, compared with the tracked
text files (data/output/audit excluded) and the text columns of
registry/canonical/control_plane.sqlite3. Exploratory, so it bounds wording
and does not judge meaning.

  page                               sequences   found only in the page
  docs_insights                          13865     2805
  docs_phase1_remaining_roadmap           2245       35
  docs_synthesis_pipeline_progress        2311        5
  reports_convos_claim_candidates        14877      102
  ci_cd_architecture                      1227     1227

registry/docs_root_narratives.toml holds the roadmap and the progress page,
and registry/reports_narratives.toml holds the claim candidates: each of the
784 table rows of the page has a registry row with the same source file, line
and digest, and the same text once non-ASCII characters are dropped. The other
19 differing lines name the same source files by an absolute path.

docs_insights: registry/insights.toml holds a row for each of its 149 insight
ids. The long-form text of I-012 to I-016 accounts for 1969 of the 2805
sequences found only in the page; those rows keep a shorter text. The branch
archive/meta holds the whole page at commit 80231aca,
archive/insights/insights-narrative-page.txt.

ci_cd_architecture: the page describes the Python pipeline of a backup of
another project, taken on 2026-02-13. Nothing in this repository runs it.

Checks
------

Prediction, written before the runs: strict ansi-check exits 2 on exactly
these five files before the removal and 0 after it; mod.rs loses five lines;
the path-hygiene baseline loses one entry. Every part held.

No tracked file of gororoba-open, gororoba-quantum or gororoba-math names the
sha256 of any of the five files.

Owner decisions, 2026-12-22
---------------------------

- docs_insights: move the write-ups of I-012 to I-016 to an archive branch.
  The branch archive/meta starts from the one archive branch on origin,
  archive/political-observatory-2026-11-03, and holds the whole page.
- ci_cd_architecture: Git history only.
- AGENTS.md: land the exception for the static snapshots.
- The other 297 snapshots stay; each group waits for its own decision.

Review
------

Tier T3 (over 300 changed lines). Both readers read 8893a667 on brief.txt
beside this file.

1. agy, gemini-4-neon-low: no finding on claims 1 to 6.
2. opencode-go/subq-savant-1.4-free, high effort, without Git access: no
   defect. It left the blob ids of claim 5 and the exclusivity of claim 6
   unverified. git rev-parse at 131ed01c prints the five blob ids above, and
   the diff of registry/knowledge_sources.toml changes rows DOC-0002 and
   DOC-0003 alone.
3. The same reader notes that the brief counts two source registries and this
   record names a third file. registry/insights.toml holds the ids and
   summaries of docs_insights, not its text, so the count stands.

The owner chose no further readers.

The Advisor read ebde9b80 last. Its findings:

4. The archive branch held five write-ups, and other entries (I-006, I-011,
   I-043) are also mostly unique. Fixed: the branch holds the whole page.
5. The match of the claim candidates page rested on 12 of 70 differing lines.
   Fixed: all 784 table rows are compared, as stated above.
6. The guide's retire step invited a blanket retirement. Fixed: the step
   requires text at a named path or an owner decision.
7. The pull-request body named Git history alone for the insight text. Fixed.
