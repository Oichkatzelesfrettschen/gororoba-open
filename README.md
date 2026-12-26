# open\_gororoba

A pure-Rust computational physics workspace bridging Cayley-Dickson
algebra, heliospheric plasma dynamics, lattice-Boltzmann turbulence,
GPU-accelerated simulations, formal verification, and multi-spacecraft
observational analysis -- from quaternions to 16384-dimensional algebras,
from 0.05 AU (Parker Solar Probe) to 137 AU (Voyager interstellar).

## Quick start

```bash
# Prerequisites: Rust nightly (pinned via rust-toolchain.toml)
git clone https://github.com/Oichkatzelesfrettschen/gororoba-open.git
cd gororoba-open

# Build the entire workspace
cargo build --workspace

# Run the quality gates
make governance-gate       # Full 7-check registry + integrity gate
make rust-clippy           # Clippy with warnings-as-errors
cargo test --workspace     # Full test suite
```

## Project layout

```
gororoba-open/
  crates/              68 Rust crates (libraries + CLI binaries)
  registry/            TOML registries (claims, insights, experiments, binaries)
  registry/canonical/  SQLite source-of-truth database (control_plane.sqlite3)
  data/                External datasets and computed results (LFS-tracked)
  db/migrations/       14 SQLite migration scripts
  docs/                Synthesis documents, evidence notes, architecture references
  Makefile             Build, test, governance, and CI targets
```

## Root discipline

The repository root is treated as a workspace entrypoint, not a scratchpad.

- Canonical visible root files: `Cargo.toml`, `Cargo.lock`, `Makefile`,
  `README.md`, `LICENSE`, `agents.toml`, formatter/lint config, `results.json`,
  and the tracked root test fixtures.
- Canonical visible root directories: `crates/`, `docs/`, `registry/`,
  `data/`, `db/`, `reports/`, `plans/`, `archive/`, `scripts/`,
  `apps/`, `bin/`, `docker/`, `curated/`, and `xtask/`.
- Canonical hidden support surfaces: `.githooks/` and `.github/`.
- Local-only temporary directories may appear during development:
  `.cache/`, `target/`, `target_codex_hve/`, `target_codex_hve2/`, `build/`,
  `logs/`, `out/`, `.claude/`, `.playwright-mcp/`, and similar tool caches.
- User-local config/cache surfaces such as `~/.cargo/config.toml`,
  `~/.config/nextest.toml` and `~/.gemini/settings.json` must not be versioned
  inside the repository. The literature caches live in the primary checkout's
  git-ignored `.cache/lit-cache/` (`GOROROBA_LIT_CACHE` overrides it).
- Use `make bootstrap-user-local-xdg` to install the supported user-local
  config bundle; see `docs/engineering/user_local_bootstrap.txt`.
- API keys and service tokens must live in user-local environment variables or
  a secret manager, never in versioned workspace files. `lit_search` variables are
  documented in `docs/engineering/lit_search_env_vars.txt`, and heliophysics
  DONKI access uses optional `NASA_API_KEY` from the user environment. The
  broader runtime env inventory lives in `docs/engineering/runtime_env_inventory.txt`.
- Local-only temporary root files may appear during proof or profiling work:
  `.codex`, `.gororoba.db`, `.lia.cache`, and `.nra.cache`.
- Profiling payloads belong under `reports/profiling/` rather than in the root.
- Loose screenshots, ad hoc Markdown notes, and ambiguous scratch directories do
  not belong in the root. Promote them into `docs/`, `data/artifacts/`, or
  `archive/` instead.

## Registry and claims system

The project tracks every conjecture, measurement, and computation as a
**claim** with a unique ID (C-001 through C-1805). Each claim has a
status (`Verified`, `Refuted`, `Provisional`), a source location in
the codebase, and optionally a formal proof in Rocq.

| Registry                    | Entries | Purpose                             |
| --------------------------- | ------- | ----------------------------------- |
| `registry/claims.tsv`       | 1618    | Conjectures, theorems, measurements |
| `registry/insights.toml`    | 183     | Cross-domain research discoveries   |
| `registry/experiments.toml` | 285     | Reproducible experiment definitions |
| `registry/binaries.toml`    | 392     | CLI binary inventory                |

### SQLite source of truth

