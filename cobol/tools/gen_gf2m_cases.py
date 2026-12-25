"""Turn the rows of tests/data/rs_gf2m.tsv into number lines for cobol/tests/gf2m.cob.

Usage: python3 -I cobol/tools/gen_gf2m_cases.py <rs_gf2m.tsv> <cases.txt>

Each line is: row kind, m, polynomial, first_root, n, k, then three lists. A list is its length
followed by its items (a scalar is a list of one item, "-" is an empty list). The last list is the
expected result; a decoding failure row has the length -1.
"""

import sys
from pathlib import Path


def numbers(text: str) -> list[int]:
    """Return a list field as its length and items."""
    if text == "-":
        return [0]
    if text == "FAIL":
        return [-1]
    items = [int(x) for x in text.split(",")]
    return [len(items), *items]


def main() -> None:
    """Write the cases file."""
    lines: list[str] = []
    for row in Path(sys.argv[1]).read_text(encoding="utf-8").splitlines():
        if row.startswith(("#", "kind\t")) or not row:
            continue
        f = row.split("\t")
        nums = [int(x) for x in f[1:6]] + numbers(f[6]) + numbers(f[7]) + numbers(f[8])
        lines.append(" ".join([f[0], *map(str, nums)]))
    Path(sys.argv[2]).parent.mkdir(parents=True, exist_ok=True)
    Path(sys.argv[2]).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("cobol gf2m cases: " + str(len(lines)))


if __name__ == "__main__":
    main()
