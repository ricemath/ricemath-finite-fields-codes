"""Turn the rows of tests/fixtures/values.tsv into plain number lines for the COBOL replay program.

Usage: python3 -I cobol/tools/gen_cases.py <values.tsv> <cases.txt> [<more.tsv> ...]

The optional files have the same columns (the number theoretic transform files of tests/data).

Each output line is: C function name, expected kind (0 = success), then the numbers of the
arguments in order (a list is its length followed by its items), then, for a success row, the
numbers of the expected result. The COBOL program knows the shape of each function.
"""

import sys
from pathlib import Path

KINDS = {
    "InvalidInput": 1,
    "BufferTooSmall": 2,
    "NoInverse": 3,
    "NoValue": 4,
    "Overflow": 5,
    "DecodingFailure": 6,
}
WIDE = {
    "sphere_volume",
    "singleton_bound",
    "hamming_bound",
    "gilbert_varshamov_bound",
    "plotkin_bound",
}
MASK = (1 << 64) - 1


def c_name(fixture: str) -> str | None:
    """Return the C function name of a fixture function name, or None if C has none."""
    module, name = fixture.split("::")
    if module == "poly":
        return "poly_" + name
    if module == "ntt":
        return name
    if module in ("ext", "field") and name != "is_prime":
        return None
    return name


def parse_value(text: str) -> list[int]:
    """Return the numbers of one value: a list gives its length and items."""
    if text.startswith("["):
        items = [int(x) for x in text[1:-1].split(",") if x]
        return [len(items), *items]
    if text in ("true", "false"):
        return [1 if text == "true" else 0]
    return [int(text)]


def parse_pairs(text: str) -> list[tuple[str, str]]:
    """Split name=value pairs written with ';' between them."""
    return [(p.split("=", 1)[0], p.split("=", 1)[1]) for p in text.split(";") if p]


def parse_factors(text: str) -> list[int]:
    """Return count, then multiplicity, length and coefficients of each factor."""
    if text == "-" or not text:
        return [0]
    out: list[int] = []
    parts = text.split("|")
    for part in parts:
        body, _, count = part.partition("^")
        coeffs = [int(x) for x in body[1:-1].split(",") if x]
        out += [int(count), len(coeffs), *coeffs]
    return [len(parts), *out]


def expected(name: str, text: str) -> list[int]:
    """Return the expected result numbers of a success row."""
    pairs = parse_pairs(text)
    out: list[int] = []
    if name == "ntt_root":
        return [int(pairs[0][1][1:-1])]
    for key, value in pairs:
        if name == "poly_degree":
            out += [0, 0] if value == "none" else [1, int(value)]
        elif key == "factors":
            out += parse_factors(value)
        elif name in WIDE or name == "krawtchouk":
            out += [int(value) & MASK, int(value) >> 64]
        else:
            out += parse_value(value)
    return out


NTT_ORDER = {
    "ntt": ("p", "data", "root"),
    "intt": ("p", "data", "root"),
    "ntt_root": ("p", "n"),
}


def arguments(name: str, text: str) -> list[int]:
    """Return the argument numbers in the order of the C function."""
    pairs = parse_pairs(text)
    if name in NTT_ORDER:
        by_key = dict(pairs)
        pairs = [(k, by_key[k]) for k in NTT_ORDER[name]]
    args: list[int] = []
    for _, value in pairs:
        args += parse_value(value)
    return args


def main() -> None:
    """Write the cases file."""
    source, target = sys.argv[1], sys.argv[2]
    lines: list[str] = []
    rows: list[str] = []
    for path in (source, *sys.argv[3:]):
        rows += Path(path).read_text(encoding="utf-8").splitlines()
    for row in rows:
        if row.startswith(("#", "function\t")) or not row:
            continue
        fields = row.split("\t")
        name = c_name(fields[0])
        if name is None:
            continue
        args = arguments(name, fields[2])
        kind_text = fields[3]
        kind = 0 if kind_text == "-" else KINDS[kind_text.split(":")[0]]
        numbers = args if kind else args + expected(name, fields[4])
        tail = [] if kind else [str(n) for n in numbers[len(args) :]]
        lines.append(" ".join([name, str(kind), *map(str, args), *tail]))
    Path(target).parent.mkdir(parents=True, exist_ok=True)
    Path(target).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("cobol cases: " + str(len(lines)))


if __name__ == "__main__":
    main()
