GWTC-3 confident event catalog replay

C-006 compares the archived GWTC-3 confident event CSV with the GWOSC
`jsonfull/GWTC-3-confident/` catalog. The archived CSV has SHA-256
`96b5292325bef325a3df686f21e3103560f625933f63aec684ba8c28ff7bb0eb`.
The replay compares all rows against the two registry holdings, EH-0001 and
EH-0004. Both holdings contain the same row values. The raw CSV digest
matches EH-0004. The live CSV endpoint used by the Rust catalog loader
(https://gwosc.org/eventapi/csv/GWTC-3-confident/) returned the EH-0001
digest, 6e154917fa65b4f0c41e5bc57123aa1e8fa09a3ff027bd7f0c00a7ca82f7766b.
The live and archived CSV files have identical parsed headers and rows.

The GWOSC response read on December 27, 2026 UTC has SHA-256
`3c210ec19b3a3c4403e3eecd45b52f24136b74638143b5fcb0c0f631a3fc7ae1`.
The comparison matches all 35 event-version identifiers and all 1,470
exported values. It compares decimal values exactly after parsing and
matches an empty CSV cell to a JSON null. The JSON also carries unit
metadata and strain links that the CSV does not export. A separate
comparison of EH-0070 matches the 35 identifiers and 40 additional
columns after header mapping. The combined catalog uses different DOI
and detail URL values. The historical CSV at commit 983f816a2 matches the archived bytes.
Replacing its 36 LF line endings with CRLF gives the EH-0001 bytes.

Run the archived evidence command from the repository root. The compressed
snapshot preserves the exact response bytes after decompression.

  PYTHON=${PYTHON:-python3}
  "$PYTHON" -B data/output/audit/gwtc3-confident-replay/compare_snapshot.py.txt \
    data/output/audit/gwtc3-confident-replay/gwosc-jsonfull.json.gz \
    --expect-snapshot-sha256 3c210ec19b3a3c4403e3eecd45b52f24136b74638143b5fcb0c0f631a3fc7ae1

Public source: https://gwosc.org/eventapi/jsonfull/GWTC-3-confident/

Source credit: Gravitational Wave Open Science Center (GWOSC), GWTC-3 confident catalog.
Released data license: https://creativecommons.org/licenses/by/4.0/
License notice: https://gwosc.org/data/

During the December 27, 2026 UTC retrieval, GWOSC returns HTTP 200. The
https-retrieval.json receipt records the endpoint, response date, size
and digest. Run the comparison with --retrieval and that receipt to
verify its body binding. The --check-combined option verifies EH-0070.
The response body has the same SHA-256 as the decompressed retained JSON.
The 1,470 comparisons comprise 1,225 non-null cells and 245 empty-cell
and JSON-null pairs. The offline replay reads the historical CSV from Git
and checks its bytes and both held line-ending digests. Use a checkout
with history that includes 983f816a2. The runtime loader's historical
execution remains outside the file parity check.
