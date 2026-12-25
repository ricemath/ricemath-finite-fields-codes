"""Generate rows for `ntt_root` and `convolve_cyclic_mod` with exact Python integers.

The root is the smallest primitive root of the field raised to (p - 1) / n, found by testing every
prime factor of p - 1. The cyclic product is the double sum with the index taken modulo n.
"""

from __future__ import annotations

import argparse
import platform
from pathlib import Path

BIG = 3489660929  # 13 * 2^28 + 1


def is_prime(n: int) -> bool:
    """Return whether n is prime, by trial division."""
    if n < 2:
        return False
    d = 2
    while d * d <= n:
        if n % d == 0:
            return False
        d += 1
    return True


def prime_factors(n: int) -> list[int]:
    """Return the distinct prime factors of n."""
    out, d = [], 2
    while d * d <= n:
        if n % d == 0:
            out.append(d)
            while n % d == 0:
                n //= d
        d += 1
    return out + ([n] if n > 1 else [])


def primitive_root(p: int) -> int:
    """Return the smallest g whose order is p - 1."""
    fs = prime_factors(p - 1)
    return next(g for g in range(1, p) if all(pow(g, (p - 1) // q, p) != 1 for q in fs))


def cyclic(a: list[int], b: list[int], p: int) -> list[int]:
    """Return the cyclic product of two equal-length lists as a double sum."""
    n = len(a)
    out = [0] * n
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            out[(i + j) % n] = (out[(i + j) % n] + x * y) % p
    return out


def text(**kv: object) -> str:
    """Join arguments in the row form."""
    return ";".join(f"{k}={v}" for k, v in kv.items()).replace(" ", "")


def main() -> None:
    """Write the rows."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    assert is_prime(BIG)
    rows = [f"# generator: gen_ntt_more.py; python: {platform.python_version()}; date: {args.date}",
            "function\tcase\targs\terror\tout\troutes"]

    def add(fn: str, case: str, a: str, error: str = "-", out: list[int] | None = None) -> None:
        shown = "-" if out is None else "out=" + str(out).replace(" ", "")
        rows.append(f"ntt::{fn}\t{case}\t{a}\t{error}\t{shown}\tD")

    for p, lengths in ((17, (1, 2, 4, 8, 16)), (97, (1, 2, 8, 32)), (998244353, (1, 4, 16)),
                       (BIG, (1, 2, 8)), (4294967291, (1, 2))):
        g = primitive_root(p)
        for n in lengths:
            add("ntt_root", f"{p}-{n}", text(p=p, n=n), out=[pow(g, (p - 1) // n, p)])
        for n in lengths:
            sets = {"small": ([(i * 5 + 1) % p for i in range(n)],
                              [(i * 3 + 2) % p for i in range(n)]),
                    "max": ([p - 1] * n, [p - 1] * n), "zero": ([0] * n, [0] * n),
                    "unit": ([1] + [0] * (n - 1), [(i * 7 + 4) % p for i in range(n)])}
            for name, (a, b) in sets.items():
                add("convolve_cyclic_mod", f"{p}-{n}-{name}", text(p=p, a=a, b=b),
                    out=cyclic(a, b, p))
    add("ntt_root", "err-n-three", text(p=17, n=3), "InvalidInput:n")
    add("ntt_root", "err-n-zero", text(p=17, n=0), "InvalidInput:n")
    add("ntt_root", "err-n-no-divide", text(p=17, n=32), "InvalidInput:n")
    add("ntt_root", "err-prime", text(p=15, n=2), "InvalidInput:p")
    add("convolve_cyclic_mod", "err-length3", text(p=17, a=[1, 2, 3], b=[1, 2, 3]),
        "InvalidInput:a")
    add("convolve_cyclic_mod", "err-a-empty", text(p=17, a=[], b=[]), "InvalidInput:a")
    add("convolve_cyclic_mod", "err-length-differs", text(p=17, a=[1, 2], b=[1, 2, 3, 4]),
        "InvalidInput:b")
    add("convolve_cyclic_mod", "err-prime", text(p=15, a=[1], b=[1]), "InvalidInput:p")
    Path("tests/data").mkdir(exist_ok=True)
    Path("tests/data/ntt_more.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
