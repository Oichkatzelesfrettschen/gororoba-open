#!/bin/sh
# rustfmt of the pinned toolchain leaves every workspace file as it stands, except the files below.
#   sh ci/rust_format_check.sh
# data/output/audit binds the bytes of these five by sha256, and casimir-optics-discrimination-input-check compares
# them with the tree. A change that refreshes their manifest formats them and drops them here.
set -eu
cd "$(dirname "$0")/.."
pinned='crates/materials_core/src/optical_database.rs
crates/quantum_core/src/casimir.rs
crates/quantum_core/src/casimir/lifshitz.rs
crates/quantum_core/src/channel_admissibility.rs
crates/stats_core/src/calibrated_discrimination.rs'

said=$(mktemp)
trap 'rm -f "$said"' EXIT
status=0
listed=$(cargo fmt --all -- --check -l 2>"$said") || status=$?
# rustfmt.toml sets two options for a nightly run, and the pinned toolchain warns of both for each crate.
if grep -v "^Warning: can't set .*nightly channel[.]$" "$said" >&2 || { [ "$status" -ne 0 ] && [ -z "$listed" ]; }; then
    echo "ERROR: cargo fmt ended with status $status and did not read every file." >&2
    exit 1
fi
drift=$(printf '%s\n' "$listed" | sed "s#^$(pwd -P)/##" | sort -u | grep -vxF "$pinned" || true)
if [ -n "$drift" ]; then
    printf 'ERROR: rustfmt changes these files; run cargo fmt on them:\n%s\n' "$drift" >&2
    exit 1
fi
echo "OK: rustfmt changes no file outside the pinned ones."
