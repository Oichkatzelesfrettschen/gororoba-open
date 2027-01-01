Claims of status Verified whose cited tests stood in no crate

Method. For each claim: git log -S on the test name, then the test that holds the statement now, then an exact count
where the statement is finite. The .toml files beside this one are the specifications that gororoba-db applied.

Cause. Commit 79eb882cf split cayley_dickson.rs of cd_kernel and kept 10 of its 92 tests. product_tests.rs restores
those on products, sign tables and associators; signature_census.rs replaces those on signatures by exact counts.

Statements the counts refute. Each keeps its text under the status Refuted, and a successor states the count:

  C-551  more +1 signs do not give more zero divisors at dimension 4: 0, 16, 16, 16
  C-556  nor at dimension 16: 336, 688, seven times 976 and seven times 1072, ordered by the last sign
  C-560  50 to 57 percent of the pairs of Clifford blades commute, not 80 to 90 percent;
  C-561  clifford_basis_product dropped the blade when its factors shared a generator
  C-583  the mean associator norm between octonion subalgebras is 1 only for pairs with the standard octonions
  C-120  at dimension 32 the 84 planes inside a half have kernels of dimension 8 = dim/4, and the 210 across the halves
         have 4 (84 planes) or 12 (126)
  C-720  the energy between gold plates at 100 nm is not 1e-4 to 1e-2 J/m^2: ideal mirrors reach 4.3e-7 J/m^2. The
         function it names has a wrong reflection root and measure; the successor names casimir_lifshitz_energy

Statements narrowed in place to what a test holds: C-109, C-546 to C-550, C-553, C-554, C-563, C-564, C-591, C-613,
C-615, C-868, C-875, C-876, C-1242, C-1243, C-1341. C-555 is widened to all 16 signatures.

C-1341. An independent count in integer arithmetic (dimensions 16, 32, 64, 128) finds 42, 210, 930 and 3906 cross
planes, each of which divides zero with both of its diagonals. For planes with both indices in one half it finds 0, 84,
588 and 3036 more, so 1/2 is the ratio of the cross planes alone.

C-875. The slices are flat, so the whole residual is numerical error. The claim no longer states its size; the test bounds
it by 0.03/r^2, a value read from the run (2 to 5 percent of K^2), and holds the extrinsic terms to 1e-8 of K^2.

Status Verified to Provisional:

  C-406   names two Python tests that no commit holds; no crate computes a TSCP or box-kite sky mapping
  C-1315  names a test that no commit holds; the tests of x87_jacobi.rs measure no null-space precision
  C-1516  its function and test were removed by commit 07befa79b, so no code holds the measured difference
  C-1529  its test counts index classes, prints a conclusion and asserts nothing

The 25 Verified claims whose Python tests left the repository

Thirteen name a test that existed and say no more than it holds: C-030, C-031, C-039, C-043, C-087, C-090, C-128, C-130,
C-135, C-411, C-425, C-432 and C-433. Seven rest on a test added for them: C-097, C-102, C-123, C-129, C-132, C-403 and
C-429. C-027 names a proof alone; the zero and the critical mass follow from it by substitution. C-032, C-034 and C-103 are Provisional: no code of the repository reaches their
statement. C-108 is Refuted: the ratio of the mean squares is D(D-8) / (2(D+2)(D+6)), below 1/2 at every dimension, and
C-122 states it.

C-429 and C-432. The impact parameter xi of kerr.rs had the opposite sign. The radial potential of the photon then had
no double root at the orbit, and the curve of shadow_boundary was the mirror image of the ray-traced shadow. An earlier
test asserted the mirrored side. Off the equator two more defects showed. The polar
potential took a^2 (1 - E^2), the form of a massive particle, where a photon needs -a^2 E^2. And the radial equation of
the ray tracer cancelled at large r: a ray from r = 500 turned at r = 1.93 although its radial potential is positive down
to the horizon. The potential is a polynomial in 1/r, and its derivative drives the ray now. The polar motion has
the same form in cos(theta), which removes the singularity that stopped rays close to the axis. At spin 0.9 and 45 degrees
the curve and the rays then agree on each pixel of a 41 by 41 grid that is farther than 0.1 M from the curve, and C-432
states it. C-429 stays limited to the equator.

The 11 Provisional claims that cited a lost test

