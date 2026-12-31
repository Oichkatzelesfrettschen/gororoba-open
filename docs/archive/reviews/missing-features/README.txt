Results: missing catalog features leave the row out

Base is 338a8386c. All runs use the local tables, the seed and the settings of the program defaults: 100000 triples and
200 permutations, or 10000000 and 1000 for the exploration. "Difference" is the ultrametric fraction less the mean of its shuffled control.

First run, code of 0f36c2310, prediction PREDICTION.txt (fd1f59fb8)

1. Met. mast-program-clustering gives 2411 clusters (3018 before) and reports 6755 undated observations.
2. Met. JWST keeps 33245 of 40000 rows, HST 4000 of 4000; Gaia leaves 519 out. Not predicted: CHIME leaves 518 of
   5045 out (a missing width or scattering value) and SDSS 3.
3. Refuted. In the raw cube the JWST difference falls from 0.1043 to 0.0785, which is 75 percent of the baseline and
   not less than half. HST keeps each digit; DESI has 7 rows and no table entry. The two runs draw other subsamples of
   5000, and the noise of that draw was not measured.
4. Met. The HST and DESI reports of the nuisance fit keep each digit, and the release year (channel f0) of JWST keeps
   R2 = 1.0. The filter count (f1) moves from 0.048 to 0.603, since a semicolon separates filters now.
5. Met. With each distinct row once the JWST difference is 0.0036 (0.0343 with every dated row): PASS becomes FAIL.
   HST keeps 2194 distinct rows and its PASS (0.041).
6. Met. Each class of the null classification is the same.

Second run, code of 4b120dec0, prediction PREDICTION-2.txt (7c19d7089). The files beside this one hold it.

1. Met. 173 gravitational-wave events (176 before); FAIL as before.
2. Met. 33245 JWST rows, filter count R2 0.577, raw-cube difference 0.0778.
3. Met. The HST and DESI reports keep each digit.
4. Met. The same classes and 2411 clusters.
5. Met. 700 tests, and 688 verdicts equal the first run (5 changes in JWST, 5 in GWOSC, 2 in Hipparcos); 294 are
   significant after 290. Of the 472 tests of the table of 2026-02-07, 452 keep their verdict.

Not predicted: reading "N/A" as no filter moves the JWST difference of the catalog table from 0.0343 to 0.0184, and with
distinct rows from 0.0036 to -0.0012. The count was 1 or 2 in each dated row. 300 of 33245 rows now hold 0, the scaled
column runs from 0 to 2, and the step between one filter and two weighs half as much for every row. In that table of six
attributes the size of the JWST difference depends on the coding of one column, and its PASS on repeated rows.
The exploration limits this to the six-attribute test. Of its 57 JWST subsets 26 leave the filter count out; their values
are the same in both runs, and 25 of them are significant. Right ascension with declination has the largest difference,
0.1021. The exploration counts repeated rows, so how much of that difference repeated pointings make is open.
Distinct rows do not remove the difference of the raw cube (0.0806). Hypothesis, not tested: its program and instrument
codes, which rise with the date, carry it.

Third run, code of 74d617e71, prediction PREDICTION-3.txt (85c76db8f)

1. Met. 204082 of 563683 merger rows and 289516 of 380111 morphology rows are left out.
2. Refuted. Six of the seven other datasets keep each digit; the nine rows of euclid_q1_physical change. e79537d4e, which
   lies between the base of the prediction and this run, leaves out a point without a coordinate, and 33 of
   383308 physical rows are such points. The prediction overlooked that commit.
3. Met. The catalog table keeps each digit, with every row and with distinct rows alone.
4. Leaving points out changes which 2048 points the program samples, so the values below hold both effects. The
   fraction of the merger rows at dimension 4 falls from 0.0705 to 0.0381, and its shuffled control from 0.0718 to
   0.0359. The one p value below 0.05 among the 27 rows of the three changed datasets, mergers at dimension 32, is
   above it now.

The base version of cosmology-dimension-ladder stops at row 1486 of the lens catalog, whose flux is empty.

Fill values. A first version compared the fill values -99 and -999 as numbers. v1_pls_1977_1980.csv holds a velocity
component of -99.00 in 13 rows, and 604.60, -99.00 and -7.70 have the magnitude 612.70 that the row states, so the
comparison stays textual.

Limit. data/csv/c071g_multi_dataset_ultrametric.csv, data/csv/c071g_exploration.csv and the reports of 2026-03-18 under
reports/ keep their bytes; for GWOSC and JWST catalogs.csv and exploration.csv replace them.

Files. cube_* and catalogs* are tables of multi-dataset-ultrametric, exploration.csv its --explore table, ladder.* the
output of cosmology-dimension-ladder, and each other .toml file the report of the program it names. cube_raw_base.csv is
of the base, ladder.* and mast_program_clustering.toml are of the third run, and the others of the second.

Readers: agy (Gemini) on 3fbecf56e and e79537d4e, Iceman on 3fbecf56e, DeepSeek on 4b120dec0, the Advisor on e79537d4e;
a further reader (Mistral) ran out of time twice and gave no answer. Repaired after them: program codes ranked among all
rows, a missing spin read as 0, "N/A" as a filter, a malformed second read as 0, uncounted rows in each loader, -0 and 0
as different rows, a missing second mass, text such as NaN and inf, a non-finite coordinate of the ladder read as the column mean, null Euclid
fractions read as 0, the merger class -99 read as a class, and the silent reduction to distinct rows.

Kept, with the reason:
- A row that lacks one feature still enters the fit of the features it holds: each fit reads its own feature and the
  nuisance terms alone. The report counts the rows without nuisance terms, not the rows each single fit leaves out.
- An undated row that alone holds a nuisance field stops the nuisance fit with an error; no local table has such a row.
- An empty instrument or calibration field is encoded as -1, and an empty lens grade as the middle grade. No dated row of
  the local tables has an empty one, and the lens table holds the grades A, B and C alone.
- The derived reader of CatalogFeatureCube refuses the null that JSON holds for NaN; the programs here use
  parse_catalog_feature_cube_json, which reads it. The --json output of multi-dataset-ultrametric can print a bare NaN.
- The counts of rows left out go to the standard error stream of multi-dataset-ultrametric and not into its table; a blank
  line of the GWOSC or Fermi file counts as a record.
- The Euclid readers of cosmology_core skip a row without a position and do not count it.
- --max-rows-per-dataset drops rows on request, and the raw features stand in where a file holds no residuals.
- parse_gwtc3_csv of data_core writes 0 for an absent field, which its caller here rejects.
- The release-time test moved with its function and passed before this change. The clustering test and the
  nuisance-fit test were run against the old code and fail there: two clusters for one, and shifted residuals. That the
  other new tests fail there is a reader's comparison of the sources, not a run.
- PREDICTION.txt has two weak items that stay as written: DESI has too few rows for the table it names, and the release
  year is one of its own regressors, so its R2 near 1 holds with any coding.
