"""Check that the crate package holds each file that the manifest names.

Every named [[bench]], [[test]] and [[example]] entry of Cargo.toml must have its file in the list
printed by `cargo package --list --allow-dirty --offline`. Without this, a source package can hold a
Cargo.toml that names a bench whose file is not packed, and a build from it stops.

Standard library only (tomllib). `--self-test` takes "/benches/**" out of a copy of the include list
and checks that the check then fails.
"""

import fnmatch
import os
import subprocess
import sys
import tomllib

KINDS = {"bench": "benches", "test": "tests", "example": "examples"}
SKIP_DIRS = {".git", "target"}


def fail(message):
    raise SystemExit(f"package files: {message}")


def named_targets(manifest):
    """Return (kind, name, path) for each named bench, test and example entry."""
    targets = []
    for kind, folder in KINDS.items():
        for entry in manifest.get(kind, []):
            name = entry.get("name")
            if not name:
                continue
            path = entry.get("path", f"{folder}/{name}.rs")
            targets.append((kind, name, path))
    return targets


def missing_files(targets, packed):
    """Return the named targets whose file is not in the packed list."""
    listed = {path.strip().lstrip("./") for path in packed}
    return [(kind, name, path) for kind, name, path in targets if path not in listed]


def packed_from_include(include, files):
    """Approximate cargo's include rules: patterns in order, a leading "!" excludes."""
    packed = []
    for path in files:
        keep = False
        for pattern in include:
            negate = pattern.startswith("!")
            glob = pattern[1:] if negate else pattern
            glob = glob.lstrip("/")
            if fnmatch.fnmatchcase(path, glob) or (glob.endswith("/**") and path.startswith(glob[:-2])):
                keep = not negate
        if keep:
            packed.append(path)
    return packed


def repository_files(root="."):
    found = []
    for directory, dirs, names in os.walk(root):
        dirs[:] = [d for d in dirs if d not in SKIP_DIRS and not d.startswith(".")]
        for name in names:
            found.append(os.path.relpath(os.path.join(directory, name), root))
    return found


def load_manifest(path="Cargo.toml"):
    with open(path, "rb") as handle:
        return tomllib.load(handle)


def cargo_packed_list():
    result = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
    if result.returncode != 0:
        fail(f"cargo package --list failed with exit {result.returncode}: {result.stderr.strip()}")
    return [line.strip() for line in result.stdout.splitlines() if line.strip()]


def self_test():
    manifest = load_manifest()
    include = manifest["package"]["include"]
    targets = named_targets(manifest)
    if not any(kind == "bench" for kind, _, _ in targets):
        fail("self-test: the manifest names no bench")
    files = repository_files()
    full = packed_from_include(include, files)
    if missing_files(targets, full):
        fail(f"self-test: the real include list misses {missing_files(targets, full)}")
    broken = [pattern for pattern in include if pattern != "/benches/**"]
    if len(broken) == len(include):
        fail("self-test: /benches/** is not in the include list")
    short = packed_from_include(broken, files)
    missing = missing_files(targets, short)
    if not any(kind == "bench" for kind, _, _ in missing):
        fail("self-test: the check did not fail without /benches/**")
    print(f"package files: self-test ok, without /benches/** {len(missing)} named files are missing")


def main():
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    targets = named_targets(load_manifest())
    packed = cargo_packed_list()
    missing = missing_files(targets, packed)
    if missing:
        fail(f"named files missing from the package: {missing}")
    print(f"package files: {len(targets)} named bench, test and example files are packed")


if __name__ == "__main__":
    main()
