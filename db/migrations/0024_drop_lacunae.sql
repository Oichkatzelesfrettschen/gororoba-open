-- The gap registry lives in registry/lacunae.tsv and registry/lacunae_resolved.tsv,
-- which registry-integrity writes. This table held one import of 2026-08-02 that
-- no program read back.
DROP TABLE IF EXISTS lacunae;
