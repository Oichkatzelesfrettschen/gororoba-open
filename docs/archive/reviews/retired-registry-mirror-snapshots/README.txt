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
and registry/reports_narratives.toml holds the claim candidates.

docs_insights: registry/insights.toml holds a row for each of its 149 insight
ids. The long-form text of I-012 to I-016 accounts for 1969 of the 2805
sequences found only in the page; those rows keep a shorter text.

ci_cd_architecture: the page describes the Python pipeline of a backup of
another project, taken on 2026-02-13. Nothing in this repository runs it.

Checks
------

Prediction, written before the runs: strict ansi-check exits 2 on exactly
these five files before the removal and 0 after it; mod.rs loses five lines;
the path-hygiene baseline loses one entry. Every part held.

No tracked file of gororoba-open, gororoba-quantum or gororoba-math names the
sha256 of any of the five files.
