# GWTC-3 confident event catalog replay

C-006 compares the archived GWTC-3 confident event CSV with the GWOSC
`jsonfull/GWTC-3-confident/` catalog. The archived CSV has SHA-256
`96b5292325bef325a3df686f21e3103560f625933f63aec684ba8c28ff7bb0eb`.
The replay compares all rows against the two registry holdings, EH-0001 and
EH-0004. Both holdings contain the same row values. The raw CSV digest
matches EH-0004.

The GWOSC response read on December 27, 2026 UTC has SHA-256
`3c210ec19b3a3c4403e3eecd45b52f24136b74638143b5fcb0c0f631a3fc7ae1`.
The comparison matches all 35 event-version identifiers and all 1,470
exported values. It compares decimal values exactly after parsing and
recognizes the empty and null representations used in the exports. The
retained combined catalog EH-0070 also contains the same 35 versions and
agrees on the 41 data fields shared with the CSV after header mapping.
The claim covers this archived catalog and these source comparisons.

Run from the repository root with a saved GWOSC response.

```sh
PYTHON=${PYTHON:-python3}
"$PYTHON" -B data/output/audit/gwtc3-confident-replay/compare_snapshot.py SNAPSHOT
```

The public source is the [GWOSC confident event catalog](https://gwosc.org/eventapi/jsonfull/GWTC-3-confident/).
