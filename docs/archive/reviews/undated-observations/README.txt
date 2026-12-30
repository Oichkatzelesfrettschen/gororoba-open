Review record: gororoba_cli_data: leave undated observations out; dimensional-census: test the terms of the closed forms

Subject: the ultrametric table coded a missing release date of a JWST or
HST observation as the year 0. 6755 of the 40000 retained JWST rows have
no release date, all at calibration level -1; no HST row lacks one. The
year 0 set the lower bound of the column, so the dated years fell within
three thousandths of the scaled range and the column split dated from undated
rows.

Other archives, read on 2026-12-30 with curl; the replies are not retained:
- MAST (Mast.Caom.Filtered, by obsid): 4409 of the 6755 rows carry an
  identifier that is no longer listed. The others stand at level -1 with
  no release date and no start time.
- ESA (jwst.archive, plane_datarelease and time_bounds_lower): none of
  31090 planes at level -1 has either value; each of the 1756051 planes at
  levels 1 to 4 has both.
- CADC (caom2.Plane): five planes at level -1 were read, and none has
  either value. A count over the collection ran past 100 seconds.
A level of -1 marks a planned observation. No archive read holds a date to
repair the rows, so the loaders leave them out.

Dropping the column in place of the rows would keep 6755 planned
observations, which the calibration level -1 still splits from the rest.

Filters: MAST joins the filters of an observation with a semicolon, and
the loaders counted vertical bars, so the column was one in every row that
names a filter and 0 in 281 planned rows that name none. They now count
both. 23855 of the 33245 dated JWST rows name two filters;
each HST row names one, so that column stays constant there.

Table: data/csv/c071g_multi_dataset_ultrametric.csv is the output of
  multi-dataset-ultrametric --no-gpu --n-triples 100000 --n-permutations 200
on the retained catalogs, and PC-0016, PC-0017 and PC-0020 render it.
                                  fraction   null mean   difference
  JWST, year 0                    0.296350   0.231676    0.064674
  JWST, dated rows                0.272570   0.264183    0.008387
  JWST, dated rows, two filters   0.294380   0.260097    0.034283
Each other row is equal in the second and third runs, which stand in the
history of the table; the output of the first run is not retained. The bands
of the second run, 0.273 and 0.267, and of the third, 0.297 and 0.263, each
with 0.01 either side, were written before the run in a file outside this
repository. The table it replaces held p = 0.3333 or 1.0000 in each row, two
of the three values that two permutations allow. p = 0.0050 is 1/201, the
least value of 200 permutations. Claim C-442 cites the table and stays
Refuted: HST metadata, which no radio survey made, also passes.

What the JWST row measures: the columns are archive metadata. The proposal
number is an identifier, the calibration level takes two values in the dated
rows, and the columns depend on each other (release year against proposal
number r = 0.62, calibration level against filter count 0.39). A shuffle of
each column breaks that dependence. The 33245 dated rows hold 11176 distinct
rows, and two equal rows make any triple isosceles. A reading in NumPy
(40000 triples, 100 permutations) gives 0.2968 against 0.2634 with every
dated row and 0.2509 against 0.2459, p = 0.020, with each distinct row once.
Counting each distinct row once therefore removes most of the difference.
Triples that hold two equal rows are 0.9 percent of all and give about 0.007
of the 0.033; the rest follows the weight that repeats give their neighbors.
A difference of 0.005 stays, and the dependence of the columns can cause it.
The row is no evidence of a hierarchy in the sky. The retained
classification of 2026-03-18
(reports/catalog_feature_null_classification_survey-core_2026-03-18.toml)
gives both missions the class archive_structure_null.

Closed forms: docs/archive/reviews/fiber-closed-forms/README.txt said that
the chosen terms are the only sets of their size among fourteen
candidates, and listed none.
The test takes all 15 terms n^a k^b with a = 0 to 4 and b = 0 to 2 and
finds one set of four for F(0,0) and one of six for each other class.

Inputs, held outside git (sha256):
  jwst_public_observations.csv
  c496966e0b143f6b4bba33a230e32a16a4c4b6ce5dc6b31fdef21a04e640f934
  hst_public_observations.csv
  a004ce59d99e32a28cac257e750010da9f36eef7ba81ac4ffb094df8b16c1290

Open: catalog_feature_deconfound, cosmology_dimension_ladder,
mast_program_clustering and the catalog-cube loader of
multi_dataset_ultrametric also give an undated observation the year or time
0. data_core::pipe_count, which catalog_feature_cube calls,
cosmology_dimension_ladder and mast_program_clustering count filters by the
bar alone, so the classification of 2026-03-18 rests on a constant filter
column. cosmology_dimension_ladder also reads NaN as a date. Their retained
outputs are not rerun here. E-002 in registry/experiments.toml describes an
earlier run over nine catalogs.

Reviewers: agy (Gemini Neon) and opencode (DeepSeek v4.1 Flash) on
d0107d25d, vibe (Mistral 5 Flash) on 00f2577bf. The first two asked for the
date forms, the strict test, the metadata columns and the third p-value; agy
found the filter separator and the repeated rows. agy also read the repeated
rows as the whole difference, p = 0.83; the reading above, with the filters
counted, leaves 0.005 of 0.034. vibe repeated the reading of distinct rows
(0.2497 against 0.2449), split the difference as stated above, and found the
281 rows without a filter.
