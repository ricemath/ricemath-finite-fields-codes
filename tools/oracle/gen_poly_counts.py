"""Generate counts: python3 -I tools/oracle/gen_poly_counts.py --date YYYY-MM-DD."""
import argparse
import importlib
import importlib.util
import pathlib
import platform

# SymPy is an optional runtime dependency of the oracle, not the crate or gate.
sympy = importlib.import_module("sympy")

ROOT = pathlib.Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("brute", pathlib.Path(__file__).with_name("brute.py"))
assert SPEC is not None
assert SPEC.loader is not None
brute = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(brute)

def mobius(n: int) -> int:
    """Compute the Moebius function by trial division (route O)."""
    sign = 1
    for q in range(2, n + 1):
        if n % q == 0:
            n //= q
            sign = -sign
            if n % q == 0:
                return 0
    return sign

def totient(n: int) -> int:
    """Count units by removing prime factors with trial division (route O)."""
    result, q = n, 2
    while q * q <= n:
        if n % q == 0:
            result = result // q * (q - 1)
            while n % q == 0:
                n //= q
        q = q + 1 if q == 2 else q + 2
    return result // n * (n - 1) if n > 1 else result

def search(p: int, m: int) -> tuple[int, int]:
    """Enumerate monic polynomials using independent brute tests (route S)."""
    irreducible = primitive = 0
    for f in brute.monic_polys(m, p):
        result = brute.brute_irreducible(f, p)
        assert result is not None
        if result:
            irreducible += 1
            if f[0]:
                order = brute.brute_order_of_x(f, p)
                assert order is not None
                primitive += order == p**m - 1
    return irreducible, primitive

def rows(p: int, m: int) -> list[str]:
    """Compare all available routes and render the two function rows."""
    counts = {}
    for degree in range(1, max(1, m) + 1):
        counts[degree] = (p**degree - sum(d * counts[d] for d in range(1, degree)
                                       if degree % d == 0)) // degree
    valid = 1 <= m <= 64
    power = p**m
    enumerated = search(p, m) if valid and power <= 4096 else None
    output = []
    for primitive in (False, True):
        name = "count_primitive" if primitive else "count_irreducible"
        error, out, routes = "-", "-", "O"
        if not valid:
            error = "InvalidInput:m"
        elif power - int(primitive) > 2 ** (64 if primitive else 128) - 1:
            error = "Overflow"
        else:
            value = (totient(power - 1) if primitive else
                     sum(mobius(d) * p ** (m // d) for d in range(1, m + 1) if m % d == 0))
            assert value % m == 0
            value //= m
            other = int(sympy.totient(power - 1)) // m if primitive else counts[m]
            assert value == other, (p, m, name, value, other)
            routes = "O,X" if primitive else "O,S"
            if enumerated is not None:
                assert value == enumerated[int(primitive)], (p, m, name)
                routes = "O,S,X" if primitive else routes
            out = f"value={value}"
        output.append(f"irreducible::{name}\tp{p}_m{m}\tp={p};m={m}\t{error}\t{out}\t{routes}")
    return output

if __name__ == "__main__":
    # Write only tests/data/poly_counts.tsv, after every comparison passes.
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    pairs = [(2, m) for m in (*range(1, 13), 16, 32, 64, 0, 65)]
    pairs += [(p, m) for p in (3, 5, 7) for m in (1, 2, 3, 4, 12, 64)]
    pairs += [(251, m) for m in (1, 8, 16)]
    pairs += [(65521, m) for m in (1, 4, 8)]
    pairs += [(4294967291, m) for m in (1, 2, 3, 4, 5)]
    lines = [f"# generator: tools/oracle/gen_poly_counts.py; date: {args.date}",
             f"# python: {platform.python_version()}; sympy: {sympy.__version__}",
             "function\tcase\targs\terror\tout\troutes"]
    for p, m in pairs:
        lines.extend(rows(p, m))
    path = ROOT / "tests" / "data" / "poly_counts.tsv"
    path.parent.mkdir(exist_ok=True)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")

