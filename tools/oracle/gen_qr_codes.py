"""Generate exact QR rows; independent idempotent and root-product routes."""
import argparse
import platform
import runpy
from math import isqrt
from pathlib import Path

ORACLE = runpy.run_path(str(Path(__file__).with_name("formulas.py")))
BRUTE = runpy.run_path(str(Path(__file__).with_name("brute.py")))
rem = ORACLE["clmod"]
mul = BRUTE["gf2m_mul"]


def qr(n: int) -> list[int]:
    """Route O: four idempotent gcds."""
    if not 7 <= n <= 63 or n % 8 not in (1, 7) or not BRUTE["is_prime"](n):
        name = "n"
        raise ValueError(name)
    q = sum(1 << r for r in {i * i % n for i in range(1, n)})
    s = ((1 << n) - 2) ^ q
    values = []
    for e in (q, q ^ 1, s, s ^ 1):
        a, b = (1 << n) | 1, e
        while b:
            a, b = b, rem(a, b)
        if a.bit_length() - 1 == (n - 1) // 2:
            values.append(a)
    assert len(values) == 2
    return sorted(values)


def power(a: int, e: int, f: int) -> int:
    """Extension-field exponentiation."""
    c = 1
    while e:
        if e & 1:
            c = mul(c, a, f, f.bit_length() - 1)
        a = mul(a, a, f, f.bit_length() - 1)
        e >>= 1
    return c


def roots(n: int) -> list[int]:
    """Route S: search a primitive modulus and multiply the two sets of roots."""
    m = BRUTE["order"](2, n)
    assert m is not None
    order = (1 << m) - 1
    # All divisors suffice for the primitive-order test; no table of moduli is used.
    factors = {order}
    for p in range(2, isqrt(order) + 1):
        if order % p == 0:
            factors.update((p, order // p))
    f = (1 << m) | 1
    while power(2, order, f) != 1 or any(power(2, order // p, f) == 1 for p in factors):
        f += 2
    beta = power(2, order // n, f)
    assert power(beta, n, f) == 1
    assert beta != 1
    q = {i * i % n for i in range(1, n)}
    values = []
    for exponents in (q, set(range(1, n)) - q):
        coefficients = [1]
        for r in sorted(exponents):
            root = power(beta, r, f)
            updated = [0] * (len(coefficients) + 1)
            for i, c in enumerate(coefficients):
                updated[i] ^= mul(c, root, f, m)
                updated[i + 1] ^= c
            coefficients = updated
        assert set(coefficients) <= {0, 1}
        values.append(sum(c << i for i, c in enumerate(coefficients)))
    return sorted(values)


def encode(n: int, g: int, message: int) -> int:
    """Route O parity; S checks divisibility by a bit-stream recurrence and message recovery."""
    if not 2 <= n <= 63:
        name = "n"
        raise ValueError(name)
    d = g.bit_length() - 1
    if not 1 <= d < n or rem((1 << n) | 1, g):
        name = "g"
        raise ValueError(name)
    if message >= 1 << (n - d):
        name = "message"
        raise ValueError(name)
    shifted = message << d
    c = shifted ^ rem(shifted, g)
    state = 0
    for bit in range(n - 1, -1, -1):
        state = state * 2 + ((c >> bit) & 1)
        if state & (1 << d):
            state ^= g
    assert state == 0
    assert c >> d == message
    return c


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rows = [(f"# generator: tools/oracle/gen_qr_codes.py; python: {platform.python_version()}; "
            f"date: {args.date}"),
            "function\tcase\targs\terror\tout\troutes"]

    cases = []
    for n in (7, 17, 23, 31, 41, 47):
        cases.append(("qr_generators", {"n": n}))
        for g in qr(n):
            cases.extend(
                ("cyclic_encode", {"n": n, "g": g, "message": message})
                for message in ([0] if n <= 31 else []) + [(1 << (n - g.bit_length() + 1)) - 1]
            )
    for n, g in ((15, 465), (63, 3), (2, 3)):
        cases.append(("cyclic_encode", {"n": n, "g": g, "message": 1}))
    cases.extend(("qr_generators", {"n": n}) for n in (0, 11, 63, 4294967295))
    for n, g, message in ((1, 0, 0), (64, 3, 0), (7, 0, 0), (7, 1, 0),
                          (7, (1 << 64) - 1, 0), (7, 5, 0), (7, 3, 64), (63, 3, 1 << 62)):
        cases.append(("cyclic_encode", {"n": n, "g": g, "message": message}))
    for name, arguments in cases:
        text = ";".join(f"{k}={v}" for k, v in arguments.items())
        try:
            result = qr(**arguments) if name == "qr_generators" else encode(**arguments)
            if name == "qr_generators":
                assert result == roots(arguments["n"])
            out = (f"g1={result[0]};g2={result[1]}" if isinstance(result, list)
                   else f"value={result}")
            error, routes = "-", "O,S"
        except ValueError as exc:
            error, out, routes = f"InvalidInput:{exc}", "-", "O"
        rows.append(f"bch::{name}\tcase{len(rows) - 1}\t{text}\t{error}\t{out}\t{routes}")

    Path("tests/data/qr_codes.tsv").write_text("\n".join(rows) + "\n")

