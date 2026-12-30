SPDX-License-Identifier: GPL-2.0-or-later

Hydrogen sightlines, T2, acting pass only
2026-12-30 05:24 UTC, 500d25f8ed0bdde5691d5c75edcf3c532e41d96f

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
The PR replay uses a haversine. An independent spherical cosine check
with Python 3.12.16 uses screen flags at unity instead of the ratios.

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

Independent reports and final reconciliation remain pending. The
acting pass alone does not approve a merge.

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
for v in (-42, -74):
    rows = [r for r in data if r['sign'] == '1' and r['dx'] == r['dy'] == '0'
            and int(r['target']) == v and r['screen'] == '1']
    ids = set.intersection(*[{int(r['id']) for r in rows if r['mode'] == m}
                             for m in ('native', 'smooth_HI', 'smooth_cont')])
    for k in (0, 1, -1):
        hits = [s for s in stars if s['LSRK_kms'] != 'NA'
                and abs(float(s['LSRK_kms']) - v) + k * float(s['error_kms']) <= 10]
        print(v, sorted(ids), k, len(hits),
              min((round(sep(peaks[i - 1], s), 3), i, s['name']) for i in ids for s in hits))
