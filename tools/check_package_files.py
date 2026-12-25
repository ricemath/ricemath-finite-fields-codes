"""Check that the crate package holds each file that the manifest names.

Every named [[bench]], [[test]] and [[example]] entry of Cargo.toml must have its file in the list
printed by `cargo package --list --allow-dirty --offline`. Without this, a source package can hold a
Cargo.toml that names a bench whose file is not packed, and a build from it stops.

Standard library only (tomllib). `--self-test` takes "/benches/**" out of a copy of the include list
and checks that the check then fails.
"""

import fnmatch
import os
import pathlib
import shutil
import subprocess
import sys
import tomllib

KINDS = {"bench": "benches", "test": "tests", "example": "examples"}
SKIP_DIRS = {".git", "target"}
BENCH_GLOB = "/benches/**"


def fail(message: str) -> None:
    """Print the failure to stderr and exit with status 1."""
    print(f"package files: {message}", file=sys.stderr)
    sys.exit(1)


def named_targets(manifest: dict) -> list[tuple[str, str, str]]:
    """Return (kind, name, path) for each named bench, test and example entry."""
    return [
        (kind, entry["name"], entry.get("path", f"{folder}/{entry['name']}.rs"))
        for kind, folder in KINDS.items()
        for entry in manifest.get(kind, [])
        if entry.get("name")
    ]


def missing_files(
    targets: list[tuple[str, str, str]], packed: list[str]
) -> list[tuple[str, str, str]]:
    """Return the named targets whose file is not in the packed list."""
    listed = {path.strip().lstrip("./") for path in packed}
    return [target for target in targets if target[2] not in listed]


def _kept(path: str, include: list[str]) -> bool:
    """Apply the include patterns in order; a leading "!" excludes."""
    keep = False
    for pattern in include:
        negate = pattern.startswith("!")
        glob = (pattern[1:] if negate else pattern).lstrip("/")
        if fnmatch.fnmatchcase(path, glob) or (glob.endswith("/**") and path.startswith(glob[:-2])):
            keep = not negate
    return keep


def packed_from_include(include: list[str], files: list[str]) -> list[str]:
    """Approximate cargo's include rules over the repository file list."""
    return [path for path in files if _kept(path, include)]


def repository_files(root: str = ".") -> list[str]:
    """Return the repository files, relative to root, without build and hidden folders."""
    found: list[str] = []
    for directory, dirs, names in os.walk(root):
        dirs[:] = [d for d in dirs if d not in SKIP_DIRS and not d.startswith(".")]
        found.extend(pathlib.Path(directory, name).as_posix() for name in names)
    return found


def load_manifest(path: str = "Cargo.toml") -> dict:
    """Read the manifest as TOML."""
    with pathlib.Path(path).open("rb") as handle:
        return tomllib.load(handle)


def cargo_packed_list() -> list[str]:
    """Return the file list of `cargo package --list --allow-dirty --offline`."""
    cargo = shutil.which("cargo")
    if cargo is None:
        fail("cargo is not installed")
    result = subprocess.run(
        [cargo, "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
    if result.returncode != 0:
        fail(f"cargo package --list failed with exit {result.returncode}: {result.stderr.strip()}")
    return [line.strip() for line in result.stdout.splitlines() if line.strip()]


def self_test() -> None:
    """Check the real include list, then check that a list without /benches/** fails."""
    manifest = load_manifest()
    include = manifest["package"]["include"]
    targets = named_targets(manifest)
    if not any(kind == "bench" for kind, _, _ in targets):
        fail("self-test: the manifest names no bench")
    files = repository_files()
    full = packed_from_include(include, files)
    if missing_files(targets, full):
        fail(f"self-test: the real include list misses {missing_files(targets, full)}")
    broken = [pattern for pattern in include if pattern != BENCH_GLOB]
    if len(broken) == len(include):
        fail("self-test: /benches/** is not in the include list")
    missing = missing_files(targets, packed_from_include(broken, files))
    if not any(kind == "bench" for kind, _, _ in missing):
        fail("self-test: the check did not fail without /benches/**")
    print(f"package files: self-test ok, without /benches/** {len(missing)} named files are missing")


def main() -> None:
    """Fail when a named bench, test or example is not in the packed file list."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    targets = named_targets(load_manifest())
    missing = missing_files(targets, cargo_packed_list())
    if missing:
        fail(f"named files missing from the package: {missing}")
    print(f"package files: {len(targets)} named bench, test and example files are packed")


if __name__ == "__main__":
    main()
