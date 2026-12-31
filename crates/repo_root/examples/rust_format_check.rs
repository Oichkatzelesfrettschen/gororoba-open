// SPDX-License-Identifier: GPL-2.0-or-later
//! Of the files that the workspace targets reach, rustfmt of the pinned toolchain changes exactly those of `PINNED`.
//!
//! Usage, from the repository root: `rust_format_check [--self-test]`

use std::{collections::BTreeSet, env, fs, process::Command};

/// data/output/audit binds the bytes of these files by sha256, and casimir-optics-discrimination-input-check compares
/// them with the tree. A change that refreshes their manifest formats them and drops them here.
const PINNED: [&str; 5] = [
    "crates/materials_core/src/optical_database.rs",
    "crates/quantum_core/src/casimir.rs",
    "crates/quantum_core/src/casimir/lifshitz.rs",
    "crates/quantum_core/src/channel_admissibility.rs",
    "crates/stats_core/src/calibrated_discrimination.rs",
];

/// The pinned toolchain warns, for each crate, of the two options of rustfmt.toml that a nightly toolchain reads.
fn is_nightly_option_warning(line: &str) -> bool {
    line.starts_with("Warning: can't set ")
        && line.ends_with(", unstable features are only available in nightly channel.")
}

/// The lines cargo fmt should not have written and the pinned files it did not list.
///
/// cargo fmt exits with 1 both for a listed file and for one it cannot read, so the text decides.
fn differences(root: &str, stdout: &str, stderr: &str) -> BTreeSet<String> {
    let said: BTreeSet<&str> = stdout
        .lines()
        .map(|line| {
            line.strip_prefix(root)
                .and_then(|path| path.strip_prefix('/'))
                .unwrap_or(line)
        })
        .chain(
            stderr
                .lines()
                .filter(|line| !is_nightly_option_warning(line)),
        )
        .collect();
    let pinned = BTreeSet::from(PINNED);
    let unexpected = said
        .difference(&pinned)
        .map(|line| format!("unexpected: {line}"));
    let formatted = pinned
        .difference(&said)
        .map(|path| format!("formatted now, drop it from PINNED: {path}"));
    unexpected.chain(formatted).collect()
}

fn self_test() {
    let listed: String = PINNED.map(|path| format!("/a#b*/{path}\n")).concat();
    let warning = "Warning: can't set `imports_granularity = Crate`, unstable features are only available in nightly channel.\n";
    assert!(differences("/a#b*", &listed, &warning.repeat(3)).is_empty());
    let cases = [
        (format!("{listed}/a#b*/src/x.rs\n"), ""),
        (
            listed.clone(),
            "error: this file contains an unclosed delimiter",
        ),
        (
            listed.clone(),
            "Error writing files: failed to resolve mod `x`",
        ),
        (listed.replace("casimir.rs", "other.rs"), ""),
        (String::new(), ""),
    ];
    for (stdout, stderr) in cases {
        assert!(
            !differences("/a#b*", &stdout, stderr).is_empty(),
            "{stdout}{stderr}"
        );
    }
    println!("rust_format_check: self-test passes");
}

fn main() {
    if env::args().nth(1).as_deref() == Some("--self-test") {
        return self_test();
    }
    let toolchain = fs::read_to_string("rust-toolchain.toml").expect("read rust-toolchain.toml");
    let channel = toolchain
        .lines()
        .find_map(|line| line.strip_prefix("channel = "))
        .expect("rust-toolchain.toml names a channel")
        .trim_matches('"');
    // Naming the toolchain keeps rustup from installing the other components of rust-toolchain.toml.
    let output = Command::new("cargo")
        .args(["fmt", "--all", "--", "--check", "-l"])
        .env("RUSTUP_TOOLCHAIN", channel)
        .output()
        .expect("run cargo fmt");
    let root = env::current_dir().expect("current directory");
    let found = differences(
        root.to_str().expect("the path of the checkout is UTF-8"),
        &String::from_utf8_lossy(&output.stdout),
        &String::from_utf8_lossy(&output.stderr),
    );
    if !found.is_empty() {
        for line in &found {
            eprintln!("{line}");
        }
        eprintln!("ERROR: run cargo fmt; the files of PINNED alone keep their layout.");
        std::process::exit(1);
    }
    println!("OK: rustfmt changes the pinned files alone.");
}
