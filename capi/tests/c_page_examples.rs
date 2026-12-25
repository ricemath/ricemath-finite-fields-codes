//! Given each example of `docs/c-api.md`, when it is compiled and run, then its output equals the
//! text block that follows it. The page text is never typed by hand: this test is the proof.
#![cfg(test)]

mod tool_present;
use tool_present::tool_present;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Find the static library that cargo built for this package.
fn static_library() -> PathBuf {
    let name = "libricemath_finite_fields_codes_capi.a";
    let exe = std::env::current_exe().expect("test executable path");
    let mut candidates = Vec::new();
    if let Some(profile) = exe.parent().and_then(Path::parent) {
        candidates.push(profile.join(name));
    }
    candidates.push(root().join("target/release").join(name));
    candidates.push(root().join("target/debug").join(name));
    candidates
        .into_iter()
        .find(|p| p.exists())
        .unwrap_or_else(|| panic!("no static library {name} found; build the capi package first"))
}

/// Return each pair of a `c` block and the `text` block after it.
fn examples(page: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let lines: Vec<&str> = page.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        if lines[i] == "```c" {
            let mut code = String::new();
            i += 1;
            while lines[i] != "```" {
                code.push_str(lines[i]);
                code.push('\n');
                i += 1;
            }
            // The next non-blank, non-label line must open a text block.
            let mut j = i + 1;
            while j < lines.len() && (lines[j].is_empty() || lines[j] == "Printed result:") {
                j += 1;
            }
            if j < lines.len() && lines[j] == "```text" && code.contains("int main") {
                let mut text = String::new();
                j += 1;
                while lines[j] != "```" {
                    text.push_str(lines[j]);
                    text.push('\n');
                    j += 1;
                }
                out.push((code, text));
            }
        }
        i += 1;
    }
    out
}

#[cfg(unix)]
#[test]
fn page_examples_print_what_the_page_shows() {
    if !tool_present("cc", "--version") {
        return;
    }
    let page = fs::read_to_string(root().join("docs/c-api.md")).expect("docs/c-api.md");
    let found = examples(&page);
    assert!(
        found.len() >= 75,
        "expected at least 75 examples, found {}",
        found.len()
    );
    let lib = static_library();
    let dir = std::env::temp_dir().join(format!("c_page_examples_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("temporary folder");
    let include = root().join("capi/include");
    for (n, (code, expected)) in found.iter().enumerate() {
        let source = dir.join(format!("example{n}.c"));
        let exe = dir.join(format!("example{n}"));
        fs::write(&source, code).expect("write example");
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(&include)
            .arg(&source)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .expect("run cc");
        assert!(
            build.status.success(),
            "example {n} does not compile:\n{code}\n{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&exe).output().expect("run example");
        assert!(run.status.success(), "example {n} failed:\n{code}");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            *expected,
            "example {n}:\n{code}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn page_lists_every_header_function_once() {
    // Given the header, when each exported name is searched in the page, then it has one section.
    let header = fs::read_to_string(root().join("capi/include/ricemath_finitefieldscodes.h"))
        .expect("header");
    let page = fs::read_to_string(root().join("docs/c-api.md")).expect("docs/c-api.md");
    let mut count = 0;
    for part in header.split("rm_finitefieldscodes_").skip(1) {
        let name: String = part
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if !part[name.len()..].starts_with('(') {
            continue;
        }
        count += 1;
        let title = format!("\n### `{name}`\n");
        assert_eq!(page.matches(&title).count(), 1, "section for {name}");
    }
    assert_eq!(count, 78, "the header has 78 functions");
}
