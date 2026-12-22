//! Given pinned workflow templates, platform jobs retain this library's settings and replay.

#[cfg(test)]
mod common;

use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("{path}: {error}"))
}

#[test]
fn given_pinned_templates_when_adapted_then_release_jobs_match() {
    for name in ["release-ci.yml", "c-release.yml"] {
        let expected = read(&format!("docs/sources/ci-template/{name}"))
            .replace("ricemath-roots", "ricemath-finite-fields-codes")
            .replace("ricemath_roots_capi", "ricemath_finite_fields_codes_capi")
            .replace("ricemath_roots.h", "ricemath_finitefieldscodes.h")
            .replace("pyrmathroots", "pyrmathfinitefieldscodes")
            .replace("catalog_results", "fixture_results");
        assert_eq!(read(&format!(".github/workflows/{name}")), expected);
    }
}

#[test]
fn given_workflows_when_inspected_then_actions_are_local_and_portable() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    for entry in fs::read_dir(folder).unwrap_or_else(|error| panic!("{error}")) {
        let path = entry.unwrap_or_else(|error| panic!("{error}")).path();
        if path.extension().is_none_or(|extension| extension != "yml") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{error}"));
        for forbidden in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
            assert!(!text.contains(forbidden), "{}: {forbidden}", path.display());
        }
        for line in text.lines().filter(|line| line.contains("uses:")) {
            let action = line
                .split_once("uses:")
                .map_or("", |(_, value)| value.trim());
            let (name, revision) = action.split_once('@').unwrap_or(("", ""));
            assert!(!name.contains("/.github/workflows/"), "{line}");
            let sha = revision.split_whitespace().next().unwrap_or("");
            assert_eq!(sha.len(), 40, "{line}");
            assert!(sha.bytes().all(|byte| byte.is_ascii_hexdigit()), "{line}");
        }
    }
}

#[test]
fn given_wheel_matrix_when_built_then_own_fixtures_replay_on_each_platform() {
    let template = read("docs/sources/ci-template/wheels.yml");
    let wheels = read(".github/workflows/wheels.yml");
    let matrix = |text: &str| {
        text.lines()
            .filter(|line| line.trim_start().starts_with("- { name:"))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(matrix(&wheels), matrix(&template));
    assert_eq!(matrix(&wheels).len(), 9);
    assert!(wheels.contains("tags: ['py-v*']"));
    assert!(wheels.contains("LIB_REPLAY_EXAMPLE: fixture_results"));
    assert_eq!(
        wheels.matches("--example \"$LIB_REPLAY_EXAMPLE\"").count(),
        2
    );
    assert_eq!(wheels.matches("python/tests/test_replay.py").count(), 2);
    assert_eq!(
        wheels
            .matches("PYRMATHFINITEFIELDSCODES_BACKEND=pyo3")
            .count(),
        2
    );
    assert_eq!(
        wheels
            .matches("RICEMATH_FINITE_FIELDS_CODES_RESULTS=")
            .count(),
        2
    );
    for forbidden in [
        "catalog",
        "wheel_replay.py",
        "pyrmathroots",
        "ricemath-roots",
    ] {
        assert!(!wheels.contains(forbidden), "{forbidden}");
    }
}

#[test]
fn given_ci_document_when_read_then_library_values_are_listed() {
    let document = read("docs/ci-template.md");
    for value in [
        "15fc77b485c44db343662499f8178473234f911f",
        "ricemath-finite-fields-codes",
        "ricemath-finite-fields-codes-capi",
        "ricemath_finite_fields_codes_capi",
        "ricemath_finitefieldscodes.h",
        "ricemath-finite-fields-codes-wasm",
        "pyrmathfinitefieldscodes",
        "fixture_results",
    ] {
        assert!(document.contains(value), "missing {value}");
    }
}