The `registry/canonical/control_plane.sqlite3` database is the
**authoritative source of truth** for all structured metadata. TOML
and TSV files are read-only compatibility exports. A claim with a verdict
sits in `registry/claims_resolved.tsv` and a settled insight in
`registry/insights_resolved.toml`; the counts above cover both files of each
pair. The database provides:

- 73 tables across 14 migrations
- FTS5 full-text search over research narratives
- Provenance tracking for all artifacts
- Planning tables (roadmap, todo, next-actions) with dependency graphs
- Knowledge graph (equation atoms, proof skeletons, derivation steps)

See [docs/db/ARCHITECTURE.md](docs/db/ARCHITECTURE.md) for the full
schema and migration workflow. The workspace pins stable Rust with default
LLVM codegen; the historical cg_clif SIMD containment note for the
`wide` / `pulp` / `simsimd` / `faer` subtree lives in
`docs/engineering/cg_clif_simd_containment.txt`. For the
claim-bearing parity contract and one traced Cayley-Dickson vertical slice,
see `docs/engineering/simd_scalar_parity_contract_2026_04_06.txt` and
`docs/engineering/cayley_dickson_associator_vertical_slice_2026_04_06.txt`.
For the current `data_core` pure-vs-fetch seam map and the next non-network
carve-out plan, see `docs/engineering/data_core_surface_audit_2026_04_06.txt`.
The extracted non-network artifact helpers now live in
`crates/data_artifacts_core`.

### CLI tools

```bash
# Database overview and audit
cargo run -p gororoba_db --bin gororoba-db -- stats
cargo run -p gororoba_db --bin gororoba-db -- audit

# Import planning data from TOML into SQLite
cargo run -p gororoba_db --bin gororoba-db -- import-planning

# Full-text search across research narratives
cargo run -p gororoba_db --bin gororoba-db -- search "algebraic structure"

# Provenance indexing and verification
cargo run -p gororoba_cli_provenance --bin provenance -- doctor
```

## Crate ecosystem

The workspace is organized into domain-specific crates:

### Core libraries

| Crate                    | Purpose                                                         |
| ------------------------ | --------------------------------------------------------------- |
| `cd_kernel`              | Cayley-Dickson algebra engine (signs, zero divisors, AVX2 SIMD) |
| `algebra_analysis`       | Box-kite alignment, spectral analysis, obstruction theory       |
| `algebra_experimental`   | Experimental algebraic structures (SU(5), braiding, imbalance)  |
| `gororoba_algebra`       | Lie algebras, Golay code, Leech lattice, GPU dispatch           |
| `verified_core`          | Formally verified computations (unified action, spectral dim)   |
| `cosmology_core`         | NFW halos, harmonic stacking, DC14 profiles                     |
| `quantum_core`           | Quantum field manifolds, renormalization                        |
| `gr_core`                | General relativity, ADM formalism, NanoGrav fitting             |
| `stats_core`             | Bootstrap CI, mutual information, quantile regression           |
| `tensor_core`            | Tensor-train cross approximation                                |
| `spectral_core`          | Surrogate models, spectral methods                              |
| `lbm_3d` / `lbm_3d_cuda` | Lattice-Boltzmann 3D (CPU + CUDA MRT + Vulkan)                  |

### Data and provenance

| Crate              | Purpose                                                                                    |
| ------------------ | ------------------------------------------------------------------------------------------ |
| `data_core`        | Catalog loaders (MaNGA, LoTSS, FITS, VOTable, OMNI, Ulysses)                               |
| `provenance_store` | SQLite-backed artifact and metadata store                                                  |
| `provenance_core`  | Provenance data model                                                                      |
| `provenance_ops`   | Data ingest pipelines (ORIX, HEASARC, AMDA HAPI)                                           |
| `gororoba_db`      | `gororoba-db` CLI for database operations                                                  |
| `lit_search`       | Repo-owned Rust literature search, deduplication, citation verification, and PDF retrieval |

`lit_search` reads optional keyed-source credentials from user-local
environment variables only. See
`docs/engineering/lit_search_env_vars.txt` for the supported variable names and
installation guidance.

Heliophysics DONKI ingestion also reads optional `NASA_API_KEY` from the user
environment. If it is unset, the runtime falls back to public CCMC endpoints
instead of using versioned workspace secret files or a bundled demo key.

The full runtime environment inventory, including non-secret tuning variables,
is documented in `docs/engineering/runtime_env_inventory.txt`.

### CLI binaries (377 registered)

