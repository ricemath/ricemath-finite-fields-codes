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
from pathlib import Path
from typing import NamedTuple

FIELDS = {2: 0x7, 3: 0xB, 4: 0x13, 5: 0x25, 8: 0x11D, 12: 0x1053, 16: 0x1100B}


class Rng:
    """A small linear congruential generator: fixed seed, same rows on every run."""

    def __init__(self, seed: int) -> None:
        """Start from the seed."""
        self.state = seed

    def randrange(self, low: int, high: int | None = None) -> int:
        """Return an integer in low..high-1 (or 0..low-1)."""
        lo, hi = (0, low) if high is None else (low, high)
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % (
            1 << 64
        )
        return lo + (self.state >> 20) % (hi - lo)

    def sample(self, pool: range, count: int) -> list[int]:
        """Return count distinct members of the pool, in random order."""
        left = list(pool)
        return [left.pop(self.randrange(len(left))) for _ in range(count)]


class Field:
    """GF(2^m) from the table of powers of x."""

    def __init__(self, m: int, poly: int) -> None:
        """Build the tables; fail when x is not primitive for the polynomial."""
        self.m, self.poly, self.n = m, poly, (1 << m) - 1
        self.exp, self.log = [0] * (2 * self.n), [0] * (1 << m)
        v, seen = 1, set()
        for i in range(self.n):
            if v in seen:
                msg = "x is not primitive"
                raise AssertionError(msg)
            seen.add(v)
            self.exp[i] = self.exp[i + self.n] = v
            self.log[v] = i
            v <<= 1
            if v >> m:
                v ^= poly
        if v != 1:
            msg = "x is not primitive"
            raise AssertionError(msg)

    def mul(self, a: int, b: int) -> int:
        """Product of two elements."""
        return 0 if 0 in (a, b) else self.exp[self.log[a] + self.log[b]]

    def inv(self, a: int) -> int:
        """Inverse of a nonzero element."""
        return self.exp[self.n - self.log[a]]

    def pw(self, a: int, e: int) -> int:
        """Power, with 0^0 = 1."""
        return 1 if e == 0 else (0 if a == 0 else self.exp[self.log[a] * e % self.n])


class Code(NamedTuple):
    """A code: field, first root, length and dimension."""

    f: Field
    fr: int
    n: int
    k: int


def generator(c: Code) -> list[int]:
    """Return the monic generator polynomial, lowest coefficient first."""
    g = [1]
    for i in range(c.n - c.k):
        r = c.f.exp[(c.fr + i) % c.f.n]
        h = [0] * (len(g) + 1)
        for j, x in enumerate(g):
            h[j + 1] ^= x
            h[j] ^= c.f.mul(r, x)
        g = h
    return g


def encode(c: Code, msg: list[int]) -> list[int]:
    """Systematic code word: parity first, by long division."""
    parity = c.n - c.k
    g = generator(c)
    rem = [0] * parity + msg.copy()
    for i in range(c.n - 1, parity - 1, -1):
        if rem[i]:
            for j, gj in enumerate(g):
                rem[i - parity + j] ^= c.f.mul(rem[i], gj)
    return rem[:parity] + msg.copy()


def syndromes(c: Code, word: list[int]) -> list[int]:
    """Direct evaluation of the word at the roots."""
    out = []
    for i in range(c.n - c.k):
        x = c.f.exp[(c.fr + i) % c.f.n]
        acc = 0
        for j, x_j in enumerate(word):
            acc ^= c.f.mul(x_j, c.f.pw(x, j))
        out.append(acc)
    return out


def lst(x: list[int]) -> str:
    """Write a list as comma separated numbers, or a dash."""
    return ",".join(map(str, x)) if x else "-"


def line(kind: str, c: Code, cols: tuple[str, str, str]) -> str:
    """One tab separated row."""
    head = [kind, c.f.m, c.f.poly, c.fr, c.n, c.k]
    return "\t".join([*map(str, head), *cols])