C-1244 and C-1532 name the test that holds the statement; the names they cited stood in no Rust file. C-024, C-056, C-066
and C-067 are narrowed to the part that a test holds. C-404 and C-405 name the nearest test, which holds one instance and
not the claim. C-407 has no test; it names the ledger of trial factors, which counts the box-kite embeddings and defers the
smoothing scale and the catalog cuts. These nine stay Provisional. C-050 and C-065 become Closed/Source-Insufficient: the
record that is left holds their number and no evidence.

registry/cited_tests_missing.tsv keeps the names that Refuted, Superseded and Closed claims cite. These claims keep the text
they were judged by, so the names stay as record.

The Casimir claims C-721 and C-1837

casimir_energy_density, casimir_force_density and casimir_eta took s = sqrt(eps p^2 + eps - 1), the measure p^2 dp, a
prefactor without a factor 2 pi, and a regularized term at 1e6 rad/s for the zero frequency.
No program called them, only tests of their own file. They are removed, and their tests call the Lifshitz functions.
lifshitz_integrand_te, which nothing called, let an evanescent wave oscillate; it is removed too.

eta = E / E_ideal for gold_drude_lorentz at 300 K; "apart" is an adaptive quadrature written apart from the crate:

  d in nm    removed   casimir_lifshitz_eta   apart
      50       0.957                0.34759   0.34759
     100       1.487                0.49670   0.49670
     500       5.807                0.73703   0.73703
    1000      11.301                0.72432   0.72432
   10000     111.663                2.28558   2.28558

Published values for gold at T = 0. Lambrecht and Reynaud, Eur. Phys. J. D 8, 309 (2000): eta_E 0.55, 0.85 and 0.97 at 0.1,
0.5 and 3 um; the Drude term alone (9.0 eV, 35 meV) gives 0.517, 0.834 and 0.958. Their later table, Pirozhenko, Lambrecht and
Svetovoy, New J. Phys. 8, 238 (2006), table 2, lists the force by Drude parameters: 0.85, 0.88, 0.87, 0.84 and 0.88 at 1 um,
where the quadrature at T = 0 gives 0.847, 0.876, 0.873, 0.845 and 0.878, and the function at 5 K 0.001 less. At 0.1 um the Drude term alone lies 0.03 to 0.05 below the
table, which holds the interband part.

A tolerance of 0.015 set before the run failed on the energy of 2000 at 0.5 um by 0.0015 (0.8335 for 0.85). The table of 2006, taken after that
with its own prediction, holds 0.79 for the force there where the one of 2000 holds 0.81; the quadrature gives 0.791.

casimir_lifshitz_energy_tabulated, and casimir_pfa_tabulated with it, held a second copy of the sum with the same missing
factor 2 pi. Only tests called them, with a bound of 0.01 J/m^2 where the energy is 2e-7. Both functions share one sum now.
C-756 states the sign of that energy and a ratio of two of them, which the factor leaves. C-749 named a bound of 1 percent of
the ideal energy that no test held; it states the value now.

C-438, ultrametric hierarchy of repeating fast radio bursts

analyze_temporal_cascade shuffled the burst times and sorted them again, so each of its 200 null draws held the data, seen
through one other sample of triples. The former table of frb-cascades holds two p-values alone: 1/201 for 15 sources and 1
for 25. Its input had two more faults. CHIME lists the sub-bursts of an event as rows that share one fluence, and each row
counted as a burst: 1170 rows are 875 events. And 120 rows without a fluence counted as 1.0.

The null permutes the fluences against the waiting times now, with the sample of triples held fixed. frb-cascades keeps the
earliest sub-burst of each event and gives no point to a burst without a fluence. Prediction, written before the run: at most
3 sources below 0.05. Chance gives at most 1.7 of 34, less where a source has few points.

  rows                          sources   p < 0.05
  one per event                      34          1   (FRB20220912A, 0.040)
  sub-bursts kept                    39          3   (a 40th has one fluence and no p-value)

So no link between fluence and waiting time shows. That does not refute C-438: a hierarchy of the waiting times by themselves
is the same in the data and in each draw, and the order of the bursts does not enter. Two readers of this change pointed that
out. The evidence of the claim is gone and no decisive test has replaced it, so C-438 is Provisional. A test that decides it
needs a null for the sequence of times, such as a renewal process with the same waiting times.

