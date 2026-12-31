#!/bin/sh
# rustfmt of the pinned toolchain changes exactly the files below.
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

# RUSTUP_TOOLCHAIN keeps rustup from installing the other components of rust-toolchain.toml.
channel=$(awk -F'"' '$1 == "channel = " { print $2 }' rust-toolchain.toml)
export RUSTUP_TOOLCHAIN="${channel:?no channel in rust-toolchain.toml}"

# cargo fmt exits 1 for a listed file and for one it cannot read, so the text decides: a listed path starts with the
# root, and each other line fails except the two nightly options of rustfmt.toml that this toolchain warns of.
said=$(cargo fmt --all -- --check -l 2>&1 || true)
found=$(printf '%s\n' "$said" | ROOT="$(pwd -P)/" awk '
    /^Warning: can.t set .*, unstable features are only available in nightly channel[.]$/ { next }
    index($0, ENVIRON["ROOT"]) == 1 { $0 = substr($0, length(ENVIRON["ROOT"]) + 1) }
    !seen[$0]++ { print }' | LC_ALL=C sort)
if [ "$found" != "$pinned" ]; then
    printf 'ERROR: cargo fmt says:\n%s\nand should list these files alone:\n%s\n' "$found" "$pinned" >&2
    exit 1
fi
echo "OK: rustfmt changes the pinned files alone."
