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
equal. Three mutants (a wrong nullity on one support class, a dropped factor sign, a sign-blind
product key) each fail validate(). Registry transition: not run; it is a separate change.
