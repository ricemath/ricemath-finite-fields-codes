"""Generate exact Reed-Solomon rows over GF(2^m); shares no code with the crate.

Field arithmetic here is a log/antilog table built from the polynomial. Encoding is long
division of polynomials, syndromes are direct evaluation, and decoding rows are made by
construction (a code word plus errors within the limit) or by exhaustive codeword search on
small codes.
"""

from __future__ import annotations

import argparse
import itertools
import platform
import random
from pathlib import Path


class Field:
    """GF(2^m) from the table of powers of x."""

    def __init__(self, m: int, poly: int) -> None:
        self.m, self.poly, self.n = m, poly, (1 << m) - 1
        self.exp, self.log = [0] * (2 * self.n), [0] * (1 << m)
        v = 1
        seen = set()
        for i in range(self.n):
            assert v not in seen, "x is not primitive"
            seen.add(v)
            self.exp[i] = self.exp[i + self.n] = v
            self.log[v] = i
            v <<= 1
            if v >> m:
                v ^= poly
        assert v == 1, "x is not primitive"

    def mul(self, a: int, b: int) -> int:
        return 0 if a == 0 or b == 0 else self.exp[self.log[a] + self.log[b]]

    def inv(self, a: int) -> int:
        return self.exp[self.n - self.log[a]]

    def pw(self, a: int, e: int) -> int:
        return 1 if e == 0 else (0 if a == 0 else self.exp[self.log[a] * e % self.n])


def generator(f: Field, parity: int, fr: int) -> list[int]:
    g = [1]
    for i in range(parity):
        r = f.exp[(fr + i) % f.n]
        h = [0] * (len(g) + 1)
        for j, c in enumerate(g):
            h[j + 1] ^= c
            h[j] ^= f.mul(r, c)
        g = h
    return g


def encode(f: Field, n: int, k: int, fr: int, msg: list[int]) -> list[int]:
    parity = n - k
    g = generator(f, parity, fr)
    rem = [0] * parity + list(msg)
    for i in range(n - 1, parity - 1, -1):
        c = rem[i]
        if c:
            for j, gj in enumerate(g):
                rem[i - parity + j] ^= f.mul(c, gj)
    return rem[:parity] + list(msg)


def syndromes(f: Field, n: int, k: int, fr: int, word: list[int]) -> list[int]:
    out = []
    for i in range(n - k):
        x = f.exp[(fr + i) % f.n]
        acc = 0
        for j, c in enumerate(word):
            acc ^= f.mul(c, f.pw(x, j))
        out.append(acc)
    return out


def lst(x: list[int]) -> str:
    return ",".join(map(str, x)) if x else "-"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rng = random.Random(20261224)
    rows: list[str] = []

    def row(
        kind: str, f: Field, fr: int, n: int, k: int, a: str, b: str, out: str
    ) -> None:
        rows.append(
            "\t".join([kind, str(f.m), str(f.poly), str(fr), str(n), str(k), a, b, out])
        )

    fields = {2: 0x7, 3: 0xB, 4: 0x13, 5: 0x25, 8: 0x11D, 12: 0x1053, 16: 0x1100B}
    for m, poly in fields.items():
        f = Field(m, poly)
        for _ in range(12):
            a, b = rng.randrange(1 << m), rng.randrange(1, 1 << m)
            row("mul", f, 0, 0, 0, str(a), str(b), str(f.mul(a, b)))
            row("inv", f, 0, 0, 0, str(b), "-", str(f.inv(b)))
            e = rng.randrange(1 << 20)
            row("pow", f, 0, 0, 0, str(a), str(e), str(f.pw(a, e)))
    # Primitive and non-primitive polynomials for m = 8 (0x11B is irreducible, x has order 51).
    for m, poly, ok in (
        (8, 0x11D, 1),
        (8, 0x11B, 0),
        (4, 0x13, 1),
        (4, 0x1F, 0),
        (4, 0x15, 0),
    ):
        try:
            Field(m, poly)
            found = 1
        except AssertionError:
            found = 0
        assert found == ok
        rows.append(
            "\t".join(["prim", str(m), str(poly), "0", "0", "0", "-", "-", str(found)])
        )
    for m, n, k in (
        (4, 15, 11),
        (4, 9, 5),
        (8, 255, 239),
        (8, 100, 90),
        (8, 20, 4),
        (3, 7, 3),
    ):
        f = Field(m, fields[m])
        for fr in (0, 1, 3):
            row("gen", f, fr, n, k, "-", "-", lst(generator(f, n - k, fr)))
            for _ in range(3 if n < 100 else 1):
                msg = [rng.randrange(1 << m) for _ in range(k)]
                word = encode(f, n, k, fr, msg)
                row("enc", f, fr, n, k, lst(msg), "-", lst(word))
                bad = list(word)
                for pos in rng.sample(range(n), 2):
                    bad[pos] ^= rng.randrange(1, 1 << m)
                row("syn", f, fr, n, k, lst(bad), "-", lst(syndromes(f, n, k, fr, bad)))
                for v in range((n - k) // 2 + 1):
                    for e in range(0, n - k - 2 * v + 1, max(1, (n - k) // 2)):
                        places = rng.sample(range(n), v + e)
                        bad = list(word)
                        for pos in places[:v]:
                            bad[pos] ^= rng.randrange(1, 1 << m)
                        for pos in places[v:]:
                            bad[pos] = rng.randrange(1 << m)
                        row(
                            "dec",
                            f,
                            fr,
                            n,
                            k,
                            lst(bad),
                            lst(sorted(places[v:])),
                            lst(word),
                        )
    # Exhaustive codeword search: unique codeword within 2v + e <= parity, else failure.
    for m, n, k in ((2, 3, 1), (3, 7, 3), (3, 6, 2)):
        f = Field(m, fields[m])
        for fr in (0, 1):
            book = [
                encode(f, n, k, fr, list(msg))
                for msg in itertools.product(range(1 << m), repeat=k)
            ]
            for _ in range(150):
                word = [rng.randrange(1 << m) for _ in range(n)]
                erased = sorted(rng.sample(range(n), rng.randrange(0, n - k + 1)))
                hits = [
                    c
                    for c in book
                    if 2
                    * sum(
                        a != b
                        for i, (a, b) in enumerate(zip(c, word))
                        if i not in erased
                    )
                    + len(erased)
                    <= n - k
                ]
                assert len(hits) <= 1
                row(
                    "dec",
                    f,
                    fr,
                    n,
                    k,
                    lst(word),
                    lst(erased),
                    lst(hits[0]) if hits else "FAIL",
                )
    header = f"# generator: tools/oracle/gen_rs_gf2m.py\n# python: {platform.python_version()}; date: {date}\n"
    path = Path(__file__).resolve().parents[2] / "tests/data/rs_gf2m.tsv"
    path.write_text(
        header
        + "kind\tm\tpoly\tfirst_root\tn\tk\ta\tb\tout\n"
        + "\n".join(rows)
        + "\n",
        encoding="utf-8",
    )
    print(f"wrote {len(rows)} rows")


if __name__ == "__main__":
    main()
