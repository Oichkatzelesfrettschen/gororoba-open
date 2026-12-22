Review record: one emoji-free text rule for the registry tools
==============================================================

Subject: pull request 369, branch text-policy-emoji-free-registry.
Tier: T3 (over 300 changed lines).
Readers: agy on gemini-4-neon-low, sandboxed, MCP servers off;
opencode/nemotron-3.5-lightning-free, no MCP server. One brief of seven
claims with falsifiers. Both read head c3cd984d; items 1 to 7 are resolved
in 8f413f0a. The Advisor read 8f413f0a last; items 8 to 11 are its findings,
resolved in the commit that adds them here.

Findings and dispositions
-------------------------

1. agy, high. survives, fixed. theorem_execution.rs validated the event key,
   evidence path, stable theorem id, declaration name and log label with the
   prose rule. ascii_text checks them again; a unit test covers the key.
2. agy, medium. survives, fixed. The validators accepted C1 control
   characters (U+009B) that is_ascii refused and ansi-check rejects.
   ensure_clean_text now refuses every control character other than tab,
   newline and carriage return, and ansi-check calls the same function.
3. agy, medium. survives, fixed. split_relation preferred the spelled form
   over an earlier symbol in "a <= b" chains that mix both. It takes the
   leftmost form; two cases cover it.
4. agy, low. survives, fixed. The style guide omitted the control-character
   and no-break-space rewrites of --fix.
5. agy, low. survives, fixed. truncate_chars returned three characters for a
   limit of two.
6. Author's own read. survives, fixed. Five byte-offset slices could cut a
   multibyte character and panic: ansi terminology output, migrate_insights,
   cpd_report, generate_latex and formal_proof_tighten.
7. opencode reader: "no finding" on all seven claims. Items 1 to 3 refute
   that verdict on claims 1 and 4, so it carries no weight as assurance.

8. Advisor. boundary. Two audit bundles list the earlier sha256 of files this
   change edits: insight-reference-role-pilot/source-hashes.sha256
   (artifact_operations.rs) and vacuum-composition/dependency-input-SHA256SUMS
   (orix.rs). Both lists record inputs at capture time: main already differs
   from them on 17 and 2 other listed files, and a hidden-file search finds
   no script that recomputes them.
9. Advisor. survives, fixed. The registry binaries' whole-file ASCII test had
   been the only guard on identifiers, and \d in a pattern matches
   non-ASCII digits. ensure_registry_toml parses each TOML file read or
   written and requires ASCII in table keys and in id, uid, key, digest, slug,
   status and path fields. A scan of 1372 tracked TOML files finds 0
   violations; five bad identifiers are test cases. Theorem commands,
   toolchain and assumption names check ASCII again.
10. Advisor. survives, fixed. Shorter strings changed the line wrapping of 12
   files under nightly rustfmt; they are formatted.
11. Advisor. survives, fixed. The new module lacked an SPDX header, and the
   style guide held one British spelling.

12. opencode-go/subq-savant-1.4-free, second free reader, head 9cb26aa5.
   Nine findings, all survive, all fixed:
   a. ensure_registry_toml checks decoded keys and strings, since an escape
      can spell an emoji or a control character.
   b. The identifier key set adds uuid, digest, hash, fingerprint, ref and
      backing names, source_markdown and status_token, and reads a _json
      suffix as the bare name; the 1372 files still hold 0 violations.
   c. governance-verify and d. source_provenance apply the TOML rule to the
      TOML files they read and write.
   e. The terminal-hyperlink pattern of --fix ran across an escape and
      deleted the visible text between two links; a test covers it. The
      defect predates this change.
   f. generate_latex cut a digest at byte 16.
   g. Bidirectional overrides are refused.
   h. experiment-manifest applies the TOML rule whatever the file name.
   i. The guides say "prose check"; identifier checks keep is_ascii.
   No finding on claims 2, 4 and 7 and on ascii_text.

13. Hosted Codex, one round, head 30585c14. survives, fixed. A script had
   restored characters in five mirrors under data_core/src/registry_mirrors
   that no emitter writes: docs_insights, docs_phase1_remaining_roadmap,
   docs_synthesis_pipeline_progress, reports_convos_claim_candidates and one
   archived ci_cd_architecture page. The root guide forbids a hand edit there,
   so they hold the bytes of main again. Their converter is retired and their
   text differs from what the present emitters write, so ansi-check
   --strict-placeholders still exits 2 on these five files alone.

Measured before and after
-------------------------

Control: the atom builders run on unchanged narratives. Prediction: no
changed byte. Result: four files changed, because other narratives already
held real characters that the old builders escaped. The escape tokens had
added "U" and "2208" to symbol lists and classified set membership as an
inequality. equation_operators restores the inequality class for the
relation symbols. Equation, proof and claim atom counts did not change; the
symbol table went from 870 to 874 rows.

Boundary: archive/artifacts/benchmarks/2026-02-12 keeps its tokens, since
two registries pin the file's sha256.
