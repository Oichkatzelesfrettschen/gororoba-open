Lie algebra shared E8 frame and feature coverage

PR 346, tier T3 (workflow). Review head f266f172782383cc6473ac7a02cf1bd3d18ab440.
The acting reviewer and independent Neon high reader check the same diff.
Inspect the shared roots, affine extension, Atlas Gram matrix and CI routing.
Look for an independent literal, an untested configuration or a failed Lie
job that leaves validation green. Cite a source line and a counterexample
for each finding. The external read uses source files alone.

The acting review reproduced the Makefile collector failure on the branch.
The collector passed on main 9c4fff0a. Neon found the two stale strings,
the missing sccache install required by .cargo/config.toml and the missing
always() guard. Hosted validation skipped algebra-lie after policy failed.
The workflow and Makefile now agree, the job installs sccache and uses the
hosted worker detector. The test command locks dependencies and collects
failures with --no-fail-fast. Cargo test rejects --keep-going.

Neon identified repeated E8 blocks in E9 through E11 and a literal highest
root. extended_cartan copies CARTAN and adds the chain. E10 reuses the
E9 affine root, which derives from the simple roots and Coxeter labels.
test_e8_highest_root_theta compares the finite part. E6 and unrelated
feature combinations fall outside the Lie-only and affine changes.
The new job follows run_rust even when another crate triggers the run.
A cold build costs runner time.

Neon requested a check of the Atlas seventh vector. The test now checks
its doubled coordinates. In atlas-embeddings 0.1.1 src/e8/mod.rs,
simple_roots()[6] is e7 + e8. All eight vectors belong to E8, but their
Gram matrix is A8. Each node has at most two neighbors. The published E8
table has a node of degree three, so simultaneous relabeling cannot match
the vectors to that table. The positive table comparison and the negative
Gram comparison use the same permutation checker.

Local checks pass with Cargo 1.98.1:
  cargo test -p gororoba_algebra
  cargo test -p gororoba_algebra --no-default-features --features lie --lib --locked --no-fail-fast
  make validation-resource-contract-collectors
  actionlint .github/workflows/ci.yml
The full validation-resource-contract target requires GitHub Actions.
