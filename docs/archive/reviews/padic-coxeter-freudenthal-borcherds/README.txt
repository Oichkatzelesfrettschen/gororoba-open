# Adversarial review record: `algebra/padic-coxeter-freudenthal-borcherds` (PR #390)

- Date: 2026-12-23
- Repository: `gororoba-open` (`public`)
- Pull request: `#390` (`algebra/padic-coxeter-freudenthal-borcherds`)
- Initial reviewed commit: `4444dfd726d4d09e5fd0243e0b6f2918726b4abb`
- Post-resolution commit: `ce6fbb91e29c39e3deaf54824aa56a89c91830e8`
- Review tier: `T3` (`review_tier.py`; `>300` changed lines)
- Owner selections:
  - Pass 1 independent reader: `opencode-go/subq-savant-1.4-free#high` (`--visibility public`, `$0 go-free`).
  - Further local T3 readers on resolved head `ce6fbb91`: owner chose no further readers (`2026-12-23`).
  - Hosted Codex round: owner authorized `CODEX_REVIEW_UNKNOWN_USAGE=proceed` after `codex_usage.py` exit `4` (`remaining=unknown used=97 resets_at=2026-12-21T22:07:41Z source=rollout`).

## Claims under review

1. **C1 (`padic.rs`)**: Exact checked `i128` Cayley-Dickson modular arithmetic over `Z / p^k Z` (`PadicModPkCd<D>`) matching `cd_kernel::cayley_dickson::cd_basis_mul_sign`, odd-prime Hensel square-root lifting across `D = 4, 8, 16, 32` up to `p^6`, 2-adic `x^2 + 7 = 0 mod 2^k` lifting, and mod-8 quaternion obstruction check (`has_primitive_quaternion_isotropic_mod_8`).
2. **C2 (`octonion_integers.rs`)**: Exact doubled-integer `HalfIntOctonion([i32; 8])` arithmetic (`i64` intermediate norm and product, checked `i32` conversion), Kirmse 240-unit non-closure (`43,008 / 57,600`), closure across all seven maximal Coxeter-Dickson orders `O_Z`, and Wilson's octonionic Leech minimal shell (`720 + 11,520 + 184,320 = 196,560`) across all seven swap indices `1..=7`.
3. **C3 (`freudenthal_triple.rs`)**: 56-dimensional Freudenthal triple system `M(J_3(O))` with symplectic form, quartic invariant, cubic map, trilinear product, and inner derivation `Phi_{u,v}` yielding `dim der(M) = 133` (`e_7`), 5-graded KKT `1 + 56 + 134 + 56 + 1 = 248` (`e_8`), and norm-multiplicativity survival on chain subspaces at `A_4` (9D) and `A_5` (10D).
4. **C4 (`borcherds.rs`, `moonshine_congruences.rs`)**: Lorentzian `II_{1,1}` root system with `i128` bilinear form and `norm_sq`, overflow-free Weyl reflection `(m, n) -> (n, m)`, distinct `is_isotropic` (`norm_sq == 0`) and `is_imaginary` (`norm_sq < 0`) predicates, `j(tau) - 744` root-multiplicity lookup, and live cross-check against `theta_series_coefficient(4)` and `wilson_octonionic_leech_minimal_shell(1).total() == 196_560`.
5. **C5 (hygiene and CI)**: Pure Rust, zero `unsafe`, ASCII-only across all modified files, SPDX `GPL-2.0-or-later` on all newly created files, `rustfmt --edition 2024`, `clippy -D warnings`, and GitHub Actions validation green.

## Acting adversarial review (`agy`, timestamped `2026-12-23T21:35:00Z` before independent dispatch)

| # | Finding | Disposition |
|---|---|---|
| A1 | `padic.rs` unit tests covered only `D = 2, 4, 8` and `k = 5, 16`, omitting `k = 6` (`p^6`) and `D = 8, 16, 32` witness lifts. | `Fixed in ce6fbb91`: added `k = 6` (`p^6`) and `PadicModPkCd<8/16/32>` unit tests. |
| A2 | Initial PR #390 body named `two_adic_quaternion_is_obstructed` instead of exported `has_primitive_quaternion_isotropic_mod_8`. | `Fixed in PR #390 body update (2026-12-23)`: body aligned to `has_primitive_quaternion_isotropic_mod_8`. |
| A3 | `BorcherdsRoot::inner` and `norm_sq` used unchecked `i64` arithmetic. | `Fixed in ce6fbb91`: widened `inner` and `norm_sq` to `i128` and made `weyl_reflect` return `(self.n, self.m)` directly without intermediate multiplication. |

## Pass 1 independent reader (`opencode-go/subq-savant-1.4-free#high`, `--visibility public`, read `4444dfd7`)

