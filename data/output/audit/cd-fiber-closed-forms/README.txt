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
each other form has six, which leaves one row to test it.

Test. The counts at n = 512 and n = 1024 were written down from the forms on
2026-12-30 before a run at either dimension. The exhaustive census gives the
same integers at both. C-531 had recorded the four counts at 512 in
2026-02; the registry held no fiber counts at 1024. No proof is recorded.

If the forms hold for every k, the offsets of the mixed classes from F(0,0)
fall as 1/n: F(0,1) like -15/n and F(1,0) like +7.5/n. At n = 4096 they give
-0.354 and +0.177 percent.

Files: apt_dimensional_census_512_1024.csv holds the two census rows. The
toml and txt files are the specifications applied through gororoba-db.

Check: cargo test -p gororoba_cli_algebra --bin dimensional-census
counts n = 4 to 64 again and compares every retained row in integers.
