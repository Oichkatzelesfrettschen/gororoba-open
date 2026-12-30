Review record: gororoba_cli_data: leave undated observations out; dimensional-census: test the terms of the closed forms

Subject: the ultrametric table coded a missing release date of a JWST or
HST observation as the year 0. 6755 of the 40000 retained JWST rows have
no release date, all at calibration level -1; no HST row lacks one. The
year 0 set the lower bound of the column, so the dated years fell within
three thousandths of the scaled range and the column split dated from undated
rows.

Other archives, read on 2026-12-30 with curl:
- MAST (Mast.Caom.Filtered): of the 6755 rows, 4409 have an identifier
  that is no longer listed. The others stand at level -1 with no release
  date and no start time.
- ESA (jwst.archive, plane_datarelease and time_bounds_lower): none of
  31090 planes at level -1 has either value; each of the 1756051 planes at
  levels 1 to 4 has both.
- CADC (caom2.Plane): five planes at level -1 were read, and none has
  either value. A count over the collection ran past 100 seconds.
A level of -1 marks a planned observation. No archive read holds a date to
repair the rows, so the loaders leave them out.

Table: data/csv/c071g_multi_dataset_ultrametric.csv is the output of
  multi-dataset-ultrametric --no-gpu --n-triples 100000 --n-permutations 200
on the retained catalogs, and PC-0016, PC-0017 and PC-0020 render it.
                    fraction   null mean   difference
  JWST, year 0      0.296350   0.231676    0.064674
  JWST, dated rows  0.272570   0.264183    0.008387
The bands 0.273 and 0.267, each with 0.01 either side, were written down
before the run. The table it replaces held p = 0.3333 or 1.0000 in each
row, the values that two permutations allow. Claim C-442 cites the table
and stays Refuted: HST metadata, which no radio survey made, also passes.

Closed forms: the draft of the fiber counts said that the chosen terms are
the only sets of their size among fourteen candidates, and listed none.
The test takes all 15 terms n^a k^b with a = 0 to 4 and b = 0 to 2 and
finds one set of four for F(0,0) and one of six for each other class.

Open: catalog_feature_deconfound, cosmology_dimension_ladder and
mast_program_clustering also give an undated observation the year or time
0. Their retained outputs are not rerun here.