Worktree `HEAD` (`4444dfd7`) and `git status` verified intact after reader exit (55/55 steps).

| # | Finding | Disposition |
|---|---|---|
| S1 | Brief C4 referenced `LeechLattice::DIMENSION` and `LeechLattice::theta_series_coefficient`, whereas `leech_lattice.rs` exports free function `theta_series_coefficient` and `moonshine_congruences.rs` used `24` literals without live Leech shell enumeration. | `Fixed in ce6fbb91`: cross-checked live `wilson_octonionic_leech_minimal_shell(1).total() == 196_560` beside `theta_series_coefficient(4)` in `moonshine_congruences.rs` and updated PR body to name the real symbols. |
| S2 | Unchecked `i32`/`i64` arithmetic in `HalfIntOctonion::norm_quadrupled`, `mul_quadrupled`, `BorcherdsRoot::inner`, `norm_sq`, and `weyl_reflect` could overflow on large coordinates. | `Fixed in ce6fbb91`: widened `norm_quadrupled` and `mul_quadrupled` to `i64` (checked `i32::try_from` in `mul_half_int` and `is_in_complement_ideal`), widened `BorcherdsRoot` form to `i128`, made `weyl_reflect` overflow-free, and added wide-integer overflow tests. |
| S3 | `hensel_lift_odd_prime_sqrt` docstring mentioned lifting a chosen root `r0` while the signature `(a, p, k)` selected only the smallest root. | `Fixed in ce6fbb91`: added `hensel_lift_odd_prime_sqrt_from(a, r0, p, k)`, aligned docstrings on both functions, and added branch-selection tests. |
| S4 | `BorcherdsRoot::is_imaginary` returned `true` for null vectors `(1, 0)` and `(0, 1)` where `root_multiplicity` returns `Some(0)`. | `Fixed in ce6fbb91`: restricted `is_imaginary` to `norm_sq() < 0`, added `is_isotropic` (`norm_sq() == 0`), and added isotropic tests. |
| S5 | Brief C1 named `cd_basis_mul_sign_iter` while `padic.rs:550` calls `cd_basis_mul_sign` (same sign table). | `Boundary:` both functions implement the identical Cayley-Dickson sign table (`crates/cd_kernel/src/cayley_dickson/signs.rs`); documented accurate symbol in this record. |
| S6 | Brief C5 stated all 7 modified files carried SPDX headers; three pre-existing modified files (`padic.rs`, `construction/mod.rs`, `lie/kac_moody/mod.rs`) omit them (repo rule requires SPDX on new files only). | `Boundary:` all four new files carry `SPDX-License-Identifier: GPL-2.0-or-later`; existing modified files keep their original headers untouched per repository policy. |
| S7 | Coverage gaps on `D = 8, 16, 32` / `k = 6` in `padic.rs`, `swap_index in 1..=7` and non-unit ring closure in `octonion_integers.rs`. | `Fixed in ce6fbb91`: added `k = 6` and `D = 8, 16, 32` tests, tested all seven swap indices `1..=7` in `wilson_octonionic_leech_minimal_shell`, and added non-unit Coxeter order closure tests. |

## Hosted `@Codex review` round (read `2505881`)

| # | Finding | Disposition |
|---|---|---|
| C1 | `octonion_integers.rs:77`: `norm_quadrupled` and `mul_quadrupled` accumulated in `i64`, overflowing on `HalfIntOctonion([0, i32::MIN, i32::MIN, i32::MIN, i32::MIN, 0, 0, 0])` (`4 * 2^62 = 2^64 > i64::MAX`). | Fixed in follow-up commit: widened both accumulators to `i128`, kept checked `i32::try_from`, and added regression test on four `i32::MIN` coordinates. |
| C2 | `borcherds.rs:54`: `BorcherdsRoot::inner` computed `-(m_1 * n_2 + n_1 * m_2)` in `i128`, overflowing before negation on `(i64::MIN, i64::MIN)` (`2^126 + 2^126 = 2^127 > i128::MAX`). | Fixed in follow-up commit: negated each term before subtracting (`-(m_1 * n_2) - (n_1 * m_2)`) and added regression test asserting `ext.inner(ext) == i128::MIN`. |

## Validation summary

- Initial head `4444dfd7`: 32/32 GitHub Actions CI checks passed.
- Hardened head `ce6fbb91`: `rustfmt --edition 2024 --check` pass, ASCII-only (`NON_ASCII_COUNT: 0`), and 32/32 GitHub Actions CI checks passed.
- Hosted `@Codex review` round on `2505881`: 2 P2 findings fixed in the follow-up commit (`rustfmt --edition 2024 --check`, ASCII-only, and full GitHub Actions CI re-validated).