C-438-permuted-fluence.csv holds the first row and C-438-sub-bursts-kept.csv the second (--keep-sub-bursts). The catalog is
data/output/audit/frb-inversion-null-sensitivity/historical/inputs/chime_frb_cat2.csv.gz; its content has the sha256
5108ada779d279a2547d9f9e73ae25bfdd40d8496d6ba7255ec29c6629057a48.

The tests ask that 2 to 20 of 200 synthetic sources without a link fall below 0.05 and more than 150 between 0.05 and 0.95,
and that 20 of 20 with two planted clusters fall below 0.05. A first form of the second test planted fluences that follow the
waiting time on a line; those lower the fraction, and the p-value reads the upper side alone. Serial correlation in both
series makes the p-value too small.

C-846, the exponent of the path length from v2

The CMS tables of v2 (HEPData, INSPIRE ins1511868) list points: pT, v2, stat +, stat -, sys +, sys -. parse_v2_csv
looked for bin edges in the header, found none and fell back to a layout by position. It read v2 as the upper edge of
the bin, the statistical error as v2, and its negative as the error. At 1.1 GeV and 10 to 20 percent that is 0.0001 for
0.0945. The columns are found by name now, and a table without them is an error.

beta of v2 / e = (beta / 2) d ln R_AA / d ln pT from arleo-falmagne-scaling, optical eccentricity, through the origin:

  pT above   former             corrected          chi2/ndf
  5 GeV      0.021 +- 0.006    -0.481 +- 0.004     7085
  6 GeV                         0.796 +- 0.005
  8 GeV                         0.694 +- 0.004
  10 GeV                        0.607 +- 0.005       44

The former value is the evidence that refuted C-846. Prediction, written before the corrected run: beta between 0.3 and
2. It failed at 5 GeV. R_AA has its minimum near 6 to 7 GeV, so the slope at 5.5 GeV is negative in each of the six
classes used while v2 is positive, and the fit weights by the statistical error of v2 alone, which is smallest there.
Both are needed: the same 30 points give 0.268 without weights and 0.273 with the systematic error included. The other
cuts show the size of the effect and choose no cut. An independent Python fit of the same tables gives -0.4813 too.

The corrected values do not decide the claim either. No cut gives the 0.94 +- 0.04 of the source (the error is of the
fit alone; the claim states 0.15). Arleo and Falmagne (arXiv:2411.13258, arXiv:2212.01324) fit R_AA of CMS, use pT above
about 10 GeV, leave the class 0-5 percent out and average the eccentricity over directional paths. The program takes
differences between coarse ALICE bins, pairs the class 10-20 percent with 10-15, keeps 0-5 percent and uses spatial
moments. C-846 is Provisional.

C-936 compares beta with the one from the densities: z was 27.9, and is 74.6 above 5 GeV and 14.6 above 10. It stays
Refuted. C-937 asks that two tables of eccentricity give beta within 0.2: the difference was 0.016, and is 0.37 above 5
GeV and 0.47 above 10. One of the tables has no source, so its status stays; the limit is not met.

data/output/audit/2026-08-06/claim-falsification-fleet-i-qgp.toml records 0.021 and puts the low exponents down to the
power-law form of R_AA. It lists the pairing of classes, the errors of the fit and the class 0-5 percent as well. It
stays as written. The fit that gives 0.021 takes no power law, and the wrong column is the cause of that value; the
points it lists hold for the corrected values too.

C-846, second run: matched classes

arleo-falmagne-scaling v2-matched takes R_AA and v2 from CMS at 5.02 TeV. The R_AA classes 10-30 and 30-50 percent each
hold two v2 classes, averaged with the number of collisions as weight, as the source does; 0-5 percent is left out. The
slope comes from a polynomial in ln pT fitted to ln R_AA, the eccentricity from directional optical paths, and the fit
through the origin holds the errors of both variables, with the systematic errors of v2 in quadrature.

  pT above   degree   beta              chi2/ndf
  8 GeV      2        1.473 +- 0.020    97.4 / 29
  10 GeV     2        1.358 +- 0.027    47.8 / 26
  10 GeV     3        1.362 +- 0.029    81.8 / 26
  15 GeV     2        1.167 +- 0.043    12.6 / 20

