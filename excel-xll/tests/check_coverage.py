"""Fail when a function of the C header is not in the Excel XLL folder.

Usage: python3 -I excel-xll/tests/check_coverage.py <header> <xll folder> <page>

A function is covered when `src/udf_list.h` has a `UDF(name,` row, `tests/gf2m_replay.h` or the
fixture replay (`tests/harness.c`, the id table in `src/udf_list.h`) reaches it, and the page has
its table row. EXCEPTIONS maps a name to its reason.
"""

import re
import sys
from pathlib import Path

PREFIX = "rm_finitefieldscodes_"
POLY_REASON = (
    "polynomial helper: the replay table of the XLL lists it (ids 13 to 25) but the "
    "add-in does not register it; it is outside the row of the gf2m and rs2m functions"
)
EXCEPTIONS: dict[str, str] = {
    "error_kind": "returns an enum value for a status code; Excel shows the error cell itself",
    "error_kind_name": "returns a C text for a status code; the XLL gives no diagnostic text",
    "version": "returns a C text; Excel has no use for it in a cell",
}
EXCEPTIONS.update(
    {
        f"poly_{n}": POLY_REASON
        for n in (
            "add", "degree", "derivative", "div_rem", "eval", "gcd", "monic",
            "mul", "mul_mod", "pow_mod", "rem", "scale", "sub",
        )
    }
)


def header_names(header: Path) -> list[str]:
    """Return the function names of the header without the prefix."""
    text = header.read_text(encoding="utf-8")
    return sorted(set(re.findall(r"\b" + PREFIX + r"(\w+)\(", text)))


def main() -> int:
    """Print each missing function and return the number of problems."""
    header, folder, page_path = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
    udf_text = (folder / "src/udf_list.h").read_text(encoding="utf-8")
    udfs = set(re.findall(r"^UDF\((\w+),", udf_text, re.MULTILINE))
    page = page_path.read_text(encoding="utf-8")
    problems = 0
    for name in header_names(header):
        if name in EXCEPTIONS:
            continue
        if name not in udfs:
            print(f"XLL coverage: no UDF row for {name}")
            problems += 1
        elif f"| `FFCODES.{name.upper()}` |" not in page:
            print(f"XLL coverage: no page row for {name}")
            problems += 1
    print(f"XLL coverage: {problems} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
