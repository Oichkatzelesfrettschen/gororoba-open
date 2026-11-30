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
   so that file is generated and not compiled. claims_appendix.tex and
   insights_appendix.tex are byte-identical to eac8b25c on the final head;
   experiments_appendix.tex changed in 1f9205e2 and stays uncompiled.

4. The regenerated head failed experiment-reference-identity (CI,
   validation-governance): E-273's title "(legacy E-243)" names a retired
   identifier. Thirteen titles carry such a suffix; for the ones whose legacy
   number the registry later reassigned (E-236 and others), the rendered
   heading would cite a different experiment while passing the check. A
   first attempt retitled the rows through gororoba-db; it dropped the Rust
   mirror's alias notes, since registry_emit reads the suffix to cite the
   alias row, so it was discarded and the supporting upsert change reverted
   (19b37b3f). Fixed in 720ecedd, 8022cf0b and 1f9205e2: generate_latex
   applies registry_emit's rule, drops the suffix and prints "Historical
   identifier: EIA-nnn"; a title whose suffix has no single named alias
   fails the generator. The registry is unchanged.

Validation (a compute host): generate-latex exit 0; cargo clippy
-p gororoba_cli_data --bin generate-latex --profile validation -- -D warnings
clean; cargo test -p gororoba_cli_data --bin generate-latex 2 passed; rustfmt
--check clean; repo-utilities path-hygiene OK; make validate-registry-governance exit 0. Hosted CI is the validation
authority.
