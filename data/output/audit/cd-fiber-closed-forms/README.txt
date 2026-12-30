Closed forms of the fiber counts of the component triangles

The census (dimensional-census) classes each triangle of the zero-divisor
components at dimension n = 2^k by the pair F, with the vertices in the
order i < j < l. At n = 4 to 1024 the counts equal

  F(0,0)          n^4/1280 - 7n^2/24 + 11n/4 - 98/15
  F(0,1)          n^4/1280 - 3n^3/256 - 181n^2/192 + 35n/8 - 118/15 + 3kn^2/16
  F(1,0) = F(1,1) n^4/1280 + 3n^3/512 + 13n^2/384 + 31n/16 - 88/15 - 3kn^2/32

The three forms satisfy F(0,1) + F(1,0) + F(1,1) = 3 F(0,0) for all n, k.

Source of the forms. They were fitted on the seven rows n = 4 to 256 of
data/csv/apt_dimensional_census_summary.csv. F(0,0) has four coefficients;
each other form has six, so its fit has one equation more than unknowns.
Among the 15 terms n^a k^b with a = 0 to 4 and b = 0 to 2, these are the
only sets of four and of six terms that meet the seven counts, and no
smaller set meets them. The terms were chosen by that search, so it bounds
the choice and proves nothing for larger k.

Test. The counts at n = 1024 were written down from the forms on 2026-12-30
before the run, and the registry held none; the exhaustive census gives the
same integers. The forms also give the counts at n = 512, which C-531 had
recorded in 2026-02. No proof is recorded.

If the forms hold for every k, the offsets of the mixed classes from F(0,0)
fall as 1/n: F(0,1) like -15/n and F(1,0) like +7.5/n. At n = 4096 they give
-0.354 and +0.177 percent.

Files: apt_dimensional_census_512_1024.csv holds the two census rows. The
toml and txt files are the specifications of C-524, C-602, E-014 and I-018,
applied through gororoba-db. The other claims of the same change took a new
path in where_stated alone, and the roadmap entry took the text of I-018.

Check: cargo test -p gororoba_cli_algebra --bin dimensional-census
counts n = 4 to 64 again, compares every retained row in integers, and
tests every set of terms.
