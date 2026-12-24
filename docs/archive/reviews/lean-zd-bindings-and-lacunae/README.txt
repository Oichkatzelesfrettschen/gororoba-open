# Adversarial review record: `registry/lean-zd-bindings-and-lacunae` (PR #391)

- Date: 2026-12-24
- Repository: `gororoba-open` (`public`)
- Pull request: `#391` (`registry/lean-zd-bindings-and-lacunae`)
- Initial reviewed commit: `14676455`
- Pass-1 resolution commit: `093fdecabf513249d79ee9b43f1718e79cc8d5e0`
- Pass-2 resolution commit: committed alongside this record
- Review tier: `T3` (`review_tier.py`; `>300` changed lines)
- Owner selections:
  - Pass 1 independent reader: `opencode-go/subq-savant-1.4-free#high` (`--visibility public`, `$0 go-free`).
  - Pass 2 independent reader on `093fdeca`: `opencode/muse-ember-1.1-free#high` (`--visibility public`, `auto-free`, `$0 zen-free`).
  - Hosted Codex round: owner authorized `CODEX_REVIEW_UNKNOWN_USAGE=proceed` after `codex_usage.py` exit `4`.

## Claims under review

1. **C1 (`PROOF-351`, `C-1538` and `C-1539` bindings + `moreno_1997` 16D/32D regression test)**:
   - `crates/moreno_1997/src/lib.rs::test_corollary_1_6_four_way_zd_symmetry_and_prop_1_7_skew_kernel` verifies Moreno Corollary 1.6 four-way zero-divisor symmetry, trace zero, nilpotent absence, and Proposition 1.7 skew-symmetry and kernel equality at 16D and 32D.
   - `gororoba-db` transition events 250 (`C-1538`) and 251 (`C-1539`) move both claims `Theoretical -> Verified` with `C-1538` `formal_proof` naming all five `AnnihilatorSymmetry.lean` lemmas (revision 1129) and `C-1539` naming `MorenoKernel.lean` at `gororoba-math@6e7b0a50622bd1749aa5dc5cc9ccc2f572bc5b1e`, exported to `claims.toml` and `claims_registry_mirror.rs`.
2. **C2 (`MATH-521`, `registry_integrity.rs`, `conflict_markers.toml`, `lacunae.toml`)**:
   - Removes terminal `CLOSED_SOURCE_INSUFFICIENT` and `CLOSED_METHODOLOGY_INSUFFICIENT` from `UNRESOLVED_STATUS_TOKENS`.
   - Calibrates `claim_status_statement_tension` with word-boundary matching, `n't` contraction normalization, `POSITIVE_VERDICT_NEGATORS`, procedural `verified against` / `when verified` guard (retiring `CM-0001` on `C-020`), `FALSIFIED` in `REFUTED_STATUS_TOKENS`, and an 8-word `consistent`/`inconsistent` proximity window.
   - Drops un-adjudicated stale open scan rows only when `legacy_origin == "conflict_marker_scan"` and raw `status == "open"`, keeping `legacy_manual`, empty-status, `L-785` (`deferred`), and all resolved history rows strictly idempotent across repeated regenerations (`markers=98`, `lacunae=273`).
3. **C3 (CI, verification, and hygiene)**:
   - 33/33 GitHub Actions CI checks green on `14676455` and `093fdeca`, `registry-integrity --verify` passes (`markers=98`, `lacunae=273`), `clippy -D warnings` and 13/13 unit tests pass, added lines are ASCII-only, and zero private paths, hostnames, or AI attribution appear.

## Acting adversarial review (`agy`, timestamped `2026-12-23T22:14:00Z` before independent dispatch)

| # | Item | Disposition |
|---|---|---|
| A1 | Verified `C-1538` transition rationale and `unresolved_assumptions` distinguish the five individual `AnnihilatorSymmetry.lean` theorems from the packaged four-way corollary proved in Rocq and Rust. | Confirmed; no over-claim. |
| A2 | Lexical 3-word `NEGATORS` window covers local negations (`not refuted`, `no contradiction`) while long-range syntactic negation remains outside the heuristic. | `Boundary:` documented as lexical heuristic limit. |

## Pass 1 independent reader (`opencode-go/subq-savant-1.4-free#high`, read `14676455`, 55/55 steps)

Worktree `HEAD` (`14676455`) and `git status` verified intact after reader exit.

