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
    // Given the README, when the headings are found, then they follow the order of the page plan.
    let mut last = None;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let position = heading_position(heading);
        assert!(position.is_some(), "missing {heading}");
        assert!(last < position, "{heading} is out of order");
        last = position;
    }
    assert!(
        heading_position("## Other languages").is_none(),
        "the Languages line replaces ## Other languages"
    );
}

#[test]
fn readme_start_has_languages_line_and_plain_description_before_install() {
    // Given the README, when its start is read, then the Languages line and a description come before Install.
    let install = heading_position("## Install");
    let languages = README.find("**Languages:**");
    let description = README.find("This library does exact arithmetic");
    assert!(languages.is_some() && languages < install);
    assert!(description.is_some() && description < install);
    assert!(
        languages < description,
        "the Languages line is the first block"
    );
}

#[test]
fn readme_ends_with_the_footer_and_has_release_notes_without_registry_dates() {
    // Given the README, when it is searched, then the footer is there and the release notes link to the changelog without registry dates.
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("LICENSE-MIT") && README.contains("LICENSE-APACHE"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(
        !README.contains("### Rust 0.1."),
        "release notes name no registry version"
    );
    assert!(
        !README.contains("(2026-12-"),
        "no registry release date in the README"
    );
    assert!(README.contains("/blob/main/CHANGELOG.md"));
    assert!(!README.contains("| Status"), "no progress table");
}

#[test]
fn readme_each_function_section_has_all_parts() {
    // Given the README, when each function section is read, then it has the seven parts in order.
    let functions = heading_position("## Functions").unwrap_or(0);
    let errors = heading_position("## Errors").unwrap_or(0);
    let body = README.get(functions..errors).unwrap_or("");
    let mut sections = 0;
    for section in body.split("\n### `").skip(1) {
        sections += 1;
        let mut at = 0;
        for part in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            let found = section.get(at..).and_then(|tail| tail.find(part));
            assert!(
                found.is_some(),
                "section `{} lacks {part}",
                section.lines().next().unwrap_or("")
            );
            at += found.unwrap_or(0);
        }
        assert!(
            section.contains("\n  - `")
                && !section.contains("| Name | Type | Unit | Meaning | Limits |")
        );
    }
    assert!(sections >= 69, "only {sections} function sections");
}

#[test]
fn readme_links_are_absolute_or_inside_the_page() {
    // Given the README, when its links are read, then each is absolute or a # link.
    for tail in README.split("](").skip(1) {
        let target = tail.split(')').next().unwrap_or("");
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "link {target}"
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
