"""Generate exact QR rows; independent idempotent and root-product routes."""
import argparse
import platform
from pathlib import Path


def rem(a, b):
    """Binary polynomial remainder (route O)."""
    while a and a.bit_length() >= b.bit_length():
        a ^= b << (a.bit_length() - b.bit_length())
    return a


def gcd(a, b):
    """Monic binary gcd."""
    while b:
        a, b = b, rem(a, b)
    return a


def qr(n):
    """Route O: four idempotent gcds."""
    if not 7 <= n <= 63 or n % 8 not in (1, 7) or any(n % d == 0 for d in range(2, n)):
        raise ValueError("n")
    q = sum(1 << r for r in {i * i % n for i in range(1, n)})
    s = ((1 << n) - 2) ^ q
    values = sorted(gcd(e, (1 << n) | 1) for e in (q, q ^ 1, s, s ^ 1)
                    if gcd(e, (1 << n) | 1).bit_length() - 1 == (n - 1) // 2)
    assert len(values) == 2
    return values


def mul(a, b, f):
    """Extension-field multiplication for route S."""
    c = 0
    while b:
        if b & 1:
            c ^= a
        a <<= 1
        if a.bit_length() == f.bit_length():
            a ^= f
        b >>= 1
    return c


def power(a, e, f):
    """Extension-field exponentiation."""
    c = 1
    while e:
        if e & 1:
            c = mul(c, a, f)
        a = mul(a, a, f)
        e >>= 1
    return c


def roots(n):
    """Route S: search a primitive modulus and multiply the two sets of roots."""
    m, two = 1, 2 % n
    while two != 1:
        m, two = m + 1, two * 2 % n
    order = (1 << m) - 1
    factors = []
    rest, p = order, 2
    while p * p <= rest:
        if rest % p == 0:
            factors.append(p)
            while rest % p == 0:
                rest //= p
        p += 1
    if rest > 1:
        factors.append(rest)
    f = (1 << m) | 1
    while power(2, order, f) != 1 or any(power(2, order // p, f) == 1 for p in factors):
        f += 2
    beta = power(2, order // n, f)
    assert power(beta, n, f) == 1 and beta != 1
    q = {i * i % n for i in range(1, n)}
    values = []
    for exponents in (q, set(range(1, n)) - q):
        coefficients = [1]
        for r in sorted(exponents):
            root = power(beta, r, f)
            updated = [0] * (len(coefficients) + 1)
            for i, c in enumerate(coefficients):
                updated[i] ^= mul(c, root, f)
                updated[i + 1] ^= c
            coefficients = updated
        assert set(coefficients) <= {0, 1}
        values.append(sum(c << i for i, c in enumerate(coefficients)))
    return sorted(values)


def encode(n, g, message):
    """Route O parity; S checks divisibility by a bit-stream recurrence and message recovery."""
    if not 2 <= n <= 63:
        raise ValueError("n")
    d = g.bit_length() - 1
    if not 1 <= d < n or rem((1 << n) | 1, g):
        raise ValueError("g")
    if message >= 1 << (n - d):
        raise ValueError("message")
    shifted = message << d
    c = shifted ^ rem(shifted, g)
    state = 0
    for bit in range(n - 1, -1, -1):
        state = state * 2 + ((c >> bit) & 1)
        if state & (1 << d):
            state ^= g
    assert state == 0 and c >> d == message
    return c


def main():
    """Stop on any route disagreement, then write the fixture."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rows = [f"# generator: tools/oracle/gen_qr_codes.py; python: {platform.python_version()}; date: {args.date}",
            "function\tcase\targs\terror\tout\troutes"]

    def add(name, arguments):
        text = ";".join(f"{k}={v}" for k, v in arguments.items())
        try:
            result = qr(**arguments) if name == "qr_generators" else encode(**arguments)
            if name == "qr_generators":
                assert result == roots(arguments["n"])
            out = f"g1={result[0]};g2={result[1]}" if isinstance(result, list) else f"value={result}"
            error, routes = "-", "O,S"
        except ValueError as exc:
            error, out, routes = f"InvalidInput:{exc}", "-", "O"
        rows.append(f"bch::{name}\tcase{len(rows) - 1}\t{text}\t{error}\t{out}\t{routes}")

    for n in (7, 17, 23, 31, 41, 47):
        add("qr_generators", {"n": n})
        for g in qr(n):
            for message in (0, 1, (1 << (n - (g.bit_length() - 1))) - 1):
                add("cyclic_encode", {"n": n, "g": g, "message": message})
    for n, g in ((15, 19), (15, 465), (63, 3), (2, 3)):
        add("cyclic_encode", {"n": n, "g": g, "message": 1})
    for n in (0, 6, 9, 15, 63, 64, 4294967295):
        add("qr_generators", {"n": n})
    for n, g, message in ((1, 0, 0), (64, 3, 0), (7, 0, 0), (7, 1, 0),
                          (7, 128, 0), (7, 5, 0), (7, 3, 64), (63, 3, 1 << 62)):
        add("cyclic_encode", {"n": n, "g": g, "message": message})
    Path("tests/data/qr_codes.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
