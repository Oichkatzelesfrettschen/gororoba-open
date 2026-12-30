"""Check the closed forms of the four fiber counts against every retained census row.

Usage: python3 -I closed_forms.py CENSUS_CSV...
"""

import csv
import sys
from fractions import Fraction


def forms(n: int) -> tuple[Fraction, Fraction, Fraction, Fraction]:
    k, lead = n.bit_length() - 1, Fraction(n**4, 1280)
    pure = lead - Fraction(7 * n**2, 24) + Fraction(11 * n, 4) - Fraction(98, 15)
    skip = lead - Fraction(3 * n**3, 256) - Fraction(181 * n**2, 192) + Fraction(35 * n, 8) - Fraction(118, 15)
    skip += Fraction(3 * k * n**2, 16)
    near = lead + Fraction(3 * n**3, 512) + Fraction(13 * n**2, 384) + Fraction(31 * n, 16) - Fraction(88, 15)
    near -= Fraction(3 * k * n**2, 32)
    return pure, skip, near, near


def main() -> int:
    wrong = 0
    for path in sys.argv[1:]:
        with open(path, encoding="utf-8", newline="") as rows:
            for row in csv.DictReader(rows):
                counts = tuple(int(row[name]) for name in ("fiber_00", "fiber_01", "fiber_10", "fiber_11"))
                agrees = forms(int(row["dim"])) == counts and sum(counts) == int(row["n_triangles"])
                wrong += not agrees
                print(row["dim"], *counts, "agrees" if agrees else "DIFFERS")
    n = 4096
    pure, skip, near, _ = forms(n)
    print(f"{n}: F(0,1) {float(100 * (skip / pure - 1)):.3f} percent, F(1,0) {float(100 * (near / pure - 1)):.3f} percent from F(0,0)")
    return 1 if wrong or len(sys.argv) < 2 else 0


if __name__ == "__main__":
    raise SystemExit(main())