def field_rows(rng: Rng) -> list[str]:
    """Products, inverses, powers and primitivity checks."""
    rows = []
    for m, poly in FIELDS.items():
        c = Code(Field(m, poly), 0, 0, 0)
        for _ in range(12):
            a, b = rng.randrange(1 << m), rng.randrange(1, 1 << m)
            e = rng.randrange(1 << 20)
            rows.extend((
                line("mul", c, (str(a), str(b), str(c.f.mul(a, b)))),
                line("inv", c, (str(b), "-", str(c.f.inv(b)))),
            ))
            rows.append(line("pow", c, (str(a), str(e), str(c.f.pw(a, e)))))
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
        if found != ok:
            msg = "primitivity"
            raise AssertionError(msg)
        rows.append(
            "\t".join(["prim", str(m), str(poly), "0", "0", "0", "-", "-", str(found)])
        )
    return rows


def damage(rng: Rng, c: Code, word: list[int], count: tuple[int, int]) -> list[str]:
    """Return a decoding row with (errors, erasures) put on random places."""
    v, e = count
    places = rng.sample(range(c.n), v + e)
    bad = word.copy()
    for pos in places[:v]:
        bad[pos] ^= rng.randrange(1, 1 << c.f.m)
    for pos in places[v:]:
        bad[pos] = rng.randrange(1 << c.f.m)
    return [line("dec", c, (lst(bad), lst(sorted(places[v:])), lst(word)))]


def code_rows(rng: Rng) -> list[str]:
    """Return generator, encoder, syndrome and decoder rows built by construction."""
    rows = []
    shapes = (
        (4, 15, 11),
        (4, 9, 5),
        (8, 255, 239),
        (8, 100, 90),
        (8, 20, 4),
        (3, 7, 3),
    )
    for m, n, k in shapes:
        for fr in (0, 1, 3):
            c = Code(Field(m, FIELDS[m]), fr, n, k)
            rows.append(line("gen", c, ("-", "-", lst(generator(c)))))
            for _ in range(3 if n < 100 else 1):
                msg = [rng.randrange(1 << m) for _ in range(k)]
                word = encode(c, msg)
                rows.append(line("enc", c, (lst(msg), "-", lst(word))))
                bad = word.copy()
                for pos in rng.sample(range(n), 2):
                    bad[pos] ^= rng.randrange(1, 1 << m)
                rows.append(line("syn", c, (lst(bad), "-", lst(syndromes(c, bad)))))
                step = max(1, (n - k) // 2)
                for v in range((n - k) // 2 + 1):
                    for e in range(0, n - k - 2 * v + 1, step):
                        rows += damage(rng, c, word, (v, e))
    return rows


def search_rows(rng: Rng) -> list[str]:
    """Exhaustive codeword search: the unique code word within 2v + e <= parity, else FAIL."""
    rows = []
    for m, n, k in ((2, 3, 1), (3, 7, 3), (3, 6, 2)):
        for fr in (0, 1):
            c = Code(Field(m, FIELDS[m]), fr, n, k)
            book = [
                encode(c, list(x)) for x in itertools.product(range(1 << m), repeat=k)
            ]
            for _ in range(150):
                word = [rng.randrange(1 << m) for _ in range(n)]
                erased = sorted(rng.sample(range(n), rng.randrange(0, n - k + 1)))
                hits = [
                    w
                    for w in book
                    if 2
                    * sum(
                        a != b
                        for i, (a, b) in enumerate(zip(w, word, strict=True))
                        if i not in erased
                    )
                    + len(erased)
                    <= n - k
                ]
                if len(hits) > 1:
                    msg = "two code words in reach"
                    raise AssertionError(msg)
                out = lst(hits[0]) if hits else "FAIL"
                rows.append(line("dec", c, (lst(word), lst(erased), out)))
    return rows


def main() -> None:
    """Write the rows to tests/data/rs_gf2m.tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rng = Rng(20261224)
    rows = field_rows(rng) + code_rows(rng) + search_rows(rng)
    header = (
        f"# generator: tools/oracle/gen_rs_gf2m.py\n"
        f"# python: {platform.python_version()}; date: {date}\n"
    )
    columns = "kind\tm\tpoly\tfirst_root\tn\tk\ta\tb\tout\n"
    path = Path(__file__).resolve().parents[2] / "tests/data/rs_gf2m.tsv"
    path.write_text(header + columns + "\n".join(rows) + "\n", encoding="utf-8")
    print(f"wrote {len(rows)} rows")


if __name__ == "__main__":
    main()