| # | Finding | Disposition |
|---|---|---|
| F1 | Hand evaluation claimed `(e3 + e10)(e6 - e15) = -2e5 != 0` in `moreno_1997/src/lib.rs:910-955`. | `Refuted:` `cd_kernel` computes `e3*e6 = +e5` and `e10*e15 = -e5`, so `(e3 + e10)(e6 - e15) = 0`; confirmed by 15/15 passing `moreno_1997` tests and 33/33 CI checks on `14676455` and `093fdeca`. |
| F2 | `C-1538` `formal_proof` listed 2 of the 5 `AnnihilatorSymmetry.lean` lemmas cited in `status_note`. | `Fixed in 093fdeca`: updated `C-1538` `formal_proof` (revision 1129) to list all five `CayleyDickson.Tower` lemmas. |
| F3 | `ci/gororoba_math.pin` (`0c818156`) differs from external Lean locator commit (`6e7b0a50`). | `Boundary:` `ci/gororoba_math.pin` pins `rocq/open` while external Lean locators carry their own commit and file sha256s. |
| F4 | `Verified` + `"falsified"` missed by `NEGATIVE_TERMS`, and `FALSIFIED` absent from `REFUTED_STATUS_TOKENS`. | Partially fixed / partially refuted: added `"FALSIFIED"` to `REFUTED_STATUS_TOKENS` (`Fixed in 093fdeca`); adding `"falsified"` to `NEGATIVE_TERMS` is `Refuted:` live `registry/claims.toml` holds 11 `Verified` negative-result claims (`C-1136`, `C-1137`, `C-1323`, `C-1352`, `C-1373`, `C-1391`, `C-1419`, `C-1420`, `C-1421`, `C-1422`, `C-798`) that legitimately report falsified sub-hypotheses, and `NEGATIVE_TERMS` also drives `section_polarity_conflict`. |
| F5 | Calibration test shortened `C-020` while real `C-020` still fired `CM-0001` via `"when verified against"`. | `Fixed in 093fdeca`: skipped procedural `"verified against"` / `"when verified"`, tested verbatim `C-020` statement, and retired `CM-0001` (`markers 99->98`, `lacunae 274->273`). |
| F6 | Contractions (`isn't`), `"failed to be verified"`, and global `consistent`/`inconsistent` masking. | `Fixed in 093fdeca`: normalized `"n't"` to `" not"`, added `POSITIVE_VERDICT_NEGATORS`, and bounded `consistent`/`inconsistent` suppression to an 8-word window with unit tests. |
| F7 | Open `legacy_manual` conflict-titled rows and empty-status rows were dropped silently without tests. | `Fixed in 093fdeca` (later hardened for 2-pass idempotence per Pass-2 M1 below). |
| F8 | Removing `Closed/*-Insufficient` tokens retires `L-033` (`C-033`) and other closed claims. | `Refuted:` `C-033` was already closed via `docs/C033_SU5_MAPPING_CLOSURE.md`, and removing terminal `Closed/*-Insufficient` tokens is the approved `MATH-521` policy change. |

## Pass 2 independent reader (`opencode/muse-ember-1.1-free#high`, read `093fdeca`, 20/20 steps)

Worktree `HEAD` (`093fdeca`) and `git status` verified intact after reader exit. Confirmed C1 statically and validated Pass-1 dispositions F1-F6 and F8.

| # | Finding | Disposition |
|---|---|---|
| M1 | Non-idempotence in the F7 retention gate (`registry_integrity.rs:658-665`): retained `legacy_manual` open rows and empty-status rows were rewritten to `origin = "conflict_marker_history"` and `status = "open"`, causing a second regeneration pass to drop them. | `Fixed in follow-up commit:` narrowed the stale-drop condition to `legacy_origin == "conflict_marker_scan" && !live_conflicts.contains_key(&lacuna_id) && raw_status == "open"`, so rows promoted to `conflict_marker_history` (including retained `legacy_manual` and empty-status rows) remain strictly idempotent across all subsequent regenerations; added 2-pass round-trip idempotence assertion to `retired_open_conflict_scan_rows_drop_while_resolved_history_persists`. |

## Validation summary

- `14676455`: 33/33 GitHub Actions CI checks passed.
- `093fdeca`: `registry-integrity --verify` (`markers=98`, `lacunae=273`), `clippy -D warnings`, 13/13 unit tests, and 33/33 GitHub Actions CI checks passed.
- Pass-2 idempotence fix + this archive record: `rustfmt --edition 2024 --check`, ASCII-only, hosted `@Codex review` round 1 of 1, and full GitHub Actions CI.