Prediction, written before the run: beta between 0.6 and 1.3 at 10 GeV and a change below 0.3 between 8 and 15 GeV. Both
failed. The relation holds to first order at large pT, and the fit at 10 GeV is poor. Above 15 GeV, where the source
draws its v2 points, the fit is good; moving all v2 by their systematic errors there gives 1.02 to 1.32, so 0.94 lies
about 1.5 errors away. The nine slopes of a class come from one curve, with the
statistical errors of R_AA alone, and the fit takes them as independent, so its errors are too small. The run has one energy
and no class 50-60 percent; the source also fits 2.76 TeV. C-846 stays
Provisional. C-846-v2-matched.csv holds the 27 points above 10 GeV.

C-438, second test: the order of the gaps

On a line the merge heights of single linkage are the gaps between neighbors. A random order of the same gaps therefore
reads the order alone (gap_order_test, 999 orders). Renewal gaps hold the level. A binary cascade of gap scales is seen,
and one change of the burst rate is seen at least as often, so a small p-value would not name a hierarchy. Prediction,
written before the run: 0 to 4 sources at or below 0.05, 6 or more as the falsifier.

Observed: 3 of 34 (chance: 1.7). The smallest is 0.003 for FRB20220912A, 373 bursts, about 0.10 after a correction for 34
sources. No order beyond chance shows. Most sources have under 20 bursts. With 17 bursts the test
sees 17 of 100 simulated cascades, so the short sources exclude little. C-438 stays Provisional. C-438-gap-order.csv holds the sources.

C-437, the CHIME rows

The sweep took each row of the CHIME catalog as an object. 5045 rows are 4539 events of 3641 sources, and the bursts of a
repeater share their position. Equal points make every triple they enter isosceles, and the shuffle of the columns
separates them. The sweep also leaves out rows without a position or a positive dispersion measure, so its tables hold 5008,
4509, 3615 and 3614 rows. Fraction minus null:

  attributes        all rows   one per event   one per source (first)   one per source (last)
  log DM, l         0.0206     0.0162          -0.0004                   0.0003
  log DM, b         0.0160     0.0122          -0.0001                   0.0001
  l, b              0.0172     0.0136           0.0007                   0.0011
  log DM, l, b      0.0193     0.0140          -0.0004                  -0.0013

The first column is the retained run (10 million triples, 1000 shuffles), the others have 1 million and 199. The column
"first" was exploratory; the prediction for "last", each within 0.002 and no adjusted p below 0.01, was written before it
and held. The position alone keeps an excess of 0.001 (adjusted p 0.02) there. So the CHIME rows of
data/csv/c071g_exploration_gpu_10M_1000perm.csv come from repeated sources. The sweep keeps one row for each source now. A random
choice of 3615 of the 4509 events keeps the excess (0.012 to 0.017), so the smaller number of rows is not the cause.

C-437 goes from Verified to Provisional. CHIME held its largest excess. The rows of the other catalogs were not tested for
repeated objects, and the 1701 rows of Pantheon+ name 1543 supernovae. The shuffle of the columns also rejects any dependence
between two attributes, such as pulsars that crowd to the Galactic plane, and that is not a hierarchy by itself.
C-437-chime-one-row-per-source.csv holds the last three columns. The column "first" is
the output of the sweep as it stands now; the other two were made with separate samples of triples (below).

The data and the nulls of the CPU tests drew separate samples of triples, and all nulls shared theirs. Under the null that
rotates the points every null equals the data, and the test then rejected 92 of 200 random sets at 0.05. Both use one sample
now (test_an_isometry_as_null_never_rejects). The GPU test behind the retained sweep draws a new sample for the data and for
each shuffle. The draws then stay exchangeable when the rows are independent, so its p-values keep their level.

C-437 and C-440 against nulls that keep the other structure of the data
=======================================================================

C-437, every catalog

Shuffled columns are independent, so a test against them rejects any dependence. Two more nulls keep part of it, and
every column keeps its own values in each (stats_core, ultrametric/copula.rs). The copula draws normal scores with the
correlations of the data. It rejects y = |x| + noise, which has no hierarchy. The blur adds normal noise of a quarter of
the reference bandwidth to the scores of the data: structure wider than the noise stays in the null, and narrower
structure is lost. So the blur rejects narrow groups, and thin smooth curves too, and it seldom sees a hierarchy whose
groups overlap.

Names repeat in Pantheon+ (1701 rows, 1543 supernovae) and in CHIME, as above; each object gives one row now.

