//! Given the public Rust API, readers can understand each call and find related reading.

#[cfg(test)]
mod common;

use std::{fs, path::Path};

fn public_docs() -> Vec<(String, String)> {
    let mut result = Vec::new();
    for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        let mut docs = String::new();
        for line in source.lines().map(str::trim) {
            if let Some(text) = line.strip_prefix("///") {
                docs.push_str(text.trim_start());
                docs.push('\n');
            } else if line.starts_with("pub fn ") || line.starts_with("pub const fn ") {
                result.push((format!("{}: {line}", path.display()), docs.clone()));
                docs.clear();
            } else if !line.is_empty() && !line.starts_with("#[") {
                docs.clear();
            }
        }
    }
    result
}

#[test]
fn plain_public_function_summaries() {
    let functions = public_docs();
    assert!(functions.len() >= 69);
    for (name, docs) in functions {
        let opening = docs
            .split("\n\n")
            .next()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            opening.split_whitespace().count() >= 15,
            "{name}: {opening}"
        );
        assert!(opening.contains("Use "), "{name}: missing usage context");
        assert!(
            !opening.contains("https://"),
            "{name}: reading before summary"
        );
    }
}

#[test]
fn related_calls_and_methods() {
    for (name, docs) in public_docs() {
        let related = docs
            .split_once("# See also\n")
            .or_else(|| docs.split_once("# How it fits\n"))
            .unwrap_or_else(|| panic!("{name}: missing related calls"))
            .1
            .split("\n# ")
            .next()
            .unwrap();
        assert!(related.contains("[`"), "{name}: missing intra-doc link");
        assert!(
            related.contains("](https://en.wikipedia.org/wiki/"),
            "{name}: missing method reading link"
        );
        assert!(related.contains("Reading aid:"), "{name}");
    }
}
