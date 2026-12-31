"""Reject user pages that say a package is absent from a package registry."""

from __future__ import annotations

import re
import sys
import tempfile
from pathlib import Path

REGISTRY_CLAIM = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+"
    r"(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
PAGE_ROOTS = (
    Path("README.md"),
    Path("docs"),
    Path("csharp"),
    Path("vb"),
    Path("java"),
    Path("kotlin"),
    Path("perl"),
    Path("wasm"),
    Path("python"),
    Path("excel"),
)


def check_pages(paths: tuple[Path, ...]) -> list[str]:
    """Return one filename and line number for each stale registry claim."""
    errors = []
    for path in paths:
        if path.is_dir():
            pages = sorted(path.rglob("*.md"))
        elif path.suffix.lower() == ".md":
            pages = [path]
        else:
            pages = []
        for page in pages:
            for number, line in enumerate(page.read_text(encoding="utf-8").splitlines(), 1):
                # Platform rows document unavailable builds and are explicitly retained.
                if line.lstrip().startswith("|"):
                    continue
                if REGISTRY_CLAIM.search(line):
                    errors.append(f"{page}:{number}: registry availability claim: {line.strip()}")
    return errors


def self_test() -> list[str]:
    """Check that a stale registry sentence fails and identifies its page."""
    with tempfile.TemporaryDirectory() as temporary:
        page = Path(temporary) / "README.md"
        page.write_text("The package is not on NuGet yet.\n", encoding="utf-8")
        errors = check_pages((page,))
        if len(errors) != 1 or "README.md:1:" not in errors[0]:
            return [f"stale registry sentence must fail and name its page: {errors}"]
        page.write_text(
            "If the registry does not have this version, build from source.\n",
            encoding="utf-8",
        )
        if check_pages((page,)):
            return ["conditional source-build instruction must pass"]
    return []


def main() -> int:
    """Run the self-test or scan user-facing Markdown pages."""
    if "--self-test" in sys.argv[1:]:
        errors = self_test()
        for error in errors:
            print(f"check_install_texts self-test: {error}", file=sys.stderr)
        if not errors:
            print("check_install_texts: self-test passed")
        return int(bool(errors))

    errors = check_pages(PAGE_ROOTS)
    for error in errors:
        print(f"check_install_texts: {error}", file=sys.stderr)
    if not errors:
        print("check_install_texts: user pages passed")
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
