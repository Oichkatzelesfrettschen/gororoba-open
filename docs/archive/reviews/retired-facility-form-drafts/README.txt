Review of the retired facility form drafts
==========================================

Change: two application form drafts leave docs/reports/, and the Markdown
indexes are regenerated. Head read: 762a0354. Printed tier: T3 (size).

Readers: agy gemini-4-neon-low and agy claude-sonnet-5-5-high. The free
Savant rows of OpenCode answered "Model unavailable".

Findings and dispositions
1. DOC-0122 in registry/docs_root_narratives.toml names a moved id (both).
   Boundary: it named the wrong file before this change; no check reads it.
2. 168 registered files against 174 tracked (both). Refuted as a defect:
   the generator skips directories named audit, which hold the other six.
3. Two digest rows change without a deletion (both). Boundary: they were
   stale on main; the pull request names them.
4. The owner map is an input, not generator output (neon). Boundary:
   markdown-registry prune-stale-owner-map wrote the edit.
5. The full export target did not run (sonnet). Boundary: a dump of the
   control-plane database names neither file.
6. A concurrent change of the Markdown set conflicts (sonnet). Boundary:
   regenerate after a rebase.
