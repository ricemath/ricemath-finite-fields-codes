//! Every function with a section in `docs/pages/functions.md` is in the validation report or
//! in `NOT_IN_REPORT` with a reason, and the pages state a true number of report functions.

use std::collections::BTreeSet;

const REPORT: &str = include_str!("../docs/validation-report.json");
const PAGE: &str = include_str!("../docs/pages/functions.md");

/// Functions with a section on the page and no entry in the report, each with the reason.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    ("Fp::modulus", "accessor; no reference rows"),
    (
        "Fp::reduce",
        "helper; no reference rows in tests/fixtures/values.tsv",
    ),
    (
        "ExtField::min_poly",
        "its reference rows (tests/data/ext_minpoly.tsv) are not in the report yet",
    ),
    (
        "ExtField::order",
        "no reference rows in tests/fixtures/values.tsv",
    ),
    (
        "Gf2m",
        "a type; the mul, inv and pow rows of tests/data/rs_gf2m.tsv are not in the report yet",
    ),
];

fn report_names() -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut depth = 0_usize;
    let mut rest = REPORT;
    while let Some(at) = rest.find(['{', '}', '"']) {
        match rest.as_bytes()[at] {
            b'{' => depth += 1,
            b'}' => depth = depth.saturating_sub(1),
            _ => {
                let tail = &rest[at + 1..];
                let end = tail.find('"').expect("closing quote");
                if depth == 1 {
                    names.insert(tail[..end].to_owned());
                }
                rest = &tail[end + 1..];
                continue;
            }
        }
        rest = &rest[at + 1..];
    }
    names
}

fn headings() -> Vec<&'static str> {
    PAGE.lines()
        .filter_map(|l| l.strip_prefix("#### ").or_else(|| l.strip_prefix("### ")))
        .collect()
}

fn in_report(names: &BTreeSet<String>, heading: &str) -> bool {
    match heading.split_once("::") {
        Some((prefix, name)) => {
            let module = match prefix {
                "Fp" => "field",
                "ExtField" => "ext",
                other => other,
            };
            names.contains(&format!("{module}::{name}"))
        }
        None => names.iter().any(|n| n.ends_with(&format!("::{heading}"))),
    }
}

#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let names = report_names();
    for h in headings() {
        let listed = NOT_IN_REPORT.iter().any(|(n, _)| *n == h);
        assert!(
            in_report(&names, h) || listed,
            "{h} is neither in the report nor in NOT_IN_REPORT"
        );
    }
}

#[test]
fn a_listed_name_is_not_in_the_report_and_has_a_reason() {
    let names = report_names();
    let heads = headings();
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.is_empty(), "{name} has no reason");
        assert!(heads.contains(name), "{name} has no section on the page");
        assert!(
            !in_report(&names, name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
    }
}

#[test]
fn the_new_functions_are_in_the_report() {
    let names = report_names();
    for n in [
        "ntt::ntt",
        "ntt::intt",
        "ntt::ntt_root",
        "ntt::convolve_mod",
        "ntt::convolve_cyclic_mod",
        "rs_gf2m::rs2m_decode",
        "rs_gf2m::rs2m_decode_bytes",
        "rs_gf2m::rs2m_encode",
        "rs_gf2m::rs2m_encode_bytes",
        "rs_gf2m::rs2m_generator",
        "rs_gf2m::rs2m_syndromes",
        "rs_gf2m::rs2m_syndromes_bytes",
    ] {
        assert!(names.contains(n), "{n}");
    }
}

#[test]
fn the_pages_state_the_number_of_report_functions() {
    let want = report_names().len();
    for (file, text) in [
        ("README.md", include_str!("../README.md")),
        ("docs/c-api.md", include_str!("../docs/c-api.md")),
        ("python/README.md", include_str!("../python/README.md")),
    ] {
        let mut found = 0;
        for (at, _) in text.match_indices("validation-report.json") {
            let tail = &text[at..text.len().min(at + 300)];
            if let Some(i) = tail.find("covers ") {
                let digits: String = tail[i + 7..]
                    .chars()
                    .take_while(char::is_ascii_digit)
                    .collect();
                assert_eq!(digits, want.to_string(), "{file}");
                found += 1;
            }
        }
        assert!(found > 0, "{file} has no sentence with the number");
    }
}
