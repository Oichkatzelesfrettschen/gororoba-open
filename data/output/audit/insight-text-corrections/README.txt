Corrections of insight text and of cached claim copies

The i-*-content.toml files are specifications of `gororoba-db insight correct-content`. Each states the
text it expects and the text that replaces it. The claims behind them: C-925 is refuted (../immirzi-state-counting),
C-924 and C-932 are refuted and C-922 is partial.

Commands, in order, on registry/canonical/control_plane.sqlite3:

  gororoba-db insight correct-content --spec data/output/audit/insight-text-corrections/i-100-content.toml
  gororoba-db insight correct-content --spec data/output/audit/insight-text-corrections/i-102-content.toml
  gororoba-db insight correct-content --spec data/output/audit/insight-text-corrections/i-103-content.toml
  gororoba-db insight update-status-note --id I-102 --status-note "C-923, C-924 and C-925 are refuted and C-922 is partial;
    the description states what stands. Evidence: data/output/audit/immirzi-state-counting."
  gororoba-db claim align-compat-text
  gororoba-db artifact restore-missing-links
  make registry-export-markdown

The first five take --actor and --reason. The alignment changes no exported byte, since the exporter already writes the
three columns over the cached copy.
