Review record: rustfmt drift and its check

Readers: agy (Gemini) and DeepSeek on the shell version of the check, vibe (Mistral) on 927ac8e7b.

Findings on the shell version, all repaired by the Rust check:
- a line filter let an absent module, an unreadable file or a missing cargo pass; the check now compares the whole
  output with the pinned set, and any other line fails
- the guide admits no .sh file; the check is crates/repo_root/examples/rust_format_check.rs
- a step could install a second toolchain; RUSTUP_TOOLCHAIN names the one of rust-toolchain.toml for the whole job

Findings kept as they are:
- a pinned file that becomes formatted fails the check, so that its entry leaves PINNED
- a reworded nightly-option warning fails the check; the toolchain is pinned, so the text changes only with a bump
- a run from a subdirectory stops with exit 101; the usage line names the repository root
- data/output/audit/associator-conditional/point-models.diff has the line numbers of staples_cubic_baselines.rs before
  the formatting; associator_conditional_results.toml applies it in a copy at 55733547, where it still applies

Confirmed by vibe: cargo fmt 1.97.0 on the parent commit gives the 21 files byte for byte; no tracked file and no
string of the registry database holds a digest of them; each of the five pinned files is bound by
data/output/audit/casimir-optics-discrimination/native-output-manifest.toml, which the policy job checks.
