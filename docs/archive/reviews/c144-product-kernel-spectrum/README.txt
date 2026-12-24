Review record: audit: exact product-nullity spectrum of two-term zero divisors at 64D (C-144)

Scope. C-144 (Verified, last verified 2026-02-01) states that the zero-divisor kernel spectrum at
64D has 9 distinct values {4, 12, 16, 20, 24, 28, 32, 36, 40}. Its cited script and JSON are absent
from every commit of the repository. data/output/audit/c144-product-kernel-spectrum holds the
predictions written before the run, the program, its result and the source map. The change adds
evidence only; the registry is untouched, and the transition the source map proposes is a later
commit.

Result. Under the reading R1 of the source map (products of two-term zero divisors, the sense of
"kernel" in C-134 and C-137), the nine values of C-144 all occur and a tenth, 8, occurs on 6,384
distinct products and 435,456 of the 9,217,296 ordered pairs. The exhaustive spectrum is
{4, 8, 12, 16, 20, 24, 28, 32, 36, 40}. Predictions P1 to P5 of PREDICTIONS.txt all hold. Evidence
class: exact integer rank, computed, one program; the two-term counts equal census.json of
c1342-c168-status, and the factor and zero-product counts equal C-156.

Validation. GQ=<gororoba-quantum checkout> python3 -B -W error c144_products.py --self-test: pass.
--out result.json --workers 6: wrote, 63.9 s. python3 -B -O c144_products.py --check result.json:
equal. Registry transition through gororoba-db: not run in this commit.
