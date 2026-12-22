Review record: emoji-free UTF-8 text rule

Change: AGENTS.md ("Text and comments"), .github/copilot-instructions.md and
docs/engineering/comment_and_commit_style.md read emoji-free UTF-8 with plain
punctuation (straight quotes, --, ...); ASCII binds only the byte contracts
AGENTS.md names (experiment-manifest and seven gororoba_cli_data binaries).
agents.toml and plans/repo_debt_taxonomy_roadmap_2026_06_04.toml drop the
ascii_preferred and ascii_only keys, which no code reads. The ansi-check alias
ascii-check becomes emoji-check, and the xtask subcommands ascii-check (failed
every byte above 127; --fix wrote ? over each) and ascii-cleanup (--fix
rewrote <U+XXXX> tokens as ASCII words) retire. Tier T3 (review_tier.py
--meaning: the change alters what a rule requires).

Readers on one brief, head 1ddad7f2:
- agy gemini-4-neon-low: exit 0, tree unchanged; four findings.
- opencode nemotron-3.5-lightning-free (auto-free; Muse, DeepSeek, hy4-flash,
  flint and mimo refused on their free limit or route): read files with its
  shell denied; one finding shared with agy.
The owner chose the pair alone over further readers. The Advisor read last.

Dispositions:
1. agy, nemotron: comment_and_commit_style.md still called ASCII the house
   convention. Fixed in 07553e3c, and in 0f8b2417 for plain punctuation.
2. agy: experiment-manifest and the registry exporters assert ASCII, and the
   guide named none. Fixed in 07553e3c and aa1aafad, which name the binaries
   by their Cargo names and the registry inputs they read.
3. agy: sqlite_canonical_write_plane_design.md gives status_note as ASCII
   only. Boundary: a field contract of a design note, which the byte-contract
   bullet covers.
4. nemotron, agy: registry/knowledge_sources.toml keeps the earlier sha256 of
   the four edited text files. Boundary: past guide edits left these digests
   to the next registry regeneration, and no workflow compares them with file
   bytes; the owner chose the next regeneration (work on generated-set
   freshness is open in the workspace pool).
5. Advisor: agents.toml and the debt roadmap kept ASCII convention keys, and
   the style guide welcomed typographic punctuation. Fixed in 0f8b2417.
6. Advisor: the exporters' ascii_clean and ascii_sanitize. Refuted as a
   conflict: each stores a non-ASCII character as \uXXXX or <U+XXXX>, so the
   generated files are ASCII bytes and lose no text.
7. Acting session and Advisor: the ascii-check alias and the two xtask
   subcommands. Fixed in 8410d4cd, ea062156 and 0fb26aea on the owner's word.

Verification:
- cargo clippy -p xtask --all-targets -- -D warnings: passes on 0fb26aea.
- cargo +nightly fmt -p xtask --check: drift that origin/main already carries
  (21 hunks there); the branch adds none.
- GitHub Actions ci: success on 0fb26aea.
