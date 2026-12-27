"""Check the retained GWTC-3 CSV against a caller-supplied GWOSC JSON snapshot."""

import argparse
import csv
import gzip
import hashlib
import io
import json
import tomllib
from decimal import Decimal, InvalidOperation
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
HOLDING = ROOT / "registry/data/external_csv_holding"
ARCHIVE = (
    ROOT
    / "data/output/audit/frb-inversion-null-sensitivity/historical/transformed/data/external/GWTC-3_confident.csv.gz"
)


def normalize(value: str | Decimal | int | None) -> str | Decimal | None:
    if value is None or str(value).casefold() in ("", "null", "none", "nan"):
        return None
    try:
        return Decimal(value)
    except InvalidOperation:
        return str(value)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("snapshot", type=Path)
    args = parser.parse_args()
    raw = gzip.decompress(ARCHIVE.read_bytes())
    csv_digest = hashlib.sha256(raw).hexdigest()
    csv_rows = list(csv.reader(io.StringIO(raw.decode(), newline="")))
    header, *records = csv_rows
    for name in ("EH-0001_gwtc_3_confident.toml", "EH-0004_gwtc_3_confident.toml"):
        dataset = tomllib.loads((HOLDING / name).read_text())["dataset"]
        if records != dataset["rows"]:
            raise SystemExit(f"{name}: archived CSV rows differ")
        if name.startswith("EH-0004") and csv_digest != dataset["source_sha256"]:
            raise SystemExit(f"{name}: archived CSV digest differs")
    snapshot = args.snapshot.read_bytes()
    events = json.loads(snapshot, parse_float=Decimal)["events"]
    if len({row[0] for row in records}) != len(records) or {
        row[0] for row in records
    } != set(events):
        raise SystemExit(
            "GWOSC event-version identifiers differ or CSV contains duplicate identifiers"
        )
    fields = 0
    for key, *values in records:
        for field, value in zip(header[1:], values, strict=True):
            if field not in events[key] or normalize(value) != normalize(
                events[key][field]
            ):
                raise SystemExit(f"{key}: {field} differs")
            fields += 1
    print(f"CSV sha256 {csv_digest}")
    print(f"GWOSC JSON sha256 {hashlib.sha256(snapshot).hexdigest()}")
    print(f"{len(records)} event-version identifiers and {fields} field values agree")


if __name__ == "__main__":
    main()
