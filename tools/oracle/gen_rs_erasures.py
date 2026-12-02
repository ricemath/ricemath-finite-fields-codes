"""Generate exact errors-and-erasures rows, checking independent codewords/search."""

from __future__ import annotations

import argparse
import importlib.metadata
import itertools
import platform
import sys
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import brute as search
import formulas as oracle


@dataclass
class Case:
    """One decoder input, including output capacity."""

    p: int
    n: int
    k: int
    alpha: int
    word: list[int]
    erased: list[int]
    room: int = 66


def decode(c: Case) -> list[int]:
    """Route O: modified syndromes, locator, Chien search, Forney and check."""
    oracle.rs_check(c.p, c.n, c.k, c.alpha)
    if len(c.word) != c.n or any(x >= c.p for x in c.word):
        msg = "word"
        raise oracle.bad(msg)
    if c.room < c.n:
        msg = "BufferTooSmall:out"
        raise oracle.OracleError(msg)
    f, count = len(c.erased), c.n - c.k
    if f > count or len(set(c.erased)) != f or any(i >= c.n for i in c.erased):
        msg = "erasures"
        raise oracle.bad(msg)
    syndrome = oracle.rs_syndromes(c.p, c.n, c.k, c.alpha, c.word)
    gamma = [1]
    for i in c.erased:
        gamma = oracle.pmul(gamma, [1, -pow(c.alpha, i, c.p) % c.p], c.p)
    modified = oracle.pad(oracle.pmul(syndrome, gamma, c.p), count)[f:count]
    unknown, length = oracle.berlekamp_massey(modified, c.p)
    lam = oracle.pmul(gamma, unknown, c.p)
    if 2 * length + f > count or len(lam) != length + f + 1:
        msg = "DecodingFailure"
        raise oracle.OracleError(msg)
    omega = oracle.pmul(syndrome, lam, c.p)[:count]
    derivative = oracle.pderiv(lam, c.p)
    result, roots = list(c.word), 0
    for i in range(c.n):
        root = pow(c.alpha, (-i) % c.n, c.p)
        if oracle.peval(lam, root, c.p) == 0:
            roots += 1
            denominator = oracle.peval(derivative, root, c.p)
            if denominator == 0:
                msg = "DecodingFailure"
                raise oracle.OracleError(msg)
            result[i] = (result[i] + oracle.peval(omega, root, c.p)
                         * pow(denominator, c.p - 2, c.p)) % c.p
    errors = sum(a != b and i not in c.erased
                 for i, (a, b) in enumerate(zip(result, c.word, strict=True)))
    if (roots != length + f or 2 * errors + f > count
            or any(oracle.rs_syndromes(c.p, c.n, c.k, c.alpha, result))):
        msg = "DecodingFailure"
        raise oracle.OracleError(msg)
    return result


def brute(c: Case) -> list[int] | None:
    """Route S searches every codeword, without a locator or syndromes."""
    for message in itertools.product(range(c.p), repeat=c.k):
        code = search.rs_encode(c.p, c.n, c.k, c.alpha, list(message))
        errors = sum(x != y and i not in c.erased
                     for i, (x, y) in enumerate(zip(code, c.word, strict=True)))
        if 2 * errors + len(c.erased) <= c.n - c.k:
            return code
    return None


def row(c: Case, expected: list[int] | None, label: str) -> str:
    """Compare routes before serializing a row in values.tsv format."""
    try:
        result, error = decode(c), "-"
    except oracle.OracleError as exc:
        result, error = None, str(exc)
    valid = error in {"-", "DecodingFailure"}
    if valid and c.p**c.k <= 200:
        expected = brute(c)
    if valid:
        assert result == expected, (c, result, expected)
    routes = "O,S" if valid else "O"
    assert result is None or len(routes.split(",")) >= 2
    args = (f"p={c.p};n={c.n};k={c.k};alpha={c.alpha};word={c.word};"
            f"erasures={c.erased};room={c.room}").replace(" ", "")
    changed = sum(a != b for a, b in zip(result or [], c.word, strict=False))
    out = f"out={result};errors={changed}".replace(" ", "") if result is not None else "-"
    return f"rs_decode::rs_decode_erasures\t{label}\t{args}\t{error}\t{out}\t{routes}"


def main() -> None:
    """Write deterministic boundary, search and invalid-input rows."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rows = []
    try:
        sympy_version = importlib.metadata.version("sympy")
    except importlib.metadata.PackageNotFoundError:
        sympy_version = "not installed (unused)"
    for p, n, k in ((7, 6, 2), (11, 10, 4), (13, 12, 6), (17, 16, 10), (257, 64, 56)):
        alpha = next(a for a in range(1, p) if search.order(a, p) == n)
        original = search.rs_encode(p, n, k, alpha, list(range(1, k + 1)))
        for f in range(n - k + 1):
            for right in ((False, True) if f in (0, n - k) else (f % 2 == 0,)):
                word = list(original)
                positions = [(n - 1 + 5 * i) % n for i in range(n)]
                # A permutation also when 5 divides n.
                positions = list(dict.fromkeys(positions + list(range(n))))
                erased = positions[:f]
                for i in erased + positions[f:f + (n - k - f) // 2]:
                    if i not in erased or not right:
                        word[i] = (word[i] + i + 1) % p
                rows.append(row(Case(p, n, k, alpha, word, erased), original, f"p{p}-f{f}-{right}"))
    for word in itertools.islice(itertools.product(range(7), repeat=3), 0, 343, 100):
        rows.extend(row(Case(7, 3, 1, 2, list(word), erased), None, f"search-{word}-{erased}")
                    for erased in ([], [2]))
    for f in (61, 62, 63):
        original = search.rs_encode(257, 64, 1, 81, [3])
        word = [(x + i + 1) % 257 if i < f + (63 - f) // 2 else x
                for i, x in enumerate(original)]
        rows.append(row(Case(257, 64, 1, 81, word, list(range(f))), original, f"max-f{f}"))
    base = Case(7, 6, 2, 3, [0] * 6, [])
    for key, value in (("n", 1), ("k", 6), ("alpha", 0), ("alpha", 2),
                       ("word", [0]), ("word", [7] * 6), ("room", 5),
                       ("erased", [0, 0]), ("erased", [6]), ("erased", list(range(5)))):
        invalid = Case(**(vars(base) | {key: value}))
        rows.append(row(invalid, None, f"invalid-{key}-{value}"))
    header = (f"# generator: tools/oracle/gen_rs_erasures.py\n# python: {platform.python_version()}"
              f"; sympy: {sympy_version}; date: {date}\n")
    path = Path(__file__).resolve().parents[2] / "tests/data/rs_erasures.tsv"
    path.parent.mkdir(exist_ok=True)
    path.write_text(header + "function\tcase\targs\terror\tout\troutes\n"
                    + "\n".join(rows) + "\n", encoding="utf-8")
    print(f"wrote {len(rows)} rows")


if __name__ == "__main__":
    main()
