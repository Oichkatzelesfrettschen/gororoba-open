// SPDX-License-Identifier: MIT
//! Every `source_markdown` of the registry obeys the rule of `registry/AGENTS.md`: a
//! repository-relative path that identifies the file a row was converted from, unique within
//! a document list. The file itself need not exist.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn toml_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("readable registry directory") {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            toml_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "toml") {
            out.push(path);
        }
    }
}

fn is_identity_path(value: &str) -> bool {
    !value.starts_with('/')
        && !value.contains('\\')
        && value
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
        && (value.ends_with(".md") || value.ends_with(".csv"))
}

/// Collect the violations below `value`. An empty string is the retired form of a dossier.
fn violations(value: &toml::Value, found: &mut Vec<String>, count: &mut usize) {
    match value {
        toml::Value::Table(table) => {
            for (key, inner) in table {
                if key != "source_markdown" {
                    violations(inner, found, count);
                    continue;
                }
                let single = [inner.clone()];
                for item in inner.as_array().map_or(&single[..], Vec::as_slice) {
                    *count += 1;
                    match item.as_str() {
                        Some(text) if text.is_empty() || is_identity_path(text) => {}
                        _ => found.push(item.to_string()),
                    }
                }
            }
        }
        toml::Value::Array(items) => {
            for item in items {
                violations(item, found, count);
            }
        }
        _ => {}
    }
}

fn repeated_documents(registry: &toml::Value) -> Vec<String> {
    let mut seen = BTreeSet::new();
    registry
        .get("document")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|row| row.get("source_markdown")?.as_str())
        .filter(|path| !path.is_empty() && !seen.insert((*path).to_owned()))
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_source_markdown_is_an_identity_path() {
    let root = repo_root::resolve!();
    let mut files = Vec::new();
    toml_files(&root.join("registry"), &mut files);
    let mut count = 0;
    for file in files {
        let text = std::fs::read_to_string(&file).expect("readable registry file");
        let registry: toml::Value = toml::from_str(&text).expect("valid TOML");
        let mut found = Vec::new();
        violations(&registry, &mut found, &mut count);
        assert!(found.is_empty(), "{}: {found:?}", file.display());
        let repeated = repeated_documents(&registry);
        assert!(
            repeated.is_empty(),
            "{}: repeated {repeated:?}",
            file.display()
        );
    }
    assert!(count > 100, "the scan read {count} fields");
}

#[test]
fn the_scan_rejects_absolute_parent_and_repeated_paths() {
    let text = "[[document]]\nsource_markdown = '/docs/a.md'\n\
                [[document]]\nsource_markdown = 'docs/../b.md'\n\
                [[document]]\nsource_markdown = 'docs/c.md'\n\
                [[document]]\nsource_markdown = 'docs/c.md'\n\
                [[document]]\nsource_markdown = ''\n";
    let registry: toml::Value = toml::from_str(text).expect("valid TOML");
    let (mut found, mut count) = (Vec::new(), 0);
    violations(&registry, &mut found, &mut count);
    assert_eq!((found.len(), count), (2, 5));
    assert_eq!(repeated_documents(&registry), ["docs/c.md"]);
}
