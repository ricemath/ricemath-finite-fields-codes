"""Generate exact minimal-polynomial/order rows with independent validation."""

from __future__ import annotations

import argparse
import itertools
import platform
import runpy
from importlib.metadata import PackageNotFoundError, version
from pathlib import Path

ORACLE = runpy.run_path(str(Path(__file__).with_name("formulas.py")))


def mul(a: list[int], b: list[int], p: int, f: list[int]) -> list[int]:
    """Route S: convolution and descending monic reduction, independent of O."""
    m = len(f) - 1
    c = [0] * (2 * m)
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            c[i + j] = (c[i + j] + x * y) % p
    for i in range(len(c) - 1, m - 1, -1):
        for j in range(m):
            c[i - m + j] = (c[i - m + j] - c[i] * f[j]) % p
    return c[:m]


def power(a: list[int], e: int, p: int, f: list[int]) -> list[int]:
    """Route S: binary powers using independent multiplication."""
    b = [1] + [0] * (len(f) - 2)
    while e:
        if e % 2:
            b = mul(b, a, p, f)
        a, e = mul(a, a, p, f), e // 2
    return b


def minimum(a: list[int], p: int, f: list[int]) -> list[int]:
    """Route O: first dependence of powers by augmented Gaussian elimination."""
    m, basis = len(a), {}
    v = [1] + [0] * (len(a) - 1)
    for d in range(m + 1):
        w, g = v[:], [0] * d + [1] + [0] * (m - d)
        for k, (b, h) in sorted(basis.items()):
            c = w[k]
            w = [(x - c * y) % p for x, y in zip(w, b, strict=True)]
            g = [(x - c * y) % p for x, y in zip(g, h, strict=True)]
        if not any(w):
            return g[:d + 1]
        k = next(i for i, c in enumerate(w) if c)
        inv = pow(w[k], -1, p)
        basis[k] = ([c * inv % p for c in w], [c * inv % p for c in g])
        v = ORACLE["ext_mul"](p, f, v, a)
    raise AssertionError


def conjugates(a: list[int], p: int, f: list[int]) -> list[int]:
    """Route S: product over distinct Frobenius conjugates (irreducible moduli)."""
    one = [1] + [0] * (len(a) - 1)
    poly, seen, b = [one], [], a
    while b not in seen:
        seen.append(b)
        out = [[0] * len(a) for _ in range(len(poly) + 1)]
        for i, c in enumerate(poly):
            t = mul(c, b, p, f)
            out[i] = [(x - y) % p for x, y in zip(out[i], t, strict=True)]
            out[i + 1] = [(x + y) % p for x, y in zip(out[i + 1], c, strict=True)]
        poly, b = out, power(b, p, p, f)
    assert all(not any(c[1:]) for c in poly)
    return [c[0] for c in poly]


def search(a: list[int], p: int, f: list[int]) -> list[int]:
    """Route S: enumerate monic annihilators by increasing degree."""
    for d in range(1, len(a) + 1):
        for lower in itertools.product(range(p), repeat=d):
            g, value = [*lower, 1], [0] * len(a)
            for c in reversed(g):
                value = mul(value, a, p, f)
                value[0] = (value[0] + c) % p
            if not any(value):
                return g
    raise AssertionError


def orders(a: list[int], p: int, f: list[int]) -> int:
    """Compare factor stripping (O) with all divisors in increasing order (S)."""
    n, one = p ** len(a) - 1, [1] + [0] * (len(a) - 1)
    if n > 2**64 - 1:
        message = "Overflow"
        raise ORACLE["OracleError"](message)
    assert ORACLE["ext_pow"](p, f, a, n) == power(a, n, p, f)
    if power(a, n, p, f) != one:
        message = "NoValue"
        raise ORACLE["OracleError"](message)
    e, divisors = n, [1]
    for q in ORACLE["prime_factors_big"](n):
        while e % q == 0 and ORACLE["ext_pow"](p, f, a, e // q) == one:
            e //= q
        base, t = divisors[:], n
        while t % q == 0:
            base = [d * q for d in base]
            divisors.extend(base)
            t //= q
    assert e == next(d for d in sorted(divisors) if power(a, d, p, f) == one)
    return e


def main() -> None:
    """Write reproducible rows only after both routes agree."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    try:
        sympy_version = version("sympy")
    except PackageNotFoundError:
        sympy_version = "not installed (unused)"
    fields = [(2, [1, 1, 0, 0, 1]), (2, [1, 1, 0, 1, 1, 0, 0, 0, 1]),
              (3, ORACLE["first_irreducible"](5, 3)), (7, ORACLE["first_irreducible"](3, 7)),
              (2, [1, 0, 1, 1, 0, 0, 0, 1] + [0] * 24 + [1]),
              (2**31 - 1, [1, 0, 1]), (2, [0, 0, 1]),
              (2**31 - 1, ORACLE["first_irreducible"](3, 2**31 - 1)), (2, [0, 1])]
    rows = [(f"# generator: gen_ext_minpoly.py; python: {platform.python_version()}; "
            f"sympy: {sympy_version}; date: {args.date}"),
            "function\tcase\targs\terror\tout\troutes"]
    for index, (p, f) in enumerate(fields):
        m = len(f) - 1
        elements = [[0] * m, [1] + [0] * (m - 1), [0, 1] + [0] * (m - 2)]
        elements = [a[:m] for a in elements]
        subdegree = m // 2 if m > 1 and m % 2 == 0 else 1
        elements += [[1] * m,
                     power(elements[2], (p**m - 1) // (p**subdegree - 1), p, f)]
        for j, a in enumerate([*elements, [], [p] + [0] * (m - 1)]):
            for name in ("min_poly", "order"):
                error, out, routes = "-", "-", "O,S"
                try:
                    ORACLE["ext_elem"]("a", a, p, m)
                    if name == "order":
                        out = f"value={orders(a, p, f)}"
                    else:
                        g = minimum(a, p, f)
                        check = conjugates if ORACLE["rabin_irreducible"](f, p) else search
                        s = check(a, p, f)
                        assert g == s
                        if p**m <= 4096:
                            assert g == search(a, p, f)
                        out = "out=" + str(g).replace(" ", "")
                except ORACLE["OracleError"] as exc:
                    error = str(exc)
                    routes = "O" if error != "NoValue" else routes
                text = f"p={p};modulus={f};a={a}".replace(" ", "")
                rows.append(f"ext::{name}\t{index}-{j}\t{text}\t{error}\t{out}\t{routes}")
    rows.append("ext::min_poly\tshort\tp=2;modulus=[1,1,1];a=[0,1];room=2"
                "\tBufferTooSmall:out\t-\tO")
    Path("tests/data").mkdir(exist_ok=True)
    Path("tests/data/ext_minpoly.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