| Crate                     | Representative binaries                                      |
| ------------------------- | ------------------------------------------------------------ |
| `gororoba_cli_data`       | NanoGrav timing, LoTSS fetch, CD cache, entropy audit        |
| `gororoba_cli_physics`    | Heliosphere pipeline (15 bins), box-kite alignment, LBM sims |
| `gororoba_cli_algebra`    | Spectral flow, Majorana braiding, ZD resonance               |
| `gororoba_cli_quantum`    | Fracton codes, pseudospectrum, absorber Pareto               |
| `gororoba_cli_governance` | Registry integrity resolution, markdown registry             |

## Heliosphere research pipeline

The project includes a complete multi-spacecraft heliosphere analysis
pipeline spanning 13 missions (ACE, Cassini, Helios 1/2, IBEX, IMP 8,
Juno, New Horizons, OMNI, Parker Solar Probe, Solar Orbiter, STEREO-A,
Ulysses, Voyager 1/2, WIND) from 0.05 to 157 AU:

1. **Feature cube**: Unified 16D hourly records from all missions
2. **Magnetic Takens embedding**: 4-step delay into sedenion (16D) space
3. **Quench scan**: Associator norm mapped across (r, latitude) bins
4. **Box-kite alignment**: GPU-accelerated PSL(2,7) permutation scan
5. **Null audit**: Temporal-shuffle and channel-permutation deconfounding
6. **Backend parity**: CPU/CUDA/Vulkan numerical equivalence verified

See `docs/reports/RC1_EVIDENCE_NOTE.md` for the frozen evidence envelope.

## Formal verification

The Rocq files of gororoba-math `rocq/open` verify algebraic identities, norm
bounds, and obstruction invariants. Registry rows and receipts here name them
by the locators they were recorded under, `proofs/<path>`, which denote
gororoba-math `rocq/open/<path>`. `GOROROBA_MATH` names a gororoba-math
checkout, and `ci/gororoba_math.pin` names the commit that hosted validation
fetches. This repository runs no Rocq: gororoba-math builds and checks the
proofs (its README gives the commands) and produces the kernel replay evidence
that `gororoba-db theorem identity record-kernel-evidence --evidence FILE`
ingests.

Key tactics: `ring_simplify; lra` for concrete norm proofs,
`cbv [whitelist]` for Cayley-Dickson dimension >= 8 (avoids OOM from
`simpl`). Tower proofs use `rewrite sed_mul_scale_left` for O(seconds)
compilation vs O(hours) for monolithic `ring`.

## Quality gates

| Gate        | Command                  | Enforced                           |
| ----------- | ------------------------ | ---------------------------------- |
| Clippy      | `make rust-clippy`       | Warnings-as-errors (`-D warnings`) |
| SemVer      | `make rust-semver-check` | Public API compatibility           |
| Tests       | `cargo test --workspace` | Full suite, 0 tolerance            |
| Text policy | `make ansi-check`        | Emoji and control-character checks |
| Terminology | `make terminology-gate`  | 8 banned patterns                  |
| Governance  | `make governance-gate`   | 7-check registry + integrity       |
| Hosted CI, pull requests | `.github/workflows/pr.yml` | Workflow lint, resource contract, spelling, and a green nightly on main |
| Hosted CI, nightly | `.github/workflows/ci.yml` | Workspace lint and tests, governance, retained audits, and dependency policy |

GitHub Actions owns repository validation. The repository installs no local
Git hook, and legacy local gate entry points fail before building Rust tools. Push
a branch to trigger the authoritative workflow. Developers may run a focused
Cargo command to diagnose a named component, but that result is not a
repository-validation verdict. Pull requests and main pushes run
checks that end within two minutes; the nightly run covers the whole
workspace, documentation, proofs and papers, and the Monday run adds the
surveys and benchmarks. A dispatch of `ci.yml` on a branch runs the affected
components before a merge.

## Toolchain

- **Rust**: stable `1.97.0` (pinned via `rust-toolchain.toml`)
- **Edition**: 2024
- **Build**: default LLVM codegen for all profiles (stable pin; no Cranelift)
- **GPU**: CUDA via `cudarc 0.19.1`, Vulkan via `ash` (feature-gated)
- **Formal proofs**: built in gororoba-math (Rocq 9.3.0)
- **Allocator**: mimalloc (workspace default)

## License

GPL-2.0-only
