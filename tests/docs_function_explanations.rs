//! Given the function reference, readers get computation details and valid next calls.

#[cfg(test)]
mod common;
mod tool_present;
use tool_present::tool_present;

const PAGE: &str = include_str!("../docs/pages/functions.md");

fn sections() -> Vec<(&'static str, &'static str)> {
    PAGE.split("\n### ")
        .skip(1)
        .map(|section| {
            let (name, body) = section.split_once('\n').unwrap();
            (name, body.split("\n## ").next().unwrap())
        })
        .collect()
}

#[test]
fn preserve_function_facts() {
    for (name, body) in sections() {
        for label in [
            "In plain words",
            "Inputs",
            "Result",
            "It fails when",
            "Method",
        ] {
            assert_eq!(
                body.matches(&format!("**{label}:**")).count(),
                1,
                "{name}: {label}"
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn synchronize_necessary_corrections() {
    if !tool_present("python3", "--version") {
        return;
    }
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn explain_each_computation() {
    for (name, body) in sections() {
        let plain = body.find("**In plain words:**").unwrap();
        let detail = body.find("**More detail:**").expect(name);
        let fits = body.find("**How it fits:**").expect(name);
        let inputs = body.find("**Inputs:**").unwrap();
        assert!(plain < detail && detail < fits && fits < inputs, "{name}");
        let paragraph = &body[detail + "**More detail:**".len()..fits];
        let count = paragraph.matches(". ").count() + usize::from(paragraph.trim().ends_with('.'));
        assert!((2..=6).contains(&count), "{name}: {count}");
        assert!(
            paragraph.contains("https://en.wikipedia.org/wiki/"),
            "{name}"
        );
    }
}

fn slug(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
        .flat_map(char::to_lowercase)
        .collect()
}

#[test]
fn connect_related_functions() {
    let all = sections();
    for (name, body) in &all {
        let paragraph = body
            .split_once("**How it fits:**")
            .unwrap()
            .1
            .split_once("**Inputs:**")
            .unwrap()
            .0;
        let count = paragraph.matches(". ").count() + usize::from(paragraph.trim().ends_with('.'));
        assert!((1..=3).contains(&count), "{name}: {count}");
        let mut links = 0;
        for tail in paragraph.split("](#").skip(1) {
            let anchor = tail.split_once(')').unwrap().0;
            assert!(
                all.iter()
                    .any(|(other, _)| slug(other) == anchor && other != name),
                "{name}: {anchor}"
            );
            links += 1;
        }
        assert!(links > 0, "{name}");
    }
}

#[test]
fn complete_terminology_coverage() {
    let glossary = PAGE
        .split_once("## Words to know")
        .unwrap()
        .1
        .split_once("\n## ")
        .unwrap()
        .0;
    for term in [
        "Repeated squaring",
        "Horner",
        "Euclidean",
        "Miller-Rabin",
        "Rabin",
        "Cantor-Zassenhaus",
        "Berlekamp-Massey",
        "Chien",
        "Forney",
        "Majority",
        "Binomial",
        "Determinant",
    ] {
        assert!(glossary.contains(term), "{term}");
    }
    for line in glossary.lines().filter(|line| line.starts_with("- **")) {
        assert!(
            line.contains("https://en.wikipedia.org/wiki/") || line.contains("<abbr title="),
            "{line}"
        );
    }
}

#[test]
fn preserve_mathematical_evidence() {
    use ricemath_finite_fields_codes::{ExtField, Fp};
    let field = Fp::new(2).unwrap();
    // A reducible modulus distinguishes quotient-algebra behavior from field-only claims.
    let algebra = ExtField::new(field, &[0, 0, 1]).unwrap();
    assert_eq!(algebra.trace(&[0, 1]).unwrap(), 0);
    assert_eq!(algebra.norm(&[0, 1]).unwrap(), 0);
    assert!(algebra.inv(&[0, 1], &mut [0; 2]).is_err());
    assert!(PAGE.contains("accepts reducible moduli"));
    assert!(PAGE.contains("diagonal entries"));
    assert!(PAGE.contains("determinant"));
    assert!(PAGE.contains("another valid codeword"));
}

#[test]
fn function_documentation_guardrails() {
    assert!(sections().len() >= 69);
    for (name, body) in sections() {
        assert!(!body.contains("**Citations:** Wikipedia"), "{name}");
    }
}
