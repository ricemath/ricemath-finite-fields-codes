"""Fail when a function of the C header is not in the COBOL folder.

Usage: python3 -I cobol/tools/check_coverage.py <header> <cobol folder>

A function is covered when `cobol/README.md` has a section `### `name`` and a program under
`tests/` or `examples/` calls it with CALL STATIC. EXCEPTIONS maps a name to its reason.
"""

import importlib.util
import sys
from pathlib import Path

PREFIX = "rm_finitefieldscodes_"
# Functions with a fixed text result and no arguments to check; each has a reason.
EXCEPTIONS: dict[str, str] = {}


def header_names(header: Path) -> list[str]:
    """Return the function names of the header without the prefix (shared with the XLL check)."""
    path = Path(__file__).resolve().parents[2] / "excel-xll" / "tests" / "check_coverage.py"
    spec = importlib.util.spec_from_file_location("xll_check_coverage", path)
    if spec is None or spec.loader is None:
        message = f"cannot load {path}"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.header_names(header)


def main() -> int:
    """Print each missing function and return the number of problems."""
    header, folder = Path(sys.argv[1]), Path(sys.argv[2])
    page = (folder / "README.md").read_text(encoding="utf-8")
    code = "".join(
        p.read_text(encoding="utf-8")
        for sub in ("tests", "examples")
        for p in sorted((folder / sub).glob("*.cob"))
    )
    problems = 0
    for name in header_names(header):
        if name in EXCEPTIONS:
            continue
        if f"### `{name}`" not in page:
            print(f"COBOL coverage: no page section for {name}")
            problems += 1
        if f'"{PREFIX}{name}"' not in code:
            print(f"COBOL coverage: no program calls {name}")
            problems += 1
    print(f"COBOL coverage: {problems} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
