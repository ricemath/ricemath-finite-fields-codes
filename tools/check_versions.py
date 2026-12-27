"""Check package metadata consistency and public pip/npm install commands.

The Python package version follows the crate version. Standard library only.
Run with --self-test to check that a different version is rejected.
"""

import pathlib
import re
import sys
import tempfile

VERSION = re.compile(r'^version\s*=\s*"([^"]+)"\s*$', re.MULTILINE)
INSTALL = re.compile(r"\b(?:pip|pip3)\s+install\b|\bnpm\s+install\b")
PIN = re.compile(
    r"(?:===|==|~=|!=|<=|>=|<|>)\s*[0-9]+(?:\.[0-9]+)+(?:[-+][A-Za-z0-9.-]+)?"
    r"|@[v]?[0-9]+(?:\.[0-9]+)+(?:[-+][A-Za-z0-9.-]+)?"
)
PAGES = (
    pathlib.Path("README.md"),
    pathlib.Path("python/README.md"),
    pathlib.Path("wasm/js/README.md"),
    pathlib.Path("go/README.md"),
    pathlib.Path("perl/README.md"),
    pathlib.Path("docs"),
)


def first_version(text: str) -> str | None:
    """Return the first top-level `version = "..."` value of a TOML text."""
    found = VERSION.search(text)
    return found.group(1) if found else None


def compare(cargo: str, pyproject: str) -> list[str]:
    """Return the error list for the two manifest texts."""
    crate = first_version(cargo)
    python = first_version(pyproject)
    if crate is None:
        return ["Cargo.toml has no version"]
    if python is None:
        return ["python/pyproject.toml has no version"]
    if crate != python:
        return [f"python/pyproject.toml version {python} differs from Cargo.toml version {crate}"]
    return []


def check_install_lines(pages: tuple[pathlib.Path, ...] = PAGES) -> list[str]:
    """Reject versioned pip/npm install lines in the named user pages."""
    errors = []
    files = []
    for page in pages:
        files.extend(sorted(page.rglob("*.md")) if page.is_dir() else [page])
    for path in files:
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if INSTALL.search(line) and PIN.search(line):
                errors.append(
                    f"{path}:{number}: pip/npm install line names a version: {line.strip()}"
                )
    return errors


def self_test() -> list[str]:
    """Check that equal versions pass and that each mismatch or missing version fails."""
    failures = []
    if compare('version = "1.2.3"\n', '[project]\nversion = "1.2.3"\n'):
        failures.append("equal versions must pass")
    if not compare('version = "1.2.3"\n', '[project]\nversion = "1.2.4"\n'):
        failures.append("different versions must fail")
    if not compare('name = "x"\n', 'version = "1.2.3"\n'):
        failures.append("missing crate version must fail")
    if not compare('version = "1.2.3"\n', 'name = "x"\n'):
        failures.append("missing python version must fail")
    with tempfile.TemporaryDirectory() as temporary:
        page = pathlib.Path(temporary) / "README.md"
        page.write_text("pip install sample==0.0.0\n", encoding="utf-8")
        if not any("0.0.0" in error for error in check_install_lines((page,))):
            failures.append("pip install version 0.0.0 must fail")
        page.write_text("npm install sample@0.0.0\n", encoding="utf-8")
        if not any("0.0.0" in error for error in check_install_lines((page,))):
            failures.append("npm install version 0.0.0 must fail")
        page.write_text("pip install sample\nnpm install sample\n", encoding="utf-8")
        if check_install_lines((page,)):
            failures.append("unpinned pip/npm install lines must pass")
    return failures


def main() -> int:
    """Check the repository, or run the self-test with --self-test."""
    if "--self-test" in sys.argv[1:]:
        failures = self_test()
        for failure in failures:
            print(f"check_versions self-test: {failure}", file=sys.stderr)
        if not failures:
            print("check_versions self-test: 7 cases ok")
        return 1 if failures else 0
    cargo = pathlib.Path("Cargo.toml").read_text(encoding="utf-8")
    pyproject = pathlib.Path("python/pyproject.toml").read_text(encoding="utf-8")
    errors = compare(cargo, pyproject) + check_install_lines()
    for error in errors:
        print(f"check_versions: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
