Review record: a wont_fix gap stays in the open file

Pull request 411, branch registry/wont-fix-stays-open, against main
bccbf8c96. Tier T2 (workspace/review_tier.py: six files, structured data). All
three readers read c8b99785a: agy (gemini-helium-medium), then opencode as a
pair (beam-contributor and iceman-contributor-free). Each ends with "proceed"
and names no defect. Raw reports stay in ignored files.

Claims put to the readers, each confirmed by their own commands

1. L-004 is the only gap with status wont_fix, and its row moves unchanged to
   registry/lacunae.tsv in id order.
2. lacuna_is_resolved is the only place that decides the file.
3. registry/AGENTS.md, registry/source_manifest.toml and the digest row of
   registry/knowledge_sources.toml agree with the code and the file.
4. No current document says that wont_fix is filed as resolved.

Observation | Reader | Disposition
--- | --- | ---
The database counts lacunae by other statuses than the exported pair (176 resolved, 2 closed, 4 disclosed). | agy | Boundary: registry-integrity generates the pair, the database table is the older ingest, and this change touches neither. The difference predates the split.
