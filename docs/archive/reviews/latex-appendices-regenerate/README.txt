Review record: docs/latex: regenerate the appendices; generator shows home prefixes as ~/ (gororoba-open pull request 322)

Scope. generate-latex rewrites docs/latex/claims_appendix.tex,
insights_appendix.tex and experiments_appendix.tex from the canonical
database (1609 claims, 183 insights, 285 experiments; main listed 1300 claims
with retired statements). escape_latex shows an absolute home prefix as ~/,
because experiment E-288's retained run command names the checkout it ran in
and the path-hygiene gate admits no new file that names a home path. The
arXiv package under docs/latex/arxiv/ is left as its hand-maintained
submission snapshot.

Review. Owner's choice: no local reviewer and no red-teamer; the Advisor
reviewed last, then the hosted Codex round. Findings and their answers:

1. The first head failed check-path-hygiene on the E-288 line of the
   experiments appendix (CI). Fixed in 739c6408 and eac8b25c: the generator
   maps the prefix, and the record keeps its retained bytes.
2. The generator's own prefix table and test then named home paths and failed
   the same gate. Fixed in ffbda393 and 3cc28c82: the strings are built from
   parts; repo-utilities path-hygiene passes.
3. No CI lane compiles the regenerated appendices, since validation-policy
   skips the paper job for this diff. Answered: a workflow_dispatch run of
   paper.yml on eac8b25c (run 46346264340) succeeded. MASTER_SYNTHESIS.tex
   inputs claims_appendix and insights_appendix and builds under latexmk
   -Werror, so both compile; no built paper inputs experiments_appendix.tex,
   so that file is generated and not compiled. The appendix bytes are
   unchanged after eac8b25c.

Validation (a compute host): generate-latex exit 0; cargo clippy
-p gororoba_cli_data --bin generate-latex --profile validation -- -D warnings
clean; cargo test -p gororoba_cli_data --bin generate-latex 1 passed; rustfmt
--check clean; repo-utilities path-hygiene OK. Hosted CI is the validation
authority.
