Prediction record: knowledge source index freshness check

Recorded 2026-12-22 before any run of the new subcommand. Local runs are
diagnosis; the hosted governance job of the pull request is the evidence.

Inputs: markdown-registry built from the branch; the branch checkout cut
from origin/main 2db85464; a scratch clone at 131ed01c~0 or an earlier
commit that carries a stale index.

Predictions:
1. The unit test builds an index in a temporary repository and passes
   verification; a flipped digest, a same-length byte change, an appended
   line, a new Markdown file and a removed one each fail it; regeneration
   passes it again.
2. Branch head: markdown-registry verify-knowledge-sources exits 0, and
   the committed index equals the generator output byte for byte.
3. A checkout with one edited digest in registry/knowledge_sources.toml
   exits nonzero and names the path and the sha256 field.
4. The hosted governance job prints "[done] verify-knowledge-sources".

Counts against: any outcome opposite to its prediction.

Outcome (2026-12-22, the build host, validation profile, -j2; diagnosis):

1. Held. cargo test -p gororoba_cli_data --bin markdown-registry: 4 passed.
   cargo clippy on the same target with -D warnings: exit 0.
2. Held. verify-all on the branch checkout exits 0 with 170 files; the
   regenerated index is byte-identical to the committed one.
3. Held. One edited digest in a scratch clone of 2db85464: exit 1,
   ".github/copilot-instructions.md: sha256 differs".
   Additionally the checkouts at the parents of 47580a24, 024b3ffe and
   21469cd3 each exit 1 and name stale paths.
4. Read from the hosted governance job of the pull request.
