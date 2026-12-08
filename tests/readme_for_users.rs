//! Checks that README.md, the crate page on crates.io, is written for the users of the crate.

const README: &str = include_str!("../README.md");

/// The byte position of the line that is exactly `heading`, or `None`.
fn heading_position(heading: &str) -> Option<usize> {
    let mut position = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(position);
        }
        position += line.len();
    }
    None
}

#[test]
fn readme_starts_with_the_crate_name() {
    // Given the README, when the first line is read, then it is the crate name only.
    assert_eq!(
        README.lines().next(),
        Some("# ricemath-finite-fields-codes")
    );
}

#[test]
fn readme_main_headings_are_in_order() {
    // Given the README, when the headings are found, then Install, Example and Citations follow in order.
    let install = heading_position("## Install");
    let example = heading_position("## Example");
    let citations = heading_position("## Citations and licence");
    assert!(install.is_some(), "missing ## Install");
    assert!(example.is_some(), "missing ## Example");
    assert!(citations.is_some(), "missing ## Citations and licence");
    assert!(install < example, "## Install must come before ## Example");
    assert!(
        example < citations,
        "## Example must come before ## Citations and licence"
    );
    if let Some(other) = heading_position("## Other languages") {
        assert!(
            example < Some(other),
            "## Other languages must come after ## Example"
        );
    }
}

#[test]
fn readme_has_the_cargo_add_line() {
    // Given the README, when it is searched, then it shows the cargo add command.
    assert!(README.contains("cargo add ricemath-finite-fields-codes"));
    assert!(README.contains("ricemath-finite-fields-codes = \"0.1\""));
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when it is searched, then no text about the work on the repository occurs.
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README.md contains {banned:?}");
    }
}

#[test]
fn readme_other_languages_have_status_and_link() {
    // Given the README, when each language header is read, then it has a status and a document link.
    let other = heading_position("## Other languages");
    assert!(other.is_some(), "missing ## Other languages");
    let mut last = other;
    for (heading, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let position = heading_position(heading);
        assert!(position.is_some(), "missing {heading}");
        assert!(last < position, "{heading} is out of order");
        last = position;
        let section = README
            .get(position.unwrap_or(0)..)
            .and_then(|tail| tail.split("\n#").next())
            .unwrap_or("");
        assert!(
            section.contains("Status: complete, not yet published.")
                || section.contains("Status: partial."),
            "{heading} has no status"
        );
        assert!(
            section.contains(&format!("[{document}]({document})")),
            "{heading} has no link to {document}"
        );
    }
}
