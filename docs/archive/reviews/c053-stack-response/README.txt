Review record: materials_core: transfer-matrix response of the C-053 stack (pull request 331)

Scope. C-053 maps eight labelled layers to a thin-film stack in which every layer has the index
1.75 + 0.05i. The tmm_absorptance column is a single-interface transmittance. The change adds
c053_stack_response, which runs the stack through effective_medium::tmm_reflection (R = 0.0107,
T = 0.6573, A = 0.3320 at 550 nm against the column value 0.925620), documents the column, and sets
a registry status note that names C-053 a degenerate toy and negative control.

Reviewers. codex (gpt-daybreak-blue-latest, high), read-only, at head 442a7480, by source reading;
it ran no build or test. The Advisor reviewed last.

Findings.
1. codex: the field documentation of TmmResult.transmittance reads |t|^2 while the routine applies
   the exit-to-incident flux ratio. Checked at the field and at the conversion in tmm_reflection.
   Fixed: the field documentation names the power transmittance.
2. codex: the recorded 550 nm values have no direct regression assertion; the separation test
   accepts any positive absorptance away from the column value. Fixed: the test
   stack_response_at_550_nm_matches_recorded_values asserts R, T and A to 1e-4.
3. codex: the assertion R + T + A = 1 restates the definition A = 1 - R - T. Fixed: the test is
   renamed stack_response_components_are_fractions and bounds each component to [0, 1].

Dispositions the reviewer proved by reading the source: layer order, thicknesses and units match
the transfer-matrix contract, with air on both sides at normal incidence; a positive imaginary
index attenuates; the recorded values have the expected scale (Beer-Lambert survival 0.694 through
320 nm, front-surface reflectance 0.0747, optical phase 6.397 rad near one full wave); the
registry export and the canonical database agree and the status of C-053 is unchanged; the optical
construction never reads the algebraic labels.

Validation. GitHub Actions on the pull-request head; no local build ran.

Advisor. Concurred with the three dispositions. It required a rustfmt check of the hand-edited test
(two assertions were reflowed), a check that no record or registry text names the renamed test (none
does), a check that no digest pin names effective_medium.rs (none does), and that a failing
regression assertion be answered with the printed values and not a wider tolerance.

Brief given to the reviewer: gororoba-open pull request 331, transfer-matrix response of the C-053 stack

Read first: the workspace agent guide, its reference section "Reviews and merges detail", then the agent guides
of this repository (root, registry and crates). Work read-only: change no file except your report; never
commit, push, stash or start a cloud resource; spawn no subagents; call no MCP tool. This machine is a build host:
run no cargo, make, Python or test command here or elsewhere; this repository validates on GitHub Actions, and the
hosted checks are green on this head (24 success, 7 skipped). Reason from the source.

Material: this directory is the worktree of branch `materials-c053-stack-response` at head 442a7480 (fixed for the
round). Read `git diff origin/main...HEAD`.

Context: claim C-053 maps eight Cayley-Dickson-labelled layers to a thin-film stack in
`crates/materials_core/src/pathion_toy_mapping.rs`. Every layer has the same index n = 1.75 + 0.05i, and the
existing `tmm_absorptance` column is one minus a single-interface Fresnel reflectance, not a transfer-matrix result.
The change adds `c053_stack_response(wavelength_nm)`, which runs the stack through
`effective_medium::tmm_reflection`, and a registry status note calling C-053 a degenerate toy and negative control.

Claims under review. For each: proved, wrong, or weaker than stated, with file:line.

1. `c053_stack_response` passes the stack to `tmm_reflection` with the right layer order, thicknesses and units
   (nm against the routine's expected unit), the right incident and exit media, normal incidence, and the sign
   convention of the imaginary index that the routine expects (absorbing, not gain).
2. R + T + A = 1 holds by construction or by test, and T is a power transmittance (with the exit-medium index
   factor if the routine returns an amplitude).
3. The recorded values R = 0.0107, T = 0.6573, A = 0.3320 at 550 nm are plausible for eight layers of
   n = 1.75 + 0.05i at the stated thicknesses: check the order of magnitude by hand (Beer-Lambert through the total
   thickness, front-surface Fresnel reflectance of about 0.074 for n = 1.75 in air, interference).
4. The doc comment on `tmm_absorptance` states correctly what that column is, and the existing negative-control
   test still tests what it claims.
5. The five new tests can fail: each has an input on which it would reject (name any that is a tautology).
6. The registry note is consistent between `registry/claims.toml` and the canonical database, and the status of
   C-053 is unchanged apart from the note.
7. Nothing in the change claims that the Cayley-Dickson labels affect the optical response.

Report format: findings ranked by consequence, each with file:line and the smallest change that fixes it; then the
seven claim dispositions.
