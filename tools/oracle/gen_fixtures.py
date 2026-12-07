"""Fixture generator: python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD.

Writes tests/fixtures/values.tsv and tests/fixtures/MANIFEST. Each row is computed by route O
(tools/oracle/formulas.py), and where the case allows, by route S (tools/oracle/brute.py) and
route X (sympy, an independent library). The generator stops when two routes differ, and when
a value row has fewer than two routes. Values are exact integers: there is no tolerance.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import pathlib
import random
import sys
from collections.abc import Callable
from functools import partial
from typing import TYPE_CHECKING, Literal, TypeVar

import sympy
from sympy.ntheory import n_order
from sympy.ntheory import primitive_root as sym_primitive_root
from sympy.polys import galoistools as gt
from sympy.polys.domains import ZZ

if TYPE_CHECKING:
    import types
    from collections.abc import Mapping

T = TypeVar("T")
Route = Callable[[], T | None]
Formatter = Callable[[T], str]

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
FIX = ROOT / "tests" / "fixtures"
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/brute.py", "tools/oracle/gen_fixtures.py"]


def _load(name: str) -> types.ModuleType:
    """Load tools/oracle/<name>.py (python3 -I does not put this folder on the path)."""
    spec = importlib.util.spec_from_file_location(name, pathlib.Path(__file__).parent /
                                                  f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


fo = _load("formulas")
brute = _load("brute")


class MismatchError(Exception):
    """Two routes differ."""


ROWS: list[list[str]] = []
DENSE_PASS = [False]                                # [True] in the extra passes of --density K > 1


class FixtureRandom(random.Random):
    """Seeded sampling for reproducible fixtures, never for secrets."""


rng = FixtureRandom(20261201)


def fmt(v: object) -> str:
    """Return the fixture text of a value: an integer, true/false, none, or a list [a,b]."""
    if isinstance(v, bool):
        return "true" if v else "false"
    if v is None:
        return "none"
    if isinstance(v, (list, tuple)):
        return "[" + ",".join(str(x) for x in v) + "]"
    return str(v)


def fmt_factors(fs: list[tuple[list[int], int]]) -> str:
    """Return a factor list as [coefficients]^count joined by |, or - when empty."""
    return "|".join(f"{fmt(f)}^{k}" for f, k in fs) or "-"


def kv(d: Mapping[str, object]) -> str:
    """Return name=value pairs joined by ; (- when empty)."""
    return ";".join(f"{k}={fmt(v)}" for k, v in d.items()) or "-"


def fail(text: str) -> None:
    """Raise the error text of a route (for use inside a lambda)."""
    raise brute.BruteError(text)


def out_list(v: object) -> str:
    """Return the out text of a list result."""
    return kv({"out": v})


def out_factors(v: list[tuple[list[int], int]]) -> str:
    """Return the out text of a factor list."""
    return kv({"factors": fmt_factors(v)})


def out_dec(v: tuple[int, int, int]) -> str:
    """Return the out text of a binary decoder result."""
    return kv({"codeword": v[0], "message": v[1], "errors": v[2]})


def run(fn: Route[T] | None) -> tuple[Literal["ok"], T] | tuple[Literal["err"], str] | None:
    """Return ('ok', value) or ('err', text) of a route; None stays None (route not used)."""
    if fn is None:
        return None
    try:
        v = fn()
    except (fo.OracleError, brute.BruteError) as e:
        return ("err", str(e))
    if v is None:
        return None
    return ("ok", v)


def add(
    function: str, case: str, args: Mapping[str, object], routes: tuple[Route[T] | None, ...],
    *, out: Formatter[T] | None = None,
) -> None:
    """Compute the routes of one row, compare them, and record the row."""
    ro = run(routes[0])
    if ro is None:
        msg = f"{function} {case}: route O gave nothing"
        raise MismatchError(msg)
    names = ["O"]
    for name, fn in zip(("S", "X"), routes[1:], strict=False):
        r = run(fn)
        if r is None:
            continue
        if r != ro:
            msg = f"{function} {case} {args}: route {name} {r} differs from O {ro}"
            raise MismatchError(msg)
        names.append(name)
    if ro[0] == "ok" and len(names) < 2:
        if DENSE_PASS[0]:
            return                                  # a dense row without a second route is dropped
        msg = f"{function} {case}: a value row needs two routes"
        raise MismatchError(msg)
    if ro[0] == "err":
        text, error = "-", ro[1]
    else:
        text, error = (out(ro[1]) if out else kv({"value": ro[1]})), "-"
    ROWS.append([function, case, kv(args), error, text, ",".join(names)])


# ------------------------------------------------------------------ sympy helpers (route X)


def hi(a: list[int]) -> list[int]:
    """Return a sympy dense polynomial (highest degree first)."""
    return [ZZ(c) for c in reversed(fo.trim(a))]


def lo(a: list[int]) -> list[int]:
    """Return a lowest-first trimmed list from a sympy dense polynomial."""
    return fo.trim([int(c) for c in reversed(a)])


def sym_factor_sorted(fs: list, p: int) -> list[tuple[list[int], int]]:
    """Return sympy factor pairs in the fixture order."""
    out = [(lo(f), int(k)) for f, k in fs]
    return sorted(out, key=lambda t: fo.factor_key(t[0], p))


def sym_order_of_x(f: list[int], p: int) -> int:
    """Return the order of x modulo f with sympy's factorint and gf_pow_mod."""
    f = fo.pmonic(f, p)
    m = len(f) - 1
    big = p**m - 1
    e = big
    for q in sympy.factorint(big):
        while e % q == 0 and lo(gt.gf_pow_mod(hi([0, 1]), e // q, hi(f), p, ZZ)) == [1]:
            e //= q
    return e


# ------------------------------------------------------------------ cases


PRIMES = [2, 3, 5, 7, 13, 251, 65521, 2147483647, 4294967291]


def rand_poly(p: int, deg: int) -> list[int]:
    """Return a random polynomial of exact degree deg (deg < 0: zero)."""
    if deg < 0:
        return []
    return [rng.randrange(p) for _ in range(deg)] + [rng.randrange(1, p)]


def field_rows() -> None:
    """Rows of the module field."""
    for n in [0, 1, 2, 3, 4, 9, 561, 65521, 65535, 25326001, 3215031751, 2147483647,
              4294967291, 4294967295]:
        add("field::new", "prime check", {"p": n}, (lambda n=n: fo.field_new(n),
            lambda n=n: n if brute.is_prime(n) else fail("InvalidInput:p"),
            lambda n=n: n if sympy.isprime(n) else fail("InvalidInput:p")),
            out=lambda v: kv({"p": v}))
        add("field::is_prime", "prime check", {"n": n}, (lambda n=n: fo.is_prime(n),
            lambda n=n: brute.is_prime(n), lambda n=n: bool(sympy.isprime(n))))
    u32 = (1 << 32) - 1
    for p in PRIMES:
        pairs = [(0, 0), (p - 1, p - 1), (p - 1, 1), (u32, u32), (p, min(2 * p + 1, u32))]
        pairs += [(rng.randrange(1 << 32), rng.randrange(1 << 32)) for _ in range(2)]
        for a, b in pairs:
            args = {"p": p, "a": a, "b": b}
            add("field::add", "reduced sum", args, (lambda a=a, b=b, p=p: (a + b) % p,
                lambda a=a, b=b, p=p: ((a % p) + (b % p)) % p))
            add("field::sub", "reduced difference", args, (lambda a=a, b=b, p=p: (a - b) % p,
                lambda a=a, b=b, p=p: (a % p + p - b % p) % p))
            add("field::mul", "reduced product", args, (lambda a=a, b=b, p=p: a * b % p,
                lambda a=a, b=b, p=p: (a % p) * (b % p) % p))
            add("field::div", "quotient", args,
                (lambda a=a, b=b, p=p: a * fo.field_inv(b, p) % p,
                lambda a=a, b=b, p=p: (a * pow(b, -1, p) % p) if b % p else fail("NoInverse")))
        for a in [0, 1, p - 1, p, u32, rng.randrange(1 << 32)]:
            add("field::neg", "negation", {"p": p, "a": a}, (lambda a=a, p=p: -a % p,
                lambda a=a, p=p: (p - a % p) % p))
            add("field::inv", "inverse", {"p": p, "a": a}, (lambda a=a, p=p: fo.field_inv(a, p),
                lambda a=a, p=p: pow(a, -1, p) if a % p else fail("NoInverse"),
                lambda a=a, p=p: int(sympy.mod_inverse(a, p)) if a % p else fail("NoInverse")))
            add("field::order", "multiplicative order", {"p": p, "a": a},
                (lambda a=a, p=p: fo.mult_order(a, p),
                lambda a=a, p=p: brute.order(a, p),
                lambda a=a, p=p: int(n_order(a % p, p)) if a % p else fail("InvalidInput:a")))
        for a, e in [(0, 0), (0, 5), (3, 0), (p - 1, (1 << 64) - 1), (u32, 12345),
                     (rng.randrange(1 << 32), rng.randrange(1 << 64))]:
            add("field::pow", "power", {"p": p, "a": a, "e": e},
                (lambda a=a, e=e, p=p: pow(a, e, p),
                lambda a=a, e=e, p=p: (1 % p if e == 0 else 0) if a % p == 0 else pow(
                    a % p, e % (p - 1), p)))
        add("field::primitive_root", "least generator", {"p": p},
            (lambda p=p: fo.primitive_root(p), lambda p=p: brute.primitive_root(p),
            lambda p=p: int(sym_primitive_root(p))))


def poly_rows() -> None:
    """Rows of the module poly."""
    for a in [[], [0, 0], [5], [1, 0, 3, 0, 0], [0] * 70 + [1], [0] * 100]:
        add("poly::degree", "degree", {"a": a}, (lambda a=a: len(fo.trim(a)) - 1 if fo.trim(a)
            else "none", lambda a=a: max((i for i, c in enumerate(a) if c), default="none")))
    cases = []
    for p in [2, 3, 7, 251, 65521, 4294967291]:
        for da, db in [(0, 0), (3, 2), (5, 5), (10, 3), (64, 64), (64, 1), (-1, 4), (2, 7)]:
            cases.append((p, rand_poly(p, da), rand_poly(p, db)))
    cases.append((5, [1, 2, 3], [4, 3, 2]))
    cases.append((7, [2, 4, 1], [4, 3]))
    for p, a, b in cases:
        args = {"p": p, "a": a, "b": b}
        add("poly::add", "sum", args, (lambda a=a, b=b, p=p: fo.padd(a, b, p),
            None, lambda a=a, b=b, p=p: lo(gt.gf_add(hi(a), hi(b), p, ZZ))), out=out_list)
        add("poly::sub", "difference", args, (lambda a=a, b=b, p=p: fo.psub(a, b, p),
            None, lambda a=a, b=b, p=p: lo(gt.gf_sub(hi(a), hi(b), p, ZZ))), out=out_list)
        add("poly::mul", "product", args, (lambda a=a, b=b, p=p: fo.pmul(a, b, p),
            lambda a=a, b=b, p=p: brute.kron_mul(a, b, p),
            lambda a=a, b=b, p=p: lo(gt.gf_mul(hi(a), hi(b), p, ZZ))), out=out_list)
        if b:
            add("poly::div_rem", "quotient and remainder", args,
                (lambda a=a, b=b, p=p: fo.pdivmod(a, b, p), None,
                lambda a=a, b=b, p=p: tuple(lo(v) for v in gt.gf_div(hi(a), hi(b), p, ZZ))),
                out=lambda v: kv({"q": v[0], "r": v[1]}))
            add("poly::rem", "remainder", args, (lambda a=a, b=b, p=p: fo.prem(a, b, p), None,
                lambda a=a, b=b, p=p: lo(gt.gf_rem(hi(a), hi(b), p, ZZ))), out=out_list)
        add("poly::gcd", "monic gcd", args, (lambda a=a, b=b, p=p: fo.pgcd(a, b, p), None,
            lambda a=a, b=b, p=p: lo(gt.gf_gcd(hi(a), hi(b), p, ZZ))), out=out_list)
        c = rng.randrange(1 << 32)
        add("poly::scale", "scalar multiple", {"p": p, "a": a, "c": c},
            (lambda a=a, c=c, p=p: fo.pscale(a, c % p, p), None,
            lambda a=a, c=c, p=p: lo(gt.gf_mul_ground(hi(a), c % p, p, ZZ))), out=out_list)
        if a:
            add("poly::monic", "monic", {"p": p, "a": a}, (lambda a=a, p=p: fo.pmonic(a, p), None,
                lambda a=a, p=p: lo(gt.gf_monic(hi(a), p, ZZ)[1])), out=out_list)
        x = rng.randrange(1 << 32)
        add("poly::eval", "value", {"p": p, "a": a, "x": x},
            (lambda a=a, x=x, p=p: fo.peval(a, x % p, p),
            lambda a=a, x=x, p=p: brute.eval_direct(a, x % p, p),
            lambda a=a, x=x, p=p: int(gt.gf_eval(hi(a), x % p, p, ZZ))))
        add("poly::derivative", "derivative", {"p": p, "a": a},
            (lambda a=a, p=p: fo.pderiv(a, p), None,
            lambda a=a, p=p: lo(gt.gf_diff(hi(a), p, ZZ))), out=out_list)
        m = rand_poly(p, rng.choice([1, 3, 8, 40, 64]))
        add("poly::mul_mod", "product modulo m", {"p": p, "a": a, "b": b, "m": m},
            (lambda a=a, b=b, m=m, p=p: fo.pmulmod(a, b, m, p), None,
            lambda a=a, b=b, m=m, p=p: lo(gt.gf_rem(gt.gf_mul(hi(a), hi(b), p, ZZ), hi(m), p,
                                                    ZZ))), out=out_list)
        for e in [0, 1, 7, p, (1 << 64) - 1]:
            add("poly::pow_mod", "power modulo m", {"p": p, "a": a, "e": e, "m": m},
                (lambda a=a, e=e, m=m, p=p: fo.ppowmod(a, e, m, p), None,
                lambda a=a, e=e, m=m, p=p: lo(gt.gf_pow_mod(gt.gf_rem(hi(a), hi(m), p, ZZ), e,
                                                            hi(m), p, ZZ)) if len(m) > 1 else []),
                out=out_list)
    # Error rows: a coefficient not below p, a degree above MAX_DEGREE, a zero divisor.
    big = [1] * 66
    for fn in ["poly::add", "poly::sub", "poly::mul", "poly::gcd"]:
        add(fn, "coefficient not below p", {"p": 7, "a": [1, 7], "b": [1]},
            (lambda: fail(str(fo.bad("a"))),), out=out_list)
        add(fn, "degree above MAX_DEGREE", {"p": 7, "a": [1], "b": big},
            (lambda: fail(str(fo.bad("b"))),), out=out_list)
    add("poly::div_rem", "zero divisor", {"p": 7, "a": [1, 2], "b": [0, 0]},
        (lambda: fail(str(fo.bad("b"))),))
    add("poly::rem", "zero divisor", {"p": 7, "a": [1, 2], "b": []},
        (lambda: fail(str(fo.bad("b"))),))
    add("poly::monic", "zero polynomial", {"p": 7, "a": [0]},
        (lambda: fail(str(fo.bad("a"))),))
    add("poly::eval", "coefficient not below p", {"p": 2, "a": [2], "x": 1},
        (lambda: fail(str(fo.bad("a"))),))
    add("poly::mul_mod", "zero modulus", {"p": 7, "a": [1], "b": [1], "m": []},
        (lambda: fail(str(fo.bad("m"))),))
    add("poly::pow_mod", "zero modulus", {"p": 7, "a": [1], "e": 3, "m": [0]},
        (lambda: fail(str(fo.bad("m"))),))
    add("poly::pow_mod", "degree above MAX_DEGREE", {"p": 7, "a": big, "e": 3, "m": [1, 1]},
        (lambda: fail(str(fo.bad("a"))),))


def sym_ext_inverse(a: list[int], p: int, hf: list[int], m: int) -> list[int]:
    """Return the route X inverse, rejecting zero and other nonunits."""
    if not fo.trim(a):
        fail("NoInverse")
    inverse, _t, gcd = gt.gf_gcdex(hi(a), hf, p, ZZ)
    if lo(gcd) != [1]:
        fail("NoInverse")
    return fo.pad(lo(inverse), m)


def ext_rows() -> None:
    """Rows of the module ext."""
    moduli = [
        (2, [1, 1, 0, 1, 1, 0, 0, 0, 1]),          # x^8 + x^4 + x^3 + x + 1
        (3, fo.first_irreducible(5, 3)),
        (7, fo.first_irreducible(3, 7)),
        (65521, fo.first_irreducible(2, 65521)),
        (2147483647, fo.first_irreducible(4, 2147483647)),
        (2, fo.first_irreducible(32, 2)),
        (5, [1, 0, 1]),                            # x^2 + 1 = (x + 2)(x + 3) over GF(5)
        (2, [0, 1]),                               # degree 1: GF(2) itself
    ]
    for p, f in moduli:
        m = len(f) - 1
        add("ext::new", "modulus", {"p": p, "modulus": f}, (lambda f=f, p=p: fo.ext_new(p, f), None,
            lambda f=f: len(f) - 1 if f[-1] == 1 else None), out=lambda v: kv({"m": v}))
        hf = hi(f)
        irreducible = fo.rabin_irreducible(f, p)

        def xmul(a: list[int], b: list[int], p: int = p,
                 hf: list[int] = hf, m: int = m) -> list[int]:
            return fo.pad(lo(gt.gf_rem(gt.gf_mul(hi(a), hi(b), p, ZZ), hf, p, ZZ)), m)

        def xpow(a: list[int], e: int, p: int = p,
                 hf: list[int] = hf, m: int = m) -> list[int]:
            return fo.pad(lo(gt.gf_pow_mod(hi(a), e, hf, p, ZZ)), m)

        xinv = partial(sym_ext_inverse, p=p, hf=hf, m=m)

        elems = [[0] * m, [1] + [0] * (m - 1)]
        elems += [[rng.randrange(p) for _ in range(m)] for _ in range(4)]
        if p == 5:
            elems.append([2, 1])                   # x + 2: a zero divisor
        for i, a in enumerate(elems):
            b = elems[(i + 3) % len(elems)]
            add("ext::add", "sum", {"p": p, "modulus": f, "a": a, "b": b},
                (lambda a=a, b=b, p=p, m=m: fo.pad(fo.padd(a, b, p), m),
                lambda a=a, b=b, p=p: [(x + y) % p for x, y in zip(a, b, strict=True)]),
                out=out_list)
            add("ext::sub", "difference", {"p": p, "modulus": f, "a": a, "b": b},
                (lambda a=a, b=b, p=p, m=m: fo.pad(fo.psub(a, b, p), m),
                lambda a=a, b=b, p=p: [(x - y) % p for x, y in zip(a, b, strict=True)]),
                out=out_list)
            add("ext::mul", "product", {"p": p, "modulus": f, "a": a, "b": b},
                (lambda a=a, b=b, f=f, p=p: fo.ext_mul(p, f, a, b), None,
                lambda a=a, b=b, xmul=xmul: xmul(a, b)), out=out_list)
            add("ext::inv", "inverse", {"p": p, "modulus": f, "a": a},
                (lambda a=a, f=f, p=p: fo.ext_inv(p, f, a), None,
                lambda a=a, xinv=xinv: xinv(a)), out=out_list)
            for e in [0, 1, 255, (1 << 64) - 1]:
                add("ext::pow", "power", {"p": p, "modulus": f, "a": a, "e": e},
                    (lambda a=a, e=e, f=f, p=p: fo.ext_pow(p, f, a, e), None,
                    lambda a=a, e=e, xpow=xpow: xpow(a, e)), out=out_list)
            add("ext::frobenius", "a^p", {"p": p, "modulus": f, "a": a},
                (lambda a=a, f=f, p=p: fo.ext_pow(p, f, a, p), None,
                lambda a=a, p=p, xpow=xpow: xpow(a, p)), out=out_list)
            add("ext::trace", "trace of the multiplication map", {"p": p, "modulus": f, "a": a},
                (lambda a=a, f=f, p=p: fo.ext_trace(p, f, a),
                lambda a=a, f=f, p=p: brute.newton_trace(p, f, a),
                (lambda a=a, xpow=xpow, p=p, m=m: sum(xpow(a, p**i)[0] for i in range(m)) % p)
                if irreducible else None))
            add("ext::norm", "determinant of the multiplication map",
                {"p": p, "modulus": f, "a": a},
                (lambda a=a, f=f, p=p: fo.ext_norm(p, f, a),
                (lambda a=a, f=f, p=p: brute.resultant_norm(p, f, a)) if m <= 8 else None,
                (lambda a=a, xpow=xpow, p=p, m=m: xpow(a, (p**m - 1) // (p - 1))[0])
                if irreducible else None))
    for p, f in [(7, [1, 2, 3]), (7, [1]), (7, [5]), (7, [1, 1, 8]), (2, [1] + [0] * 32 + [1])]:
        add("ext::new", "invalid modulus", {"p": p, "modulus": f},
            (lambda f=f, p=p: fo.ext_new(p, f),))
    f = [1, 1, 0, 1]
    add("ext::mul", "element of the wrong length", {"p": 2, "modulus": f, "a": [1, 1],
                                                    "b": [1, 0, 0]},
        (lambda: fo.ext_elem("a", [1, 1], 2, 3),))
    add("ext::add", "coefficient not below p", {"p": 2, "modulus": f, "a": [1, 0, 0],
                                                "b": [2, 0, 0]},
        (lambda: fo.ext_elem("b", [2, 0, 0], 2, 3),))


def irreducible_rows() -> None:
    """Rows of the module irreducible."""
    cases = []
    cases.extend((p, rand_poly(p, d))
                 for p in [2, 3, 5, 7] for d in [1, 2, 3, 4, 5, 6] for _ in range(2))
    for p, d in [(2, 64), (2, 31), (3, 20), (251, 4), (65521, 3), (4294967291, 2)]:
        cases.append((p, fo.first_irreducible(d, p)))
        cases.append((p, rand_poly(p, d)))
    cases.append((3, [2, 2, 0, 1]))                # x^3 - x - 1 (Artin-Schreier)
    cases.append((5, [4, 4, 0, 0, 0, 1]))          # x^5 - x - 1
    cases.append((2, [1, 1, 1, 1, 1]))             # x^4 + x^3 + x^2 + x + 1: not primitive
    cases.append((7, [0, 3]))                      # 3x
    cases.append((7, [0, 0, 1]))                   # x^2
    cases.append((2, fo.pmul([1, 1, 1], [1, 1, 1], 2)))
    for p, f in cases:
        args = {"p": p, "f": f}
        add("irreducible::is_irreducible", "Rabin test", args,
            (lambda f=f, p=p: fo.rabin_irreducible(fo.check_f(f, p), p),
            lambda f=f, p=p: brute.brute_irreducible(f, p),
            lambda f=f, p=p: bool(gt.gf_irreducible_p(hi(fo.pmonic(f, p)), p, ZZ))))
        add("irreducible::is_primitive", "primitive test", args,
            (lambda f=f, p=p: fo.is_primitive(f, p),
            lambda f=f, p=p: brute_primitive(f, p),
            lambda f=f, p=p: sym_primitive(f, p)))
        add("irreducible::order_of_x", "order of x", args,
            (lambda f=f, p=p: fo.order_of_x(f, p),
            lambda f=f, p=p: brute.brute_order_of_x(f, p) if f[0] and fo.rabin_irreducible(
                f, p) and p**(len(f) - 1) < 10**12 else None,
            lambda f=f, p=p: sym_order_of_x(f, p) if f[0] and fo.rabin_irreducible(f, p) and
            p**(len(f) - 1) - 1 <= fo.U64 else None))
    for p, f in [(7, [3]), (7, []), (7, [1, 9]), (2, [1] * 66)]:
        for fn in ["is_irreducible", "is_primitive", "order_of_x"]:
            add(f"irreducible::{fn}", "invalid f", {"p": p, "f": f},
                (lambda f=f, p=p: fo.check_f(f, p),))
    for p, m in [(2, 1), (2, 2), (2, 8), (2, 16), (2, 32), (2, 64), (3, 1), (3, 6), (5, 4),
                 (7, 3), (13, 2), (251, 3), (65521, 2), (31, 4), (4294967291, 1),
                 (4294967291, 2), (4294967291, 3)]:
        args = {"p": p, "m": m}
        add("irreducible::first_irreducible", "first monic irreducible", args,
            (lambda m=m, p=p: fo.first_irreducible(m, p),
            lambda m=m, p=p: next(f for f in fo.candidates(m, p)
                                  if brute.brute_irreducible(f, p)) if p**m < 10**5 else None,
            lambda m=m, p=p: next(f for f in fo.candidates(m, p)
                                  if gt.gf_irreducible_p(hi(f), p, ZZ))),
            out=lambda v: kv({"out": v}))
        add("irreducible::first_primitive", "first monic primitive", args,
            (lambda m=m, p=p: fo.first_primitive(m, p),
            lambda m=m, p=p: next(f for f in fo.candidates(m, p)
                                  if brute_primitive(f, p)) if p**m < 10**5 else (
                None if p**m - 1 <= fo.U64 else fail("Overflow")),
            lambda m=m, p=p: next(f for f in fo.candidates(m, p)
                                  if sym_primitive(f, p)) if p**m - 1 <= fo.U64 else None),
            out=lambda v: kv({"out": v}))
    for m in [0, 65]:
        for fn in ["first_irreducible", "first_primitive"]:
            add(f"irreducible::{fn}", "invalid m", {"p": 2, "m": m},
                (lambda m=m: fo.first_irreducible(m, 2),))


def brute_primitive(f: list[int], p: int) -> bool | None:
    """Route S primitive test: irreducible (by search) and x of order p^m - 1 (by stepping)."""
    f = fo.trim(f)
    m = len(f) - 1
    if p**m > 10**5:
        return None
    if f[0] == 0 or not brute.brute_irreducible(f, p):
        return False
    return brute.brute_order_of_x(f, p) == p**m - 1


def sym_primitive(f: list[int], p: int) -> bool | None:
    """Route X primitive test with sympy."""
    f = fo.trim(f)
    m = len(f) - 1
    if f[0] == 0 or not gt.gf_irreducible_p(hi(fo.pmonic(f, p)), p, ZZ):
        return False
    if p**m - 1 > fo.U64:
        msg = "Overflow"
        raise brute.BruteError(msg)
    return sym_order_of_x(f, p) == p**m - 1


def factor_rows() -> None:
    """Rows of the modules sqfree and factor."""
    cases = []
    for p in [2, 3, 5, 7, 13]:
        cases.extend((p, rand_poly(p, rng.randrange(1, 13))) for _ in range(3))
        a, b = rand_poly(p, 2), rand_poly(p, 3)
        cases.append((p, fo.pmul(fo.pmul(a, a, p), fo.pmul(b, fo.pmul(b, b, p), p), p)))
    cases.append((3, fo.pmul(fo.pmul([1, 1], [1, 1], 3), [1, 1], 3)))   # (x+1)^3
    cases.append((2, [1, 0, 1, 0, 1]))            # (x^2 + x + 1)^2 over GF(2)
    cases.append((3, [2, 0, 0, 1, 0, 0, 1]))       # f(x^3)
    cases.append((2, [1] + [0] * 63 + [1]))       # x^64 + 1 = (x + 1)^64
    cases.append((2, [1, 1] + [0] * 62 + [1]))    # x^64 + x + 1
    cases.append((65521, rand_poly(65521, 6)))
    cases.append((4294967291, rand_poly(4294967291, 5)))
    cases.append((7, [5]))
    cases.append((7, fo.pscale([1, 2, 1], 3, 7)))  # 3 (x + 1)^2
    for p, f in cases:
        args = {"p": p, "f": f}
        add("sqfree::squarefree_factorization", "square-free parts", args,
            (lambda f=f, p=p: fo.squarefree(f, p),
            lambda f=f, p=p: group_mult(brute.brute_factor(f, p), p),
            lambda f=f, p=p: sorted(((lo(g), int(k)) for g, k in
                                     gt.gf_sqf_list(hi(f), p, ZZ)[1]), key=lambda t: t[1])),
            out=out_factors)
        add("factor::factor", "full factorization", args, (lambda f=f, p=p: fo.factor(f, p),
            lambda f=f, p=p: brute.brute_factor(f, p),
            lambda f=f, p=p: sym_factor_sorted(gt.gf_factor(hi(f), p, ZZ)[1], p)), out=out_factors)
        sq = [1]
        for g, _k in fo.factor(f, p):
            sq = fo.pmul(sq, g, p)
        args = {"p": p, "f": sq}
        add("sqfree::distinct_degree_factorization", "distinct-degree parts", args,
            (lambda sq=sq, p=p: fo.ddf(sq, p),
            lambda sq=sq, p=p: group_deg(brute.brute_factor(sq, p), p) if sq else None,
            lambda sq=sq, p=p: [(lo(g), int(d)) for g, d in
                                  gt.gf_ddf_zassenhaus(hi(sq), p, ZZ)] if len(sq) > 1 else []),
            out=out_factors)
    for p, d, factors in [(2, 3, [[1, 1, 0, 1], [1, 0, 1, 1]]), (3, 2, [[1, 0, 1], [2, 1, 1]]),
                     (5, 1, [[0, 1], [1, 1], [2, 1], [3, 1], [4, 1]]),
                     (7, 4, [fo.first_irreducible(4, 7), fo.monic_of_index(5000, 4, 7)]),
                     (13, 3, None), (65521, 2, None), (4294967291, 3, None), (2, 8, None)]:
        candidates = irreducibles_of_degree(d, p, 3) if factors is None else factors
        fs = [f for f in candidates if fo.rabin_irreducible(f, p)]
        f = [1]
        for g in fs:
            f = fo.pmul(f, g, p)
        add("factor::equal_degree_factorization", "equal-degree split",
            {"p": p, "f": f, "d": d}, (lambda f=f, d=d, p=p: [(g, 1) for g in fo.edf(f, d, p)],
            lambda f=f, p=p: brute.brute_factor(f, p),
            lambda f=f, p=p: sym_factor_sorted(gt.gf_factor(hi(f), p, ZZ)[1], p)), out=out_factors)
    for p, f in [(7, []), (7, [1, 8])]:
        for fn in ["sqfree::squarefree_factorization", "sqfree::distinct_degree_factorization",
                   "factor::factor"]:
            add(fn, "invalid f", {"p": p, "f": f}, (lambda f=f, p=p: fo.squarefree(f, p),),
                out=out_factors)
    add("sqfree::distinct_degree_factorization", "not square-free", {"p": 3, "f": [1, 2, 1]},
        (lambda: fo.ddf([1, 2, 1], 3),), out=out_factors)
    for f, d in [([1, 2, 1], 1), ([1, 1, 1], 1), ([1, 1, 1], 0), ([0, 1, 1], 2), ([], 1)]:
        add("factor::equal_degree_factorization", "invalid f or d", {"p": 2, "f": f, "d": d},
            (lambda f=f, d=d: fo.edf(f, d, 2),), out=out_factors)


def irreducibles_of_degree(d: int, p: int, count: int) -> list[list[int]]:
    """Return count monic irreducibles of degree d at spread-out indices."""
    out, n = [], rng.randrange(p**d // 2)
    while len(out) < count:
        f = fo.monic_of_index(n % (p**d), d, p)
        if fo.rabin_irreducible(f, p) and f not in out:
            out.append(f)
        n += rng.randrange(1, 50)
    return out


def group_mult(fs: list[tuple[list[int], int]] | None,
               p: int) -> list[tuple[list[int], int]] | None:
    """Return the square-free parts from a full factorization (route S)."""
    if fs is None:
        return None
    parts: dict[int, list[int]] = {}
    for g, k in fs:
        parts[k] = fo.pmul(parts.get(k, [1]), g, p)
    return [(g, k) for k, g in sorted(parts.items())]


def group_deg(fs: list[tuple[list[int], int]] | None,
               p: int) -> list[tuple[list[int], int]] | None:
    """Return the distinct-degree parts from a full factorization (route S)."""
    if fs is None:
        return None
    parts: dict[int, list[int]] = {}
    for g, _k in fs:
        parts[len(g) - 1] = fo.pmul(parts.get(len(g) - 1, [1]), g, p)
    return [(g, d) for d, g in sorted(parts.items())]


def hamming_rows() -> None:
    """Rows of the module hamming."""
    for r in range(2, 7):
        n, k = (1 << r) - 1, (1 << r) - 1 - r
        for msg in [0, (1 << k) - 1, rng.randrange(1 << k), rng.randrange(1 << k)]:
            args = {"r": r, "message": msg}
            add("hamming::hamming_encode", "encode", args, (lambda r=r, msg=msg:
                fo.hamming_encode(r, msg), lambda r=r, msg=msg: brute.hamming_encode(r, msg)))
            c = fo.hamming_encode(r, msg)
            for flips in [0, 1, 2]:
                w = c
                for i in rng.sample(range(n), flips):
                    w ^= 1 << i
                add("hamming::hamming_syndrome", f"{flips} flips", {"r": r, "word": w},
                    (lambda r=r, w=w: fo.hamming_syndrome(r, w),
                    lambda r=r, w=w: sum(1 << b for b, h in enumerate(brute.hamming_matrix(r))
                                         if (h & w).bit_count() % 2)))
                add("hamming::hamming_decode", f"{flips} flips", {"r": r, "word": w},
                    (lambda r=r, w=w: fo.hamming_decode(r, w),
                    lambda r=r, w=w: brute.hamming_decode(r, w)), out=out_dec)
            ce = fo.ext_hamming_encode(r, msg)
            add("hamming::extended_hamming_encode", "encode", args, (lambda r=r, msg=msg:
                fo.ext_hamming_encode(r, msg), lambda c=c, r=r: c | ((c).bit_count() % 2) << (
                    (1 << r) - 1)))
            for flips in [0, 1, 2]:
                w = ce
                for i in rng.sample(range(n + 1), flips):
                    w ^= 1 << i
                add("hamming::extended_hamming_decode", f"{flips} flips", {"r": r, "word": w},
                    (lambda r=r, w=w: fo.ext_hamming_decode(r, w),
                    lambda r=r, w=w: brute.ext_hamming_decode(r, w)), out=out_dec)
    for r, msg, w in [(1, 0, 0), (7, 0, 0), (3, 16, 128)]:
        add("hamming::hamming_encode", "invalid input", {"r": r, "message": msg},
            (lambda r=r, msg=msg: fo.hamming_encode(r, msg),))
        add("hamming::hamming_syndrome", "invalid input", {"r": r, "word": w},
            (lambda r=r, w=w: fo.hamming_syndrome(r, w),))
        add("hamming::hamming_decode", "invalid input", {"r": r, "word": w},
            (lambda r=r, w=w: fo.hamming_decode(r, w),), out=out_dec)
        add("hamming::extended_hamming_encode", "invalid input", {"r": r, "message": msg},
            (lambda r=r, msg=msg: fo.ext_hamming_encode(r, msg),))
        add("hamming::extended_hamming_decode", "invalid input", {"r": r, "word": 2 * w + 256},
            (lambda r=r, w=w: fo.ext_hamming_decode(r, 2 * w + 256),), out=out_dec)


def reed_muller_rows() -> None:
    """Rows of the module reed_muller."""
    for r, m in [(0, 1), (1, 1), (0, 3), (1, 3), (2, 3), (1, 4), (2, 4), (1, 5), (2, 5),
                 (3, 5), (0, 6), (1, 6), (2, 6), (3, 6), (6, 6)]:
        k = fo.rm_dimension(r, m)
        add("reed_muller::rm_dimension", "dimension", {"r": r, "m": m},
            (lambda r=r, m=m: fo.rm_dimension(r, m),
            lambda r=r, m=m: len(brute.rm_monomials(r, m))))
        add("reed_muller::rm_generator", "generator rows", {"r": r, "m": m},
            (lambda r=r, m=m: fo.rm_generator(r, m),
            lambda r=r, m=m, k=k: [brute.rm_encode(r, m, 1 << t) for t in range(k)]),
            out=lambda v: kv({"rows": v}))
        t = (1 << (m - r - 1)) - 1 if r < m else 0
        for msg in [0, (1 << k) - 1, rng.randrange(1 << k), rng.randrange(1 << k)]:
            add("reed_muller::rm_encode", "encode", {"r": r, "m": m, "message": msg},
                (lambda r=r, m=m, msg=msg: fo.rm_encode(r, m, msg),
                lambda r=r, m=m, msg=msg: brute.rm_encode(r, m, msg)))
            c = fo.rm_encode(r, m, msg)
            for e in sorted({0, t // 2, t}):
                w = c
                for i in rng.sample(range(1 << m), e):
                    w ^= 1 << i
                add("reed_muller::rm_decode", f"{e} errors", {"r": r, "m": m, "word": w},
                    (lambda r=r, m=m, w=w: fo.rm_decode(r, m, w),
                    lambda c=c, msg=msg, e=e: (c, msg, e)), out=out_dec)
    for r, m in [(0, 0), (2, 1), (0, 7)]:
        add("reed_muller::rm_dimension", "invalid input", {"r": r, "m": m},
            (lambda r=r, m=m: fo.rm_dimension(r, m),))
        add("reed_muller::rm_encode", "invalid input", {"r": r, "m": m, "message": 0},
            (lambda r=r, m=m: fo.rm_encode(r, m, 0),))
    add("reed_muller::rm_encode", "message too long", {"r": 1, "m": 3, "message": 16},
        (lambda: fo.rm_encode(1, 3, 16),))
    add("reed_muller::rm_decode", "word too long", {"r": 1, "m": 3, "word": 256},
        (lambda: fo.rm_decode(1, 3, 256),), out=out_dec)


def weight_rows() -> None:
    """Rows of the module weights."""
    ham = [1, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 0, 0, 1, 1, 1, 1, 1]
    golay_rows = golay24()
    tern = ternary_golay()
    codes = [
        (2, 4, 7, ham),
        (2, 12, 24, golay_rows),
        (3, 6, 11, tern),
        (5, 2, 4, [1, 1, 1, 1, 0, 1, 2, 3]),
        (7, 3, 6, [rng.randrange(7) for _ in range(18)]),
        (2, 3, 5, [1, 1, 0, 0, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0]),   # rank 2: row 3 = 1 + 2
        (13, 2, 20, [rng.randrange(13) for _ in range(40)]),
        (13, 2, 10, [rng.randrange(13) for _ in range(20)]),
    ]
    for p, k, n, g in codes:
        args = {"p": p, "n": n, "k": k, "generator": g}
        add("weights::weight_distribution", f"[{n},{k}] over GF({p})", args,
            (lambda p=p, k=k, n=n, g=g: fo.weight_distribution(p, k, n, g),
            lambda p=p, k=k, n=n, g=g: brute.weight_distribution(p, k, n, g)), out=out_list)
        a = fo.weight_distribution(p, k, n, g)
        add("weights::macwilliams", f"dual of [{n},{k}] over GF({p})",
            {"q": p, "n": n, "k": k, "a": a},
            (lambda p=p, k=k, n=n, a=a: fo.macwilliams(p, n, k, a),
            lambda p=p, k=k, n=n, a=a: cap_value(brute.macwilliams(p, n, k, a)),
            lambda p=p, k=k, n=n, g=g: cap_value(brute.dual_distribution(p, k, n, g))),
            out=out_list)
    for p, n, k, g in [(2, 0, 1, []), (2, 65, 1, [1] * 65), (2, 3, 0, []), (2, 3, 4, [1] * 12),
                       (3, 20, 16, [1] * 320), (2, 3, 1, [1, 2, 1]), (2, 3, 1, [1, 1])]:
        add("weights::weight_distribution", "invalid input",
            {"p": p, "n": n, "k": k, "generator": g},
            (lambda p=p, k=k, n=n, g=g: fo.weight_distribution(p, k, n, g),), out=out_list)
    for q, n, k, a in [(2, 3, 1, [1, 0, 0, 0]), (2, 3, 1, [1, 0, 1]), (2, 2, 2, [1, 3, 0]),
                       (1, 2, 1, [1, 0, 0]), (2, 65, 1, [1] + [0] * 64 + [1]),
                       (4294967295, 64, 1, [1, 4294967294] + [0] * 63)]:
        add("weights::macwilliams", "invalid input", {"q": q, "n": n, "k": k, "a": a},
            (lambda q=q, n=n, k=k, a=a: fo.macwilliams(q, n, k, a),), out=out_list)
    for q, n, j, x in [(2, 7, 0, 3), (2, 7, 3, 0), (2, 7, 3, 3), (3, 11, 5, 4), (4, 10, 10, 10),
                       (13, 64, 32, 17), (2, 64, 32, 32), (65521, 64, 7, 3),
                       (4294967295, 64, 32, 0), (4294967295, 64, 64, 1), (1, 3, 1, 1),
                       (2, 65, 1, 1), (2, 5, 6, 1), (2, 5, 1, 6)]:
        add("weights::krawtchouk", "Krawtchouk value", {"q": q, "n": n, "j": j, "x": x},
            (lambda q=q, n=n, j=j, x=x: fo.krawtchouk(q, n, j, x),
            lambda q=q, n=n, j=j, x=x: brute.krawtchouk(q, n, j, x) if q >= 2 and n <= 64 and
            j <= n and x <= n and abs(brute.krawtchouk(q, n, j, x)) <= fo.I128 else None))


def decoded_message(result: tuple[int, int] | None, shift: int) -> tuple[int, int, int] | None:
    """Add the systematic message to a route S decoder result, if available."""
    if result is None:
        return None
    return (result[0], result[0] >> shift, result[1])


def cap_value(v: int | list[int] | None, limit: int = fo.U64) -> int | list[int] | None:
    """Return v, or raise Overflow when a scalar or list entry exceeds the output limit."""
    values = [v] if isinstance(v, int) else v
    if values is not None and any(x > limit for x in values):
        fail("Overflow")
    return v


def golay24() -> list[int]:
    """Return a generator of the extended binary Golay code: [I | B] with the icosahedron B."""
    # B = J - A of the icosahedron in the cyclic quadratic-residue form: the [23, 12] cyclic
    # code with generator x^11 + x^10 + x^6 + x^5 + x^4 + x^2 + 1, extended by parity.
    g = [1, 0, 1, 0, 1, 1, 1, 0, 0, 0, 1, 1]
    rows = []
    for i in range(12):
        row = [0] * 23
        for j, c in enumerate(g):
            row[i + j] = c
        rows += [*row, sum(row) % 2]
    return rows


def ternary_golay() -> list[int]:
    """Return a generator of the [11, 6] ternary Golay code (cyclic, generator x^5 + ...)."""
    g = [2, 0, 1, 2, 1, 1]                         # x^5 + x^4 + 2x^3 + x^2 + 2 (lowest first)
    rows = []
    for i in range(6):
        row = [0] * 11
        for j, c in enumerate(g):
            row[i + j] = c
        rows += row
    return rows


def bound_rows() -> None:
    """Rows of the module bounds."""
    for q, n, r in [(2, 7, 1), (2, 23, 3), (3, 11, 2), (2, 64, 64), (4294967295, 4, 4),
                    (2, 128, 64), (65521, 9, 9), (4294967295, 5, 5), (1, 3, 1), (2, 3, 4)]:
        add("bounds::sphere_volume", "volume", {"q": q, "n": n, "r": r},
            (lambda q=q, n=n, r=r: fo.sphere_volume(q, n, r),
            lambda q=q, n=n, r=r: cap_value(brute.sphere_volume(q, n, r), fo.U128)
            if q >= 2 and r <= n else None))
    nds = [(7, 3), (23, 7), (24, 8), (11, 5), (15, 5), (16, 8), (31, 11), (127, 1), (128, 64),
           (127, 127), (10, 1)]
    for q in [2, 3, 4, 256]:
        for n, d in nds:
            for fn, ofn, sfn in [
                    ("singleton_bound", fo.singleton_bound, lambda q, n, d: q ** (n - d + 1)
                     if q ** (n - d + 1) <= fo.U128 else fail("Overflow")),
                    ("hamming_bound", fo.hamming_bound, lambda q, n, d: brute.hamming_bound(
                        q, n, d) if q**n <= fo.U128 else fail("Overflow")),
                    ("gilbert_varshamov_bound", fo.gilbert_varshamov_bound,
                     lambda q, n, d: brute.gilbert_varshamov_bound(q, n, d)
                     if q**n <= fo.U128 else fail("Overflow"))]:
                add(f"bounds::{fn}", "bound", {"q": q, "n": n, "d": d},
                    (lambda q=q, n=n, d=d, ofn=ofn: ofn(q, n, d),
                    lambda q=q, n=n, d=d, sfn=sfn: sfn(q, n, d)))
    for fn in ["singleton_bound", "hamming_bound", "gilbert_varshamov_bound"]:
        for q, n, d in [(1, 5, 3), (2, 0, 1), (2, 5, 0), (2, 5, 6)]:
            add(f"bounds::{fn}", "invalid input", {"q": q, "n": n, "d": d},
                (lambda q=q, n=n, d=d, fn=fn: getattr(fo, fn)(q, n, d),))
    for n, d in [(7, 4), (8, 4), (9, 5), (10, 5), (11, 5), (12, 5), (13, 5), (15, 8), (16, 8),
                 (17, 8), (31, 16), (30, 15), (31, 15), (5, 5), (12, 6), (3, 1), (1, 1), (0, 0),
                 (4, 5)]:
        add("bounds::plotkin_bound", "binary Plotkin bound", {"n": n, "d": d},
            (lambda n=n, d=d: fo.plotkin_bound(n, d),
            lambda n=n, d=d: brute.plotkin_bound(n, d) if 1 <= d <= n else None))
    for q, k, d in [(2, 4, 3), (2, 12, 8), (3, 6, 5), (2, 1, 1), (4, 3, 100), (256, 10, 1000),
                    (2, 64, 1 << 62), (2, 100, (1 << 63) + 1), (1, 1, 1), (2, 0, 1), (2, 1, 0)]:
        add("bounds::griesmer_length", "Griesmer length", {"q": q, "k": k, "d": d},
            (lambda q=q, k=k, d=d: fo.griesmer_length(q, k, d),
            lambda q=q, k=k, d=d: cap_value(brute.griesmer_length(q, k, d), fo.U64)
            if q >= 2 and k >= 1 and d >= 1 else None))


def rs_rows() -> None:
    """Rows of the modules reed_solomon and rs_decode."""
    codes = [(7, 6, 2, 3), (7, 6, 4, 5), (13, 12, 6, 2), (13, 6, 2, 4), (17, 16, 8, 3),
             (5, 4, 2, 2), (257, 64, 32, pow(3, 4, 257)), (65537, 64, 50, pow(3, 1024, 65537)),
             (4294967291, 10, 4, pow(fo.primitive_root(4294967291), 429496729, 4294967291))]
    for p, n, k, alpha in codes:
        base = {"p": p, "n": n, "k": k, "alpha": alpha}
        add("reed_solomon::rs_generator", "generator", base,
            (lambda p=p, n=n, k=k, a=alpha: fo.rs_generator(p, n, k, a),
            lambda p=p, n=n, k=k, a=alpha: brute.rs_generator(p, n, k, a)), out=out_list)
        t = (n - k) // 2
        for j in range(3):
            msg = [rng.randrange(p) for _ in range(k)] if j else [0] * k
            add("reed_solomon::rs_encode", "systematic encode", {**base, "message": msg},
                (lambda p=p, n=n, k=k, a=alpha, msg=msg: fo.rs_encode(p, n, k, a, msg),
                lambda p=p, n=n, k=k, a=alpha, msg=msg: brute.rs_encode(p, n, k, a, msg)),
                out=out_list)
            c = fo.rs_encode(p, n, k, alpha, msg)
            for e in sorted({0, 1, t, t + 1, n - k}):
                w = list(c)
                for i in rng.sample(range(n), min(e, n)):
                    w[i] = (w[i] + rng.randrange(1, p)) % p
                args = {**base, "word": w}
                add("reed_solomon::rs_syndromes", f"{e} errors", args,
                    (lambda p=p, n=n, k=k, a=alpha, w=w: fo.rs_syndromes(p, n, k, a, w),
                    lambda p=p, n=n, k=k, a=alpha, w=w: brute.rs_syndromes(p, n, k, a, w)),
                    out=out_list)
                known = (lambda c=c, e=e: (c, e)) if e <= t else None
                add("rs_decode::rs_decode", f"{e} errors", args,
                    (lambda p=p, n=n, k=k, a=alpha, w=w: fo.rs_decode(p, n, k, a, w),
                    (lambda p=p, n=n, k=k, a=alpha, w=w: brute.rs_decode(p, n, k, a, w))
                    if e > t else known),
                    out=lambda v: kv({"out": v[0], "errors": v[1]}))
    for p, n, k, alpha in [(7, 1, 1, 3), (7, 65, 2, 3), (7, 6, 0, 3), (7, 6, 6, 3), (7, 6, 2, 2),
                           (7, 6, 2, 0), (7, 3, 1, 3)]:
        base = {"p": p, "n": n, "k": k, "alpha": alpha}
        add("reed_solomon::rs_generator", "invalid input", base,
            (lambda p=p, n=n, k=k, a=alpha: fo.rs_generator(p, n, k, a),), out=out_list)
    add("reed_solomon::rs_encode", "message of the wrong length",
        {"p": 7, "n": 6, "k": 2, "alpha": 3, "message": [1, 2, 3]},
        (lambda: fo.rs_encode(7, 6, 2, 3, [1, 2, 3]),), out=out_list)
    add("reed_solomon::rs_syndromes", "coefficient not below p",
        {"p": 7, "n": 6, "k": 2, "alpha": 3, "word": [1, 2, 3, 4, 5, 7]},
        (lambda: fo.rs_syndromes(7, 6, 2, 3, [1, 2, 3, 4, 5, 7]),), out=out_list)
    add("rs_decode::rs_decode", "word of the wrong length",
        {"p": 7, "n": 6, "k": 2, "alpha": 3, "word": [1, 2, 3]},
        (lambda: fo.rs_decode(7, 6, 2, 3, [1, 2, 3]),),
        out=lambda v: kv({"out": v[0], "errors": v[1]}))


def bch_rows() -> None:
    """Rows of the modules bch and bch_decode."""
    for m, prim, ts in [(2, 0b111, [1]), (3, 0b1011, [1, 3]), (4, 0b10011, [1, 2, 3, 5]),
                        (5, 0b100101, [1, 2, 3, 5, 7]), (6, 0b1000011, [1, 2, 3, 4, 7, 10]),
                        (6, 0b1100001, [2])]:
        for t in ts:
            base = {"m": m, "prim": prim, "t": t}
            add("bch::bch_generator", "generator", base,
                (lambda m=m, prim=prim, t=t: fo.bch_generator(m, prim, t),
                lambda m=m, prim=prim, t=t: brute.bch_generator(m, prim, t)))
            add("bch::bch_dimension", "dimension", base,
                (lambda m=m, prim=prim, t=t: fo.bch_dimension(m, prim, t),
                lambda m=m, prim=prim, t=t: (1 << m) - 1 - (brute.bch_generator(
                    m, prim, t).bit_length() - 1)))
            n = (1 << m) - 1
            k = fo.bch_dimension(m, prim, t)
            g = fo.bch_generator(m, prim, t)
            for j in range(3):
                msg = rng.randrange(1 << k) if j else (1 << k) - 1
                add("bch::bch_encode", "systematic encode", {**base, "message": msg},
                    (lambda m=m, prim=prim, t=t, msg=msg: fo.bch_encode(m, prim, t, msg),
                    lambda msg=msg, g=g, n=n, k=k: (msg << (n - k)) ^ unbits(lo(gt.gf_rem(
                        hi(bits(msg << (n - k))), hi(bits(g)), 2, ZZ)))))
                c = fo.bch_encode(m, prim, t, msg)
                for e in sorted({0, 1, t, t + 1}):
                    w = c
                    for i in rng.sample(range(n), e):
                        w ^= 1 << i
                    args = {**base, "word": w}
                    add("bch::bch_syndromes", f"{e} errors", args,
                        (lambda m=m, prim=prim, t=t, w=w: fo.bch_syndromes(m, prim, t, w),
                        lambda m=m, prim=prim, t=t, w=w: brute.bch_syndromes(m, prim, t, w)),
                        out=out_list)
                    known = (lambda c=c, msg=msg, e=e: (c, msg, e)) if e <= t else None
                    add("bch_decode::bch_decode", f"{e} errors", args,
                        (lambda m=m, prim=prim, t=t, w=w: fo.bch_decode(m, prim, t, w),
                        (lambda m=m, prim=prim, t=t, w=w, n=n, k=k: decoded_message(
                            brute.bch_decode(m, prim, t, w), n - k))
                        if e > t else known), out=out_dec)
    for m, prim, t in [(1, 0b11, 1), (7, 0b10001001, 1), (4, 0b11111, 1), (4, 0b10011, 0),
                       (4, 0b10011, 8), (4, 0b1011, 1), (4, 0b100011, 1)]:
        base = {"m": m, "prim": prim, "t": t}
        add("bch::bch_generator", "invalid input", base,
            (lambda m=m, prim=prim, t=t: fo.bch_generator(m, prim, t),))
        add("bch::bch_dimension", "invalid input", base,
            (lambda m=m, prim=prim, t=t: fo.bch_dimension(m, prim, t),))
    add("bch::bch_encode", "message too long", {"m": 4, "prim": 0b10011, "t": 2, "message": 128},
        (lambda: fo.bch_encode(4, 0b10011, 2, 128),))
    add("bch::bch_syndromes", "word too long", {"m": 4, "prim": 0b10011, "t": 2, "word": 1 << 15},
        (lambda: fo.bch_syndromes(4, 0b10011, 2, 1 << 15),), out=out_list)
    add("bch_decode::bch_decode", "word too long",
        {"m": 4, "prim": 0b10011, "t": 2, "word": 1 << 15},
        (lambda: fo.bch_decode(4, 0b10011, 2, 1 << 15),), out=out_dec)


def bits(v: int) -> list[int]:
    """Return the bit list of a mask, lowest first."""
    return [v >> i & 1 for i in range(v.bit_length())]


def unbits(a: list[int]) -> int:
    """Return the mask of a bit list."""
    return sum(c << i for i, c in enumerate(a))


# ------------------------------------------------------------------ output


def header(date: str, density: int = 1) -> list[str]:
    """Return the header lines of values.tsv (one more line when density is above 1)."""
    extra = [] if density == 1 else [
        (f"# density: {density}; today's rows plus rows of {density - 1} more seeded passes of"
         " every"
        " family (same routes and checks, same file rules); a repeated row is kept once")]
    return [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python "
        f"{sys.version.split()[0]}; sympy {sympy.__version__}; date {date}"),
        ("# file: exact values of every function of the plan; every value is an integer, a"
        " boolean or a list of integers; a test compares by equality (no tolerance)"),
        ("# columns: function (module::name); case; args (name=value pairs in the order of the"
        " signature, ';' between them; a list is [a,b,...], lowest degree first for a"
        " polynomial); error ('-' or the error: InvalidInput:<name>, NoInverse, NoValue,"
        " Overflow, DecodingFailure); out (name=value pairs of the result, '-' for an error"
        " row; a factor list is [coefficients]^count joined by '|', '-' when empty); routes"
        " (the routes that gave this value: O always, S and X where the case allows)"),
        ("# route O: tools/oracle/formulas.py (definitions and textbook methods in exact Python"
        " integers); route S: tools/oracle/brute.py (search, linear systems, generating"
        " functions, the codeword before the errors); route X: sympy (galoistools, ntheory)"),
        *extra,
    ]


def all_families() -> None:
    """Run every family once with the current rng."""
    field_rows()
    poly_rows()
    ext_rows()
    irreducible_rows()
    factor_rows()
    hamming_rows()
    reed_muller_rows()
    weight_rows()
    bound_rows()
    rs_rows()
    bch_rows()


FRESH = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"


def fresh_inputs() -> frozenset[tuple[str, ...]]:
    """Return the (function, args) pairs of the fresh points (empty without the file)."""
    if not FRESH.is_file():
        return frozenset()
    lines = [x for x in FRESH.read_text().splitlines() if not x.startswith(("#", "function\t"))]
    return frozenset((c[0], c[2]) for c in (x.split("\t") for x in lines) if len(c) == 6)


def dedupe(base: int, fresh: frozenset[tuple[str, ...]] = frozenset()) -> None:
    """Keep the first base rows as they are; drop a later row that repeats an earlier one.

    A later row whose (function, args) is in fresh (the inputs of
    tests/sverif/generated/fresh_points.tsv) is dropped as well: the
    fresh points must stay inputs that no fixture row has.
    """
    seen = {tuple(r) for r in ROWS[:base]}
    kept = ROWS[:base]
    for r in ROWS[base:]:
        if tuple(r) not in seen and tuple(r[:3:2]) not in fresh:
            seen.add(tuple(r))
            kept.append(r)
    ROWS[:] = kept


def main() -> int:
    """Generate the fixtures and the MANIFEST."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--density", type=int, default=1,
                    help="K times the points per family; K > 1 needs --out")
    ap.add_argument("--out", type=pathlib.Path, default=None,
                    help="output folder (default tests/fixtures; required when K > 1)")
    args = ap.parse_args()
    date, density = args.date, args.density
    if density < 1:
        ap.error("--density must be at least 1")
    fix = FIX
    if density > 1:
        if args.out is None:
            ap.error("--density above 1 needs --out")
        fix = args.out.resolve()
        if fix == FIX.resolve():
            ap.error("--out must not be tests/fixtures")
    elif args.out is not None:
        fix = args.out.resolve()
    all_families()
    base = len(ROWS)
    DENSE_PASS[0] = True
    for j in range(1, density):
        rng.seed(20261201 + j)
        all_families()
    dedupe(base, fresh_inputs() if density > 1 else frozenset())
    cols = ["function", "case", "args", "error", "out", "routes"]
    lines = [*header(date, density), "\t".join(cols)] + ["\t".join(r) for r in ROWS]
    fix.mkdir(parents=True, exist_ok=True)
    (fix / "values.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
    man = [("# sha256 of each fixture file and of the generator sources; rows = data rows (0 for"
           " a source file). Written by tools/oracle/gen_fixtures.py; checked by"
           " tools/check_fixtures.py.")]
    data = (fix / "values.tsv").read_bytes()
    man.append(f"{hashlib.sha256(data).hexdigest()}  {len(ROWS)}  tests/fixtures/values.tsv")
    for rel in SOURCES:
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        man.append(f"{digest}  0  {rel}")
    (fix / "MANIFEST").write_text("\n".join(man) + "\n", encoding="utf-8")
    counts: dict[str, list[int]] = {}
    for r in ROWS:
        c = counts.setdefault(r[0], [0, 0])
        c[0 if r[3] == "-" else 1] += 1
    for fn, (v, e) in sorted(counts.items()):
        print(f"{fn}\t{v}\t{e}")
    print(f"rows {len(ROWS)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
