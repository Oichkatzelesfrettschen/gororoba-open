# Review record: constant default actor on registry revision rows (PR 394)

- Date: 2026-12-24
- Tier: T2 (four files, under 100 changed lines)
- Claims under review: (1) no code path takes a revision actor from the environment; (2) an explicit --actor behaves
  as before; (3) commands with an optional actor outside resolve_actor record a missing actor as null; (4) no consumer
  depends on the earlier default; (5) the unit test fails on the previous code unless USER is itself "worker".

All readers confirmed claims 1 to 4 by search and by reading each call site. Claim 5 carries the stated limit.

## First reader: agy, gemini-helium-medium, on aa3141ba9

| # | Finding | Disposition |
|---|---|---|
| 1 | The test name promises more than it shows, and it passes on the previous code when USER is "worker". | Fixed in b33010fdf: renamed; the limit is stated in the pull request. |
| 2 | x87_strategy_bench.rs reads the host name into its report. | Boundary: outside the registry; separate work. |
| 3 | Six optional --actor flags do not name the default in their help text. | Fixed in b33010fdf. |
| 4 | "binaries sync" prints the actor and does not store it. | Boundary: earlier behavior, unchanged. |

## Second readers on b33010fdf: opencode-go/beam-contributor (high), opencode-go/iceman-contributor-free

| # | Reader | Finding | Disposition |
|---|---|---|---|
| 1 | both | The write-plane design document still sketches the earlier default. | Boundary: registry/knowledge_sources.toml pins its digest, so its bytes stay. |
| 2 | both | AssignLane and RegisterLocal name no default in their help text. | Refuted: these flags have no default; an absent actor is recorded as null. |
| 3 | both | AssignLane and RegisterLocal record null where the revision commands record "worker". | Boundary: earlier behavior of the export-run details, unchanged. |
| 4 | first | "worker" could equal a real account name. | Boundary: it is the value of the documented example and of the existing rows. |
| 5 | second | The test alone does not prove that the environment read is gone. | Boundary: the search for the read is the evidence; the test guards the constant. |

## Advisor on b33010fdf

No finding blocks and none needs a further code change; it confirmed each disposition above.