Prediction, written before the run: an excess over shuffled columns in Hipparcos, Gaia and ATNF, one over the copula in
Hipparcos or ATNF, and none of 0.002 or more over the blur in Hipparcos or Gaia. The rule called C-437 refuted when no
catalog has a significant excess of 0.002 over the blur. Run: multi-dataset-ultrametric --dependence-nulls --no-gpu
--n-triples 1000000 --n-permutations 199, 192 subsets. C-437-three-nulls.csv holds all of them.

  largest excess of a subset  shuffled   copula    blur      standard deviation under the blur
  Hipparcos, 113710 stars   0.0053     0.0053    0.0010    0.0003
  Gaia, 49481 stars         0.0043     0.0042    0.0008    0.0003
  ATNF, 4233 pulsars        0.0098     0.0099    0.0007    0.0005
  GWOSC, 173 events         0.0131     0.0137    0.0024    0.0015
  Pantheon+, 1470           0.0016     0.0016    0.0005    0.0003
  SDSS, 49997 quasars       0.0011     0.0035    0.0004    0.0003
  Fermi, 4221 bursts        0.0005     0.0032    0.0009    0.0003
  CHIME, 3615 sources       0.0008     0.0009    0.0008    0.0004
  McGill, 25 magnetars      0.0206     0.0301    0.0175    0.0112

Of 192 subsets 15 reach the smallest p-value of 199 draws, 0.005, over shuffled columns, 32 over the copula and none
over the blur. Over the blur 12 have p at or below 0.05, where chance gives 10; the smallest is 0.010, and the smallest
adjusted one 0.64. One strong subset among 192 cannot reach an adjusted 0.05 with 199 draws, so the excess counts too:
0.002 or more over the blur stands in catalogs of 25 and 173 objects alone, with p above 0.05.

The condition of the rule is met, and the rule is wrong: it takes the blur for a null of smooth dependence. A second
rule, written before its run, asks whether a hierarchy can have an excess of 0.004 over shuffled columns and less than
0.002 over the blur. Each of 90 cases averages three random trees of 3 to 8 levels with 2 or 3 branches in 2 or 3
columns. Each level steps by 0.3, 0.5 or 0.7 of the level above, and the tree is filled to 4000 or 50000 points. 18
cases are hidden in this way, among them 8 of the 9 whose excess over shuffled columns is 0.004 to 0.011, as in
Hipparcos, Gaia and ATNF (C-437-blur-trees.csv, written by the example blur_trees of gororoba_cli_data; a first version
outside the repository gave 15 and 7 of 8). Most of them have the ratio 0.7, where the groups overlap. So the run
excludes narrow nested groups in the large catalogs and no hierarchy of overlapping groups. C-437 stays Provisional: the
excess over shuffled columns is there, and neither null tells such a hierarchy from a smooth dependence.

A program in Python outside this repository, with its own loaders and random numbers, repeats Hipparcos, Gaia, ATNF and
Pantheon+ (129 subsets, 40 draws, the observed fraction from ten samples of triples; C-437-python-recomputation.csv).
Its excesses differ by 0.0004 in the root mean square and 0.0012 at most, which is the error of a sample of triples, and
its largest over the blur is 0.0004.

C-440, bursts and mergers in comoving space

The null of cosmic_dendrogram renames the points, which changes neither statistic, so its p-value of 0.91
(data/csv/c071f_cosmic_dendrogram.csv) tested nothing. Its sample took every k-th object of the joined list, and it drew
declinations uniform in angle. The successor cosmic-dendrogram-checked-inputs permutes the distances among the
directions of each catalog, draws directions uniform on the sphere, samples each catalog by its share, and gives one row
to each source. Its test finds six groups of 20 objects by the fraction in at least 30 of 40 trials, and rejects objects
without groups in 7 of 40 at most.

Prediction, written before the run: both p-values above 0.05, and at least one at or below it when every burst row is
kept.

  999 permutations                     cophenetic correlation      ultrametric fraction
  3609 bursts, 35 mergers, by source   0.705 (null 0.730) p 0.99   0.1453 (null 0.1449) p 0.40
  4965 burst rows, 35 mergers          0.739 (null 0.731) p 0.24   0.1788 (null 0.1669) p 0.001

The second run draws 5000 of 5031 objects. Both parts held (C-440-permuted-distances.csv, C-440-every-burst.csv). C-440
stays Refuted, now on a test that can reject. The mergers have no measured position in this table, so the run says
little about them.
