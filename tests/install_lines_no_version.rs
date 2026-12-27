//! Checks that no pip or npm install line of the user pages names a package version.

use std::fs;
use std::path::{Path, PathBuf};

const PAGES: &[&str] = &[
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "perl/README.md",
];

fn collect_markdown(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_markdown(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
}

fn has_version_number(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.windows(5).any(|w| {
        w[0].is_ascii_digit()
            && w[1] == b'.'
            && w[2].is_ascii_digit()
            && w[3] == b'.'
            && w[4].is_ascii_digit()
    })
}

fn install_lines_with_versions(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| line.contains("pip install") || line.contains("npm install"))
        .filter(|line| has_version_number(line))
        .map(str::to_string)
        .collect()
}

#[test]
fn install_lines_name_no_package_version() {
    // Given the user pages and docs, when each pip or npm install line is read, then no line names a x.y.z version.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<PathBuf> = PAGES.iter().map(|p| root.join(p)).collect();
    collect_markdown(&root.join("docs"), &mut files);
    let mut bad = Vec::new();
    for file in &files {
        let Ok(text) = fs::read_to_string(file) else {
            continue;
        };
        for line in install_lines_with_versions(&text) {
            bad.push(format!("{}: {}", file.display(), line));
        }
    }
    assert!(
        bad.is_empty(),
        "install lines name a version:\n{}",
        bad.join("\n")
    );
}

#[test]
fn version_detector_refuses_a_pinned_install_line() {
    // Given an install line with a version, when it is checked, then the check reports it.
    assert_eq!(
        install_lines_with_versions("pip install foo==0.1.2").len(),
        1
    );
    assert_eq!(
        install_lines_with_versions("npm install @ricemath/finite-fields-codes"),
        Vec::<String>::new()
    );
}
