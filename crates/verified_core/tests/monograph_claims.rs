// SPDX-License-Identifier: GPL-2.0-or-later
//! The monograph cites every registry claim as `C-123 (Status)`. These tests compare the
//! status with the registry, and recompute the finite counts that two chapters state.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use gororoba_algebra::cd_basis_mul_sign;

fn registry_statuses(root: &Path) -> BTreeMap<String, String> {
    ["claims.tsv", "claims_resolved.tsv"]
        .iter()
        .flat_map(|name| {
            let text = std::fs::read_to_string(root.join("registry").join(name))
                .expect("readable claims registry");
            text.lines()
                .skip(1)
                .filter_map(|line| {
                    let mut cells = line.split('\t');
                    Some((cells.next()?.to_owned(), cells.next()?.to_owned()))
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Each `C-<digits>` of `text` with the parenthesis that follows it, if any.
fn citations(text: &str) -> Vec<(String, Option<String>)> {
    let prose: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix("//!").map(str::trim))
        .collect();
    let prose = prose.join(" ");
    let mut found = Vec::new();
    for (start, _) in prose.match_indices("C-") {
        if prose[..start].ends_with(|c: char| c.is_alphanumeric()) {
            continue;
        }
        let digits: String = prose[start + 2..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        if digits.is_empty() {
            continue;
        }
        let rest = &prose[start + 2 + digits.len()..];
        let status = rest
            .strip_prefix(" (")
            .and_then(|tail| tail.split_once(')'))
            .map(|(status, _)| status.to_owned());
        found.push((format!("C-{digits}"), status));
    }
    found
}

/// A citation agrees when it names a registered claim and carries its status.
fn agrees((claim, cited): &(String, Option<String>), statuses: &BTreeMap<String, String>) -> bool {
    matches!((cited, statuses.get(claim)), (Some(cited), Some(status)) if cited == status)
}

fn chapters(root: &Path) -> Vec<PathBuf> {
    let directory = root.join("crates/verified_core/src/monograph");
    std::fs::read_dir(directory)
        .expect("readable monograph directory")
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .filter(|path| !path.ends_with("mod.rs"))
        .collect()
}

#[test]
fn every_cited_claim_carries_its_registry_status() {
    let root = repo_root::resolve!();
    let statuses = registry_statuses(&root);
    let mut total = 0;
    for chapter in chapters(&root) {
        let text = std::fs::read_to_string(&chapter).expect("readable chapter");
        for citation in citations(&text) {
            total += 1;
            assert!(
                agrees(&citation, &statuses),
                "{}: {citation:?}, registry {:?}",
                chapter.display(),
                statuses.get(&citation.0)
            );
        }
    }
    assert!(total > 80, "the scan found {total} citations");
}

#[test]
fn unknown_claims_and_missing_or_wrong_statuses_disagree() {
    let statuses = BTreeMap::from([("C-925".to_owned(), "Refuted".to_owned())]);
    let agree = |text: &str| {
        citations(text)
            .iter()
            .all(|citation| agrees(citation, &statuses))
    };
    assert!(agree("//! C-925 (Refuted)"));
    assert!(!agree("//! C-925 (Verified)"));
    assert!(!agree("//! C-925"));
    assert!(!agree("//! C-999999 (Refuted)"));
    assert!(!agree("//! C-999999"));
}

#[test]
fn a_citation_without_a_status_is_reported() {
    let text = "//! C-925 (Refuted) and C-010\n//! (Closed/Negative-Result), then C-3 alone.\n";
    let expected = [
        ("C-925".to_owned(), Some("Refuted".to_owned())),
        (
            "C-010".to_owned(),
            Some("Closed/Negative-Result".to_owned()),
        ),
        ("C-3".to_owned(), None),
    ];
    assert_eq!(citations(text), expected);
}

/// The chapter on signs of the sedenion lines: 35 lines, all associative, and 252
/// non-associative triples among 455.
#[test]
fn sedenion_lines_associate() {
    let sign = |a: usize, b: usize| cd_basis_mul_sign(16, a, b);
    let associates =
        |a: usize, b: usize, c: usize| sign(a, b) * sign(a ^ b, c) == sign(b, c) * sign(a, b ^ c);
    let (mut lines, mut triples, mut failures) = (0, 0, 0);
    for a in 1..16 {
        for b in a + 1..16 {
            for c in b + 1..16 {
                triples += 1;
                failures += usize::from(!associates(a, b, c));
                if a ^ b == c {
                    lines += 1;
                    assert!(associates(a, b, c));
                }
            }
        }
    }
    assert_eq!((lines, triples, failures), (35, 455, 252));
}

/// Products of twice-scaled octonions that leave `set`.
fn products_outside(set: &BTreeSet<[i32; 8]>) -> usize {
    let mut outside = 0;
    for x in set {
        for y in set {
            let mut product = [0; 8];
            for (i, a) in x.iter().enumerate() {
                for (j, b) in y.iter().enumerate() {
                    product[i ^ j] += cd_basis_mul_sign(8, i, j) * a * b;
                }
            }
            let inside =
                product.iter().all(|c| c % 2 == 0) && set.contains(&product.map(|c| c / 2));
            outside += usize::from(!inside);
        }
    }
    outside
}

/// The chapter on integral octonions: the 240 elements over the Fano lines are not closed,
/// and the exchange of 1 with one imaginary unit closes them.
#[test]
fn exchange_of_one_unit_closes_the_octavian_units() {
    let mut supports = Vec::new();
    for a in 1..8_usize {
        for b in a + 1..8 {
            if a ^ b > b {
                let line = [0, a, b, a ^ b];
                supports.push(line.to_vec());
                supports.push((1..8).filter(|i| !line.contains(i)).collect::<Vec<_>>());
            }
        }
    }
    let units = |exchange: bool| {
        let mut set = BTreeSet::new();
        for i in 0..8 {
            for s in [2, -2] {
                let mut unit = [0; 8];
                unit[i] = s;
                set.insert(unit);
            }
        }
        for support in &supports {
            for signs in 0..16 {
                let mut unit = [0; 8];
                for (bit, &index) in support.iter().enumerate() {
                    let index = if exchange && index < 2 {
                        1 - index
                    } else {
                        index
                    };
                    unit[index] = if signs >> bit & 1 == 1 { -1 } else { 1 };
                }
                set.insert(unit);
            }
        }
        set
    };
    assert_eq!((units(false).len(), units(true).len()), (240, 240));
    assert_eq!(products_outside(&units(false)), 43008);
    assert_eq!(products_outside(&units(true)), 0);
}
