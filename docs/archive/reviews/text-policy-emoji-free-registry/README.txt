Review record: one emoji-free text rule for the registry tools
==============================================================

Subject: pull request 369, branch text-policy-emoji-free-registry.
Tier: T3 (over 300 changed lines).
Readers: agy on gemini-4-neon-low, sandboxed, MCP servers off;
opencode/nemotron-3.5-lightning-free, no MCP server. One brief of seven
claims with falsifiers. Both read head c3cd984d.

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
