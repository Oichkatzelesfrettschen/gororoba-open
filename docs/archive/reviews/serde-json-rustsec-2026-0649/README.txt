Review record: Cargo.lock serde_json 1.0.157 for RUSTSEC-2026-0649, -0650 and -0659 (gororoba-open pull request 341)

Scope. The pull request moves serde_json in Cargo.lock from 1.0.149 to 1.0.157,
the release that clears three advisories cargo-deny reports against main since
2026-12-10. No manifest changes.

Tier T2 (workspace/review_tier.py: Cargo.lock is structured data). Reviewers:
codex (gpt-6.2-sol, medium) and agy (gemini-4-neon-medium) on one brief,
read-only, head b69c04e7; git status clean after the round.

Findings and dispositions.

1. Residual-risk text too broad: axum v0.8.8 enables serde_json's raw_value
   feature (cargo tree -e features -i serde_json --locked), so RUSTSEC-2026-0650
   is reachable through ordinary Value parsing in this workspace (codex, agy).
   Survives: the pull-request body now states the reachable path; the bump
   closes it.
2. Lockfile scope: only the serde_json entry changes; foldhash 0.2.0 is
   already a locked package (codex, agy). Confirmed, no change.
3. Patched ranges: >=1.0.157 for -0649 and -0650, >=1.0.156 for -0659; cargo
   deny check advisories prints "advisories ok" (agy; codex's own run could not
   lock the advisory database read-only). Confirmed, no change.
4. Pre-existing cargo-deny warnings (yanked pin-project-lite 0.2.17, six
   advisory-not-detected entries in deny.toml) (agy). Boundary: present on
   main, outside this change.

Validation. cargo deny check advisories: advisories ok (build host). Build,
clippy and tests: hosted CI.
