//! Tests of `tools/bibliography.py --check`: each failure rule on a small sample tree.
//! Each test copies `tests/bibliography/sample` to a temporary folder, breaks one thing and runs the tool.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn sample(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ffcodes_bib_{}_{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/bibliography/sample"),
        &dir,
    );
    dir
}

fn run(root: &Path, mode: &str) -> (bool, String) {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool)
        .arg(mode)
        .arg("--root")
        .arg(root)
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

fn edit(root: &Path, file: &str, f: impl Fn(&str) -> String) {
    let path = root.join(file);
    let text = fs::read_to_string(&path).unwrap();
    fs::write(path, f(&text)).unwrap();
}

fn fails_with(root: &Path, needle: &str) {
    let (ok, text) = run(root, "--check");
    assert!(!ok, "check should fail: {text}");
    assert!(text.contains(needle), "missing {needle:?} in: {text}");
}

#[test]
fn clean_sample_passes() {
    let root = sample("clean");
    let (ok, text) = run(&root, "--check");
    assert!(ok, "{text}");
}

#[test]
fn new_public_function_without_entry_fails_and_names_it() {
    let root = sample("noentry");
    edit(&root, "src/m.rs", |t| {
        format!("{t}\n/// Third.\npub fn thrice(a: u32) -> u32 {{\n    a * 3\n}}\n")
    });
    fails_with(&root, "thrice: public function has no entry");
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    let root = sample("firstgaps");
    edit(&root, "docs/bibliography/first-gaps.txt", |_| {
        "plus_one\n".to_string()
    });
    fails_with(&root, "twice: not in first-gaps.txt");
}

#[test]
fn complete_function_in_gap_list_fails() {
    let root = sample("completegap");
    edit(&root, "docs/missing-citations.txt", |t| {
        format!("{t}plus_one\tnot needed\n")
    });
    fails_with(&root, "plus_one: is complete");
}

#[test]
fn unread_ref_without_gap_line_fails() {
    let root = sample("unread");
    edit(&root, "docs/bibliography/functions.toml", |t| {
        format!(
            "{t}\n[\"twice\"]\nkind = \"textbook\"\nmethod = \"docs/methods/m.md#twice\"\nrefs = [ {{ work = \"brent1973\", locator = \"missing\", read = \"none\", role = \"formula\" }} ]\n"
        )
    });
    edit(&root, "docs/missing-citations.txt", |_| String::new());
    edit(&root, "docs/methods/m.md", |t| {
        format!("{t}\n## twice\nDoubles.\n")
    });
    fails_with(&root, "twice: not complete");
}

#[test]
fn unknown_name_in_src_fails() {
    let root = sample("noname");
    edit(&root, "docs/bibliography/functions.toml", |t| {
        format!(
            "{t}\n[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#plus_one\"\n"
        )
    });
    fails_with(&root, "ghost: not found in src/");
}

#[test]
fn ref_naming_no_work_fails() {
    let root = sample("nowork");
    edit(&root, "docs/bibliography/functions.toml", |t| {
        format!(
            "{t}refs = [ {{ work = \"nobody1900\", locator = \"p. 1\", read = \"direct\", role = \"formula\" }} ]\n"
        )
    });
    fails_with(&root, "ref names no work (nobody1900)");
}

#[test]
fn missing_via_and_missing_heading_fail() {
    let root = sample("via");
    edit(&root, "docs/bibliography/functions.toml", |t| {
        format!(
            "{t}refs = [ {{ work = \"brent1973\", locator = \"p. 1\", read = \"via\", via = \"nobody1900\", role = \"formula\" }} ]\n"
        )
    });
    fails_with(&root, "read via needs via");
    let root = sample("heading");
    edit(&root, "docs/bibliography/functions.toml", |t| {
        t.replace("#plus_one", "#absent")
    });
    fails_with(&root, "plus_one: method heading is missing");
}

#[test]
fn direct_ref_without_locator_fails() {
    let root = sample("locator");
    edit(&root, "docs/bibliography/functions.toml", |t| {
        format!(
            "{t}refs = [ {{ work = \"brent1973\", locator = \"missing\", read = \"direct\", role = \"formula\" }} ]\n"
        )
    });
    fails_with(&root, "needs a locator");
}

#[test]
fn written_file_that_differs_fails_and_write_repairs_it() {
    let root = sample("differs");
    // The two files that are not in git are written by `--check` and not compared.
    edit(&root, "docs/pages/bibliography.md", |t| {
        format!("{t}hand edit\n")
    });
    assert!(run(&root, "--check").0);
    assert!(
        !fs::read_to_string(root.join("docs/pages/bibliography.md"))
            .unwrap()
            .contains("hand edit")
    );
    assert!(run(&root, "--write").0);
    assert!(run(&root, "--check").0);
    edit(&root, "src/m.rs", |t| {
        t.replace(
            "/// Adds one.\n",
            "/// Adds one.\n///\n/// # References\n/// - stale\n",
        )
    });
    fails_with(&root, "src/m.rs: differs");
}

#[test]
fn spec_citation_may_not_claim_more_than_the_register() {
    let root = sample("spec");
    edit(&root, "spec/m.yaml", |t| {
        t.replace("read: none", "read: direct")
    });
    fails_with(&root, "m.yaml: citation of brent1973 says read: direct");
    let root = sample("spec2");
    edit(&root, "spec/m.yaml", |t| {
        t.replace("brent1973", "nobody1900")
    });
    fails_with(&root, "citation work nobody1900 is not in works.toml");
}
