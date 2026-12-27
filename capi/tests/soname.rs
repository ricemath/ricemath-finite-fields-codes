//! Given a Linux build of the shared C library, when it is read and linked by full path, then it names itself by its short SONAME.
#![cfg(all(test, target_os = "linux"))]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_finite_fields_codes_capi.so";

/// Return the built shared library: the debug or the release folder of the workspace target.
fn shared_library() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("target"));
    ["debug", "release"]
        .iter()
        .map(|profile| target.join(profile).join(SHORT))
        .find(|path| path.is_file())
        .unwrap_or_else(|| panic!("no built {SHORT} under {}", target.display()))
}

/// Return the `Library soname` or `Shared library` entries of `readelf -d` for a file.
fn dynamic_entries(file: &Path, key: &str) -> Vec<String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .expect("run readelf -d");
    assert!(out.status.success(), "readelf -d {} failed", file.display());
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|line| line.contains(key))
        .filter_map(|line| {
            let start = line.find('[')? + 1;
            let end = line.rfind(']')?;
            line.get(start..end).map(str::to_owned)
        })
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    let lib = shared_library();
    let names = dynamic_entries(&lib, "Library soname:");
    assert_eq!(names, vec![SHORT.to_owned()], "SONAME of {}", lib.display());
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let lib = shared_library();
    let dir = std::env::temp_dir().join(format!("ffcodes-soname-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("create temp folder");
    let src = dir.join("main.c");
    let exe = dir.join("main");
    fs::write(&src, "int main(void) { return 0; }\n").expect("write C source");
    let status = Command::new("cc")
        .arg(&src)
        .arg(&lib)
        .arg("-o")
        .arg(&exe)
        .status()
        .expect("run cc");
    assert!(status.success(), "cc failed to link by full path");
    let needed = dynamic_entries(&exe, "(NEEDED)");
    let _ = fs::remove_dir_all(&dir);
    assert!(
        needed.iter().any(|n| n == SHORT),
        "NEEDED lacks {SHORT}: {needed:?}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED holds a path: {needed:?}"
    );
}
