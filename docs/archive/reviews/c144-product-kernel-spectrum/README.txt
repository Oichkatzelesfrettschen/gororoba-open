Review record: audit: exact product-nullity spectrum of two-term zero divisors at 64D (C-144)

Scope. C-144 (Verified, last verified 2026-02-01) states that the zero-divisor kernel spectrum at
64D has 9 distinct values {4, 12, 16, 20, 24, 28, 32, 36, 40}. Its cited script and JSON are absent
from every commit of the repository. data/output/audit/c144-product-kernel-spectrum holds two
prediction records, each written before its run, the program, its result and the source map. The
change adds evidence only and applies no registry transition.

Result. Products of two-term zero divisors were computed exhaustively under two readings: R1 with
factors e_i + e_j and e_i - e_j, and R2 with plus-sign factors alone. Under each, the nine values
of C-144 all occur and a tenth, 8, occurs: on 6,384 distinct products and 435,456 of 9,217,296
ordered pairs under R1, and on 6,132 distinct products and 108,864 of 2,304,324 ordered pairs under
R2. Both spectra are {4, 8, 12, 16, 20, 24, 28, 32, 36, 40}. Predictions P1 to P8 all hold. A
second route (the specification's own matrix builder and fraction-free integer elimination)
recomputes 1,606 sampled products and agrees on each. C-134 and C-137 state samples, so C-144 may
describe a sample; that reading is untested, since the sample is lost. Evidence class: exact
integer rank, computed, one program; the two-term counts equal census.json of c1342-c168-status,
and the factor and zero-product counts equal C-156.

Validation. GQ=<gororoba-quantum checkout> python3 -B -W error c144_products.py --self-test: pass.
--out result.json --workers 6: wrote, 80.1 s. python3 -B -O c144_products.py --check result.json:
equal. Three mutants each stop the run before a result is written: a nullity of 8 reported as 12 on
four-term elements with an even least index (stopped in level() by the second route at 32D), the
factor sign r dropped from the one term at index j xor l in products() (stopped in validate() by
the distinct-product literal at 64D), and a product key that ignores relative signs (stopped in
validate() by the requirement that each value of C-144 occurs). Replacing r by +1 in every term is
no mutant: the two sign choices are enumerated, so the multiset of products is unchanged. Registry
transition: not run; it is a separate change.

Local review, first reader (gemini-4-neon-high, on 588b41fcb, verdict fix first): reproduced
result.json, matched the matrix convention entry for entry with cd_core.left_mult_matrix_exact, and
confirmed the ranks of eleven witnesses with three other rank routines. Its findings and their
dispositions: validate() left the stated counts unguarded and one mutant of nullity() passed every
control (fixed: a literal for each stated count and the second route); PREDICTIONS.txt names an
unpublished working note (kept: the prediction record keeps its bytes, and source-map.toml gives
the census digest as its own input); source-map.toml lacked the input and registry_overlap arrays
(fixed); one earlier commit body line has 89 columns (kept: history is not rewritten, and the
squash message is wrapped); the docstring of pack() omitted its bounds (fixed, with a require).

Local review, second reader (opencode-go/iceman-contributor-free, on 233295e3d, verdict fix first):
reproduced result.json and re-read each fix. Its findings and their dispositions: the mutants were
named too loosely, and replacing a factor sign by +1 throughout changes nothing (fixed: each mutant
is named with the check that stops it); both nullity routes share cd_sign (stated in
source-map.toml); "every 400th code" misdescribed the sample (fixed); the plus-sign ordered-pair
counts other than nullity 8 have no literal (stated: a required ratio of four to the R1 counts
holds them). A literal now holds the three sample counts.

Last reviewer (the Advisor, on d3a52dbb8): the dispositions of both readers hold. It found that
three wording fixes of the second pass had not reached source-map.toml (the sample description, the
shared sign specification and the ratio that holds the plus-sign pair counts); they are written in
the commit that adds this paragraph. Hosted round: one Codex review on the pull request.
