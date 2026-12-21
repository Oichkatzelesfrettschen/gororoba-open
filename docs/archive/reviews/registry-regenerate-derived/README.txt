Review record: regeneration of the derived registry sets that lag main

Change: registry/markdown_governance.toml with its Rust mirror, registry/knowledge/derivation_steps.toml,
registry/knowledge/proof_skeletons.toml and registry/canonical/control_plane.sqlite3, all output of make
registry-export-markdown on main beaa7a8a (commit c971d858). Tier T3 by size (workspace/review_tier.py); every line is
generator output.

Measurement (build machine, clean worktree of beaa7a8a): the target exits 0 and changes these five files; a second
run on that tree exits 0 and leaves the four derived files byte-identical, while the database gains two more run rows.

Readers on one brief (local/reviews/registry-regenerate-derived/brief.md), five claims:
- agy gemini-4-neon-low: all five held. The two new MDG entries (docs/archive/reviews/octonion-operators/record.md and
  experiments/identifiability/associator_paired_interim.md) are tracked at HEAD and the counts sum to 170; the mirror
  matches the TOML entry for entry; the knowledge TOMLs add C-1799 to C-1803, all present in registry/claims.toml, and
  drop none; sqlite3 -readonly finds identical schemas and zero row differences in every table except
  control_plane_runs, which gains rows 971 (export_claim_transitions) and 972 (export_control_plane); every generated
  header is intact. No further defect.
- opencode muse-ember-1.1-free: claims 2 and the HEAD-internal parts of 1, 3 and 5 held; its harness denied shell, so
  claim 4 and the diff-relative parts stayed unproven there, and agy's sqlite3 and git reads above settle them.
Dispositions: no finding to fix.

Further readers: the owner chose none (2026-12-21).

Rerun on the head merged with main 1653d60b (build machine, merge fc89d0fd): make registry-export-markdown exits 0 and
changes only registry/canonical/control_plane.sqlite3 (its run rows), so the four derived files stay current at that
main.
