"""Generate number-theoretic transform rows from the definition, with exact Python integers.

Every value is a direct sum: A[k] = sum of a[j] * w^(j*k) mod p, the inverse with w^-1 and a factor
of n^-1, and the product of two polynomials as a double sum. No fast transform is used.
"""

from __future__ import annotations

import argparse
import platform
from pathlib import Path


def is_prime(n: int) -> bool:
    """Trial division, enough for 32-bit values."""
    return n > 1 and all(n % d for d in range(2, int(n**0.5) + 1))


def order(w: int, p: int, limit: int) -> int:
    """Return the multiplicative order of w by repeated multiplication, or 0 above limit."""
    x, k = w % p, 1
    while x != 1:
        if k >= limit:
            return 0
        x, k = x * w % p, k + 1
    return k


def root_of(p: int, n: int) -> int:
    """Return an element of exact order n: a power of a small base, tested step by step."""
    for base in range(2, p):
        w = pow(base, (p - 1) // n, p)
        if order(w, p, n) == n:
            return w
    raise AssertionError


def dft(a: list[int], w: int, p: int) -> list[int]:
    """Return the transform by the definition as a direct sum."""
    n = len(a)
    return [sum(a[j] * pow(w, j * k, p) for j in range(n)) % p for k in range(n)]


def idft(a: list[int], w: int, p: int) -> list[int]:
    """Inverse: the sum with the inverse root, times the inverse of n."""
    inv_n = pow(len(a), -1, p)
    return [x * inv_n % p for x in dft(a, pow(w, -1, p), p)]


def conv(a: list[int], b: list[int], p: int) -> list[int]:
    """Product of two polynomials as a double sum."""
    out = [0] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            out[i + j] += x * y
    return [c % p for c in out]


def text(**kv: object) -> str:
    """Join arguments in the row form."""
    return ";".join(f"{k}={v}" for k, v in kv.items()).replace(" ", "")


def main() -> None:
    """Write the rows."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    big = 3489660929  # 13 * 2^28 + 1
    assert is_prime(big)
    assert is_prime(4294967291)
    rows = [f"# generator: gen_ntt.py; python: {platform.python_version()}; date: {args.date}",
            "function\tcase\targs\terror\tout\troutes"]

    def add(fn: str, case: str, a: str, error: str = "-", out: list[int] | None = None) -> None:
        shown = "-" if out is None else "out=" + str(out).replace(" ", "")
        rows.append(f"ntt::{fn}\t{case}\t{a}\t{error}\t{shown}\tD")

    for p, lengths in ((17, (1, 2, 4, 8, 16)), (97, (1, 2, 8, 32)), (998244353, (1, 4, 16)),
                       (big, (1, 2, 8)), (4294967291, (1, 2))):
        for n in lengths:
            w = root_of(p, n)
            sets = {"small": [(i * 7 + 3) % p for i in range(n)], "zero": [0] * n,
                    "max": [p - 1] * n, "unit": [1] + [0] * (n - 1),
                    "mixed": [0 if i % 2 else p - 1 for i in range(n)]}
            for name, d in sets.items():
                t = dft(d, w, p)
                add("ntt", f"{p}-{n}-{name}", text(p=p, root=w, data=d), out=t)
                add("intt", f"{p}-{n}-{name}", text(p=p, root=w, data=t), out=d)
                assert idft(t, w, p) == d
    for p, la, lb in ((17, 1, 1), (17, 2, 3), (17, 5, 4), (97, 9, 8), (998244353, 6, 5),
                      (big, 3, 4), (4294967291, 1, 2), (4294967291, 1, 1)):
        for name, f in (("small", lambda i, p=p: (i * 5 + 1) % p), ("max", lambda _i, p=p: p - 1),
                        ("zero", lambda _i: 0)):
            a, b = [f(i) for i in range(la)], [f(i + 3) for i in range(lb)]
            add("convolve_mod", f"{p}-{la}-{lb}-{name}", text(p=p, a=a, b=b), out=conv(a, b, p))
    # Error cases.
    bad = "InvalidInput:data"
    add("ntt", "err-empty", text(p=17, root=1, data=[]), bad)
    add("ntt", "err-length3", text(p=17, root=4, data=[1, 2, 3]), bad)
    add("ntt", "err-length-no-divide", text(p=17, root=4, data=[0] * 32), bad)
    add("ntt", "err-value", text(p=17, root=4, data=[1, 2, 3, 17]), bad)
    add("ntt", "err-root-order", text(p=17, root=2, data=[1, 2, 3, 4]), "InvalidInput:root")
    add("ntt", "err-root-big", text(p=17, root=21, data=[1, 2, 3, 4]), "InvalidInput:root")
    add("ntt", "err-root-one", text(p=17, root=2, data=[5]), "InvalidInput:root")
    add("ntt", "err-prime", text(p=15, root=4, data=[1, 2, 3, 4]), "InvalidInput:p")
    add("intt", "err-empty", text(p=17, root=1, data=[]), bad)
    add("intt", "err-length3", text(p=17, root=4, data=[1, 2, 3]), bad)
    add("intt", "err-value", text(p=17, root=4, data=[1, 2, 3, 17]), bad)
    add("intt", "err-root-order", text(p=17, root=2, data=[1, 2, 3, 4]), "InvalidInput:root")
    add("intt", "err-prime", text(p=15, root=4, data=[1, 2, 3, 4]), "InvalidInput:p")
    add("convolve_mod", "err-a-empty", text(p=17, a=[], b=[1]), "InvalidInput:a")
    add("convolve_mod", "err-b-empty", text(p=17, a=[1], b=[]), "InvalidInput:b")
    add("convolve_mod", "err-a-value", text(p=17, a=[17], b=[1]), "InvalidInput:a")
    add("convolve_mod", "err-b-value", text(p=17, a=[1], b=[1, 17]), "InvalidInput:b")
    add("convolve_mod", "err-length", text(p=17, a=[1] * 17, b=[1] * 16), "InvalidInput:n")
    add("convolve_mod", "err-prime", text(p=15, a=[1], b=[1]), "InvalidInput:p")
    Path("tests/data").mkdir(exist_ok=True)
    Path("tests/data/ntt.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
