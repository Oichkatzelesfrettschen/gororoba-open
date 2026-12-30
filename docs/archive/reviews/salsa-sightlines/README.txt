SPDX-License-Identifier: GPL-2.0-or-later

Hydrogen sightlines, T2, acting pass and three independent passes
Acting pass: 2026-12-30 05:24 UTC, 500d25f8ed0bdde5691d5c75edcf3c532e41d96f

Brief
Check reports/cgps_absorption/study.toml [sightlines] against its inputs.
Try to falsify the three-map intersection, tracer selection and angular
minima. Test whether velocity uncertainty changes the ranking. Identify
any independently located pair that constrains the same absorbing gas.
Cite a row or calculation for each finding. The replay stands at the
end of this file.

Provenance
The Brage comparison (e1fd22cf1), epoch tests (4a1eabcc6), calibration
(01c4c19e6) and continuum controls (19092625b) are prior measurements.
The comparison joins their retained products without new observations.
The three tables.sha256 manifests and sensitivity.sha256 pass.
Two calculations agree. One uses a haversine and the ratios. The other
uses the spherical cosine and the screen flags at unity; it ran under
Python 3.12.16 and stands at the end of this file.

Acting findings before independent reading
F1. Refuted the hypothesis of disjoint peak sets. The intersections
are {2,3,5,7,11} and {1,3}. Peak 3 is shared. It has no wise_overlap.csv
row. Neither its two decrements
nor the velocity-derived S201 distance supplies a foreground bracket.

F2. Boundary. Hunt and Reffert J/A+A/673/A114/clusters gives RV as a
heliocentric mean, e_RV as its standard error, and n_RV as the star
count. Use the converted LSRK_kms from reports/salsa_calibration/stars.csv.
For the same unity sets require abs(LSRK_kms - target) + k * error_kms
<= 10 km/s, dropping missing values. Minimize angle for each k.
At -42, k=0 gives six clusters and peak 3 to Czernik 14 at 0.493 deg.
Full containment (k=1) gives three and peak 11 to Berkeley 66 at
1.587 deg. Overlap (k=-1) gives twelve and peak 7 to CWNU 489 at
0.297 deg. At -74 the first two tests give one and peak 3 to UBC 1241
at 4.063 deg. Overlap gives two and peak 3 to HSC 1122, a moving group
(type m in stars.csv), at 2.621 deg.
The ranking depends on the cut. These are sensitivity tests on means,
without a model for intrinsic motion or a confidence bound on the gas.

F3. Boundary. Foster and Brunt J/AJ/150/147/table2 vHI is a systemic
region velocity. Reid et al. J/ApJ/885/131/table1 lists a parallax,
LSR velocity and arm designator for each tracer. The retained four
rows omit parallax and velocity uncertainties. The 27 and 30 km/s
opposite-arm offsets test only those nominal velocities. The cut
cannot independently assign an arm or exclude an intervening layer.

Independent readers and dispositions
First pass, Gemini Helium medium on 5b7991e1b, verdict proceed.
1. Masers take no footprint cut. Fixed in 38ee9ba63.
2. HSC 1122 is a moving group. Fixed in 38ee9ba63.
3. The replay stands in the pull request alone. Fixed in 38ee9ba63.
4. The error of Czernik 14 is a standard error. Fixed in 38ee9ba63.
5. "6 of 74" names no filter. Refuted. The count takes the displaced
   positions at least 0.2 deg from another source, and all three readers
   of the second pass recomputed 6 and 5 of 74.
Second pass, Iceman and Iceman contributor (fix first) and Mistral 5
Flash (proceed) on 38ee9ba63.
6. All three: the provenance names a haversine, the replay uses the
   cosine. Fixed in 6b84a9d6c. The provenance says which calculation stands here.
7. Both Iceman readers: "that alignment" mixes S201 and SAI 24. Fixed in 6b84a9d6c.
   The text names both objects and their distances.
8. Iceman contributor: the replay omits the three-degree cut.
   Boundary. Each star row lies within 2.99 deg, so the cut is idle.
9. Mistral: the catalog page behind "standard error" was not opened by
   that reader. Boundary. The source is named in the calibration study.
10. Iceman: absorption toward peak 3 could part the -74 km/s gas.
   Boundary. That needs new data.

Last local seat, DeepSeek V4.1 Flash (high) on 6b84a9d6c, fix first. It
stands in for the Advisor, which timed out three times. It let all 13
rows above stand.
11. The three VizieR links loop at the mirror they name. Fixed. They
    point at the catalog pages of the CDS.
12. Two dispositions lack a commit, and the title is stale. Fixed.
13. The replay asserts nothing. Fixed. It asserts the six lines of F2.
14. Under full containment the nearest cluster is Berkeley 66, which
    the study leaves out. Fixed. The study names it.

Replay of F2 from the repository root, Python 3.11 or newer
from csv import DictReader
from math import acos, cos, degrees, radians, sin
def read(p): return list(DictReader(open('reports/' + p + '.csv')))
stars = read('salsa_calibration/stars')
peaks = read('cgps_absorption/sources')
data = read('cgps_absorption/sensitivity')
def sep(p, s):
    l, b, L, B = [radians(float(z)) for z in (p['l'], p['b'], s['l'], s['b'])]
    return degrees(acos(cos(l - L) * cos(b) * cos(B) + sin(b) * sin(B)))
want = {(-42, 0): (6, 3, 'Czernik_14', 0.493), (-42, 1): (3, 11, 'Berkeley_66', 1.587),
        (-42, -1): (12, 7, 'CWNU_489', 0.297), (-74, 0): (1, 3, 'UBC_1241', 4.063),
        (-74, 1): (1, 3, 'UBC_1241', 4.063), (-74, -1): (2, 3, 'HSC_1122', 2.621)}
for v in (-42, -74):
    rows = [r for r in data if r['sign'] == '1' and r['dx'] == r['dy'] == '0'
            and int(r['target']) == v and r['screen'] == '1']
    ids = set.intersection(*[{int(r['id']) for r in rows if r['mode'] == m}
                             for m in ('native', 'smooth_HI', 'smooth_cont')])
    for k in (0, 1, -1):
        hits = [s for s in stars if s['LSRK_kms'] != 'NA'
                and abs(float(s['LSRK_kms']) - v) + k * float(s['error_kms']) <= 10]
        near, i, name = min((round(sep(peaks[i - 1], s), 3), i, s['name'])
                            for i in ids for s in hits)
        assert (len(hits), i, name, near) == want[v, k], (v, k, len(hits), i, name, near)
        print(v, sorted(ids), k, len(hits), near, i, name)
