//! The two Go sites of refactory 9 stay clear of their gocritic findings, with no exception.

use std::fs;
use std::path::Path;
use std::process::Command;

/// The text of a repository file; `None` in the published crate, which has no `go/` folder.
fn read(path: &str) -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    root.join("go")
        .is_dir()
        .then(|| fs::read_to_string(root.join(path)).expect(path))
}

/// The text of a joined file; the tool joins its parts, so a fresh clone needs no earlier `--write`.
fn joined(name: &str) -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    root.join("go").is_dir().then(|| {
        let out = Command::new("python3")
            .args(["-I", "tools/parts.py", "--show", name])
            .current_dir(root)
            .output()
            .expect("python3");
        assert!(out.status.success(), "{name}");
        String::from_utf8(out.stdout).expect(name)
    })
}

#[test]
fn go_sites_have_no_finding_and_no_exception() {
    let (Some(weights), Some(replay), Some(baseline)) = (
        read("go/weights.go"),
        read("go/replay_test.go"),
        joined("tools/lint/baseline.txt"),
    ) else {
        return;
    };
    // paramTypeCombine: the parameter names and types of the public function are as before.
    assert!(
        weights.contains("func Macwilliams(q uint32, n int, k uint32, a, out []uint64) error {")
    );
    // rangeValCopy: the loop does not copy each Factor.
    assert!(!replay.contains("for i, x := range f[:count]"));
    for (name, text) in [("go/weights.go", &weights), ("go/replay_test.go", &replay)] {
        assert!(!text.contains("//nolint"), "{name}: lint exception");
        assert!(!baseline.contains(name), "{name}: baseline entry");
    }
}
