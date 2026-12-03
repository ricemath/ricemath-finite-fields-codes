"""Route O of the fixtures: the definitions and the textbook methods, in exact Python integers.

Every function here is written new from the mathematics (no code of another library was read
or copied). A polynomial is a list of coefficients, lowest degree first, trimmed (no trailing
zeros; [] is the zero polynomial). A function that has no value raises OracleError with the
error text of the fixture (InvalidInput:<name>, NoInverse, NoValue, Overflow,
DecodingFailure).
"""

from __future__ import annotations

import itertools
import math
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

MAX_DEGREE = 64
MAX_EXT_DEGREE = 32
U64 = (1 << 64) - 1
U128 = (1 << 128) - 1
I128 = (1 << 127) - 1


class OracleError(Exception):
    """A function has no value; the text is the fixture error text."""


def bad(name: str) -> OracleError:
    """Return the InvalidInput error of the argument name."""
    return OracleError(f"InvalidInput:{name}")


# Integer arithmetic and GF(p).


def is_prime(n: int) -> bool:
    """Return whether n is a prime, by trial division."""
    if n < 2:
        return False
    i = 2
    while i * i <= n:
        if n % i == 0:
            return False
        i += 1
    return True


def prime_factors(n: int) -> list[int]:
    """Return the distinct prime factors of n >= 1 by trial division, ascending."""
    out, q = [], 2
    while q * q <= n:
        if n % q == 0:
            out.append(q)
            while n % q == 0:
                n //= q
        q += 1
    if n > 1:
        out.append(n)
    return out


def field_new(p: int) -> int:
    """Return p when it is a prime (Fp::new)."""
    if not is_prime(p):
        error_message = "p"
        raise bad(error_message)
    return p


def mult_order(a: int, p: int) -> int:
    """Return the multiplicative order of a nonzero a modulo the prime p."""
    a %= p
    if a == 0:
        error_message = "a"
        raise bad(error_message)
    e = p - 1
    for q in prime_factors(p - 1):
        while e % q == 0 and pow(a, e // q, p) == 1:
            e //= q
    return e


def primitive_root(p: int) -> int:
    """Return the least g in 1..p of order p - 1."""
    return next(g for g in range(1, p) if mult_order(g, p) == p - 1)


def field_inv(a: int, p: int) -> int:
    """Return the inverse of a modulo p."""
    if a % p == 0:
        error_message = "NoInverse"
        raise OracleError(error_message)
    return pow(a, p - 2, p)


# ---------------------------------------------------------------- polynomials over GF(p)


def trim(a: list[int]) -> list[int]:
    """Return a without trailing zeros."""
    a = list(a)
    while a and a[-1] == 0:
        a.pop()
    return a


def check_poly(name: str, a: list[int], p: int) -> list[int]:
    """Check a polynomial argument (coefficients below p, degree at most MAX_DEGREE)."""
    if any(c >= p for c in a):
        raise bad(name)
    a = trim(a)
    if len(a) - 1 > MAX_DEGREE:
        raise bad(name)
    return a


def padd(a: list[int], b: list[int], p: int) -> list[int]:
    """Return a + b."""
    n = max(len(a), len(b))
    return trim([((a[i] if i < len(a) else 0) + (b[i] if i < len(b) else 0)) % p
                 for i in range(n)])


def psub(a: list[int], b: list[int], p: int) -> list[int]:
    """Return a - b."""
    n = max(len(a), len(b))
    return trim([((a[i] if i < len(a) else 0) - (b[i] if i < len(b) else 0)) % p
                 for i in range(n)])


def pscale(a: list[int], c: int, p: int) -> list[int]:
    """Return c a."""
    return trim([x * c % p for x in a])


def pmul(a: list[int], b: list[int], p: int) -> list[int]:
    """Return a b."""
    if not a or not b:
        return []
    out = [0] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            out[i + j] = (out[i + j] + x * y) % p
    return trim(out)


def pdivmod(a: list[int], b: list[int], p: int) -> tuple[list[int], list[int]]:
    """Return (q, r) with a = q b + r, deg r < deg b."""
    b = trim(b)
    if not b:
        error_message = "b"
        raise bad(error_message)
    inv = pow(b[-1], p - 2, p)
    r = trim(a)
    q = [0] * max(len(r) - len(b) + 1, 0)
    while len(r) >= len(b):
        shift = len(r) - len(b)
        t = r[-1] * inv % p
        q[shift] = t
        for j, y in enumerate(b):
            r[shift + j] = (r[shift + j] - t * y) % p
        r = trim(r)
    return trim(q), r


def prem(a: list[int], b: list[int], p: int) -> list[int]:
    """Return a mod b."""
    return pdivmod(a, b, p)[1]


def pmonic(a: list[int], p: int) -> list[int]:
    """Return a divided by its leading coefficient."""
    a = trim(a)
    if not a:
        return []
    return pscale(a, pow(a[-1], p - 2, p), p)


def pgcd(a: list[int], b: list[int], p: int) -> list[int]:
    """Return the monic gcd of a and b (zero when both are zero)."""
    a, b = trim(a), trim(b)
    while b:
        a, b = b, prem(a, b, p)
    return pmonic(a, p)


def peval(a: list[int], x: int, p: int) -> int:
    """Return a(x) by Horner's rule."""
    acc = 0
    for c in reversed(a):
        acc = (acc * x + c) % p
    return acc


def pderiv(a: list[int], p: int) -> list[int]:
    """Return the formal derivative."""
    return trim([i * a[i] % p for i in range(1, len(a))])


def pmulmod(a: list[int], b: list[int], m: list[int], p: int) -> list[int]:
    """Return a b mod m."""
    return prem(pmul(a, b, p), m, p)


def ppowmod(a: list[int], e: int, m: list[int], p: int) -> list[int]:
    """Return a^e mod m (a^0 = 1 mod m)."""
    acc = prem([1], m, p)
    base = prem(a, m, p)
    while e:
        if e & 1:
            acc = pmulmod(acc, base, m, p)
        base = pmulmod(base, base, m, p)
        e >>= 1
    return acc


def poly_index(a: list[int], p: int) -> int:
    """Return the integer sum a_i p^i of the coefficients below the leading one (sort key)."""
    return sum(c * p**i for i, c in enumerate(a[:-1]))


def factor_key(f: list[int], p: int) -> tuple[int, int]:
    """Return the sort key of a monic factor: degree, then the integer of poly_index."""
    return (len(f) - 1, poly_index(f, p))


def monic_of_index(n: int, m: int, p: int) -> list[int]:
    """Return the monic polynomial of degree m whose lower coefficients are the digits of n."""
    out = []
    for _ in range(m):
        out.append(n % p)
        n //= p
    return [*out, 1]


# ---------------------------------------------------------------- GF(p^m) = GF(p)[x]/(f)


def ext_new(p: int, modulus: list[int]) -> int:
    """Check an extension field modulus (monic, degree 1..MAX_EXT_DEGREE); return m."""
    if any(c >= p for c in modulus):
        error_message = "modulus"
        raise bad(error_message)
    f = trim(modulus)
    if len(f) < 2 or len(f) - 1 > MAX_EXT_DEGREE or f[-1] != 1:
        error_message = "modulus"
        raise bad(error_message)
    return len(f) - 1


def ext_elem(name: str, a: list[int], p: int, m: int) -> list[int]:
    """Check an element argument (exactly m coefficients below p)."""
    if len(a) != m or any(c >= p for c in a):
        raise bad(name)
    return a


def pad(a: list[int], m: int) -> list[int]:
    """Return a padded with zeros to m entries."""
    return list(a) + [0] * (m - len(a))


def ext_mul(p: int, f: list[int], a: list[int], b: list[int]) -> list[int]:
    """Return a b in GF(p)[x]/(f), m entries."""
    return pad(pmulmod(trim(a), trim(b), f, p), len(f) - 1)


def ext_inv(p: int, f: list[int], a: list[int]) -> list[int]:
    """Return the inverse of a modulo f by the extended Euclidean algorithm."""
    r0, r1 = list(f), trim(a)
    s0, s1 = [], [1]
    if not r1:
        error_message = "NoInverse"
        raise OracleError(error_message)
    while r1:
        q, r = pdivmod(r0, r1, p)
        r0, r1 = r1, r
        s0, s1 = s1, psub(s0, pmul(q, s1, p), p)
    if len(r0) != 1:
        error_message = "NoInverse"
        raise OracleError(error_message)
    return pad(pscale(s0, pow(r0[0], p - 2, p), p), len(f) - 1)


def ext_pow(p: int, f: list[int], a: list[int], e: int) -> list[int]:
    """Return a^e (a^0 = 1)."""
    return pad(ppowmod(trim(a), e, f, p), len(f) - 1)


def mult_matrix(p: int, f: list[int], a: list[int]) -> list[list[int]]:
    """Return the matrix M of multiplication by a: column j holds a x^j mod f."""
    m = len(f) - 1
    cols = [pad(pmulmod(trim(a), [0] * j + [1], f, p), m) for j in range(m)]
    return [[cols[j][i] for j in range(m)] for i in range(m)]


def det_mod(mat: list[list[int]], p: int) -> int:
    """Return the determinant modulo p by Gaussian elimination."""
    mat = [row[:] for row in mat]
    n, det = len(mat), 1
    for c in range(n):
        piv = next((r for r in range(c, n) if mat[r][c] % p), None)
        if piv is None:
            return 0
        if piv != c:
            mat[c], mat[piv] = mat[piv], mat[c]
            det = -det
        det = det * mat[c][c] % p
        inv = pow(mat[c][c], p - 2, p)
        for r in range(c + 1, n):
            t = mat[r][c] * inv % p
            mat[r] = [(x - t * y) % p for x, y in zip(mat[r], mat[c], strict=True)]
    return det % p


def ext_trace(p: int, f: list[int], a: list[int]) -> int:
    """Return the trace of the multiplication map by a."""
    mat = mult_matrix(p, f, a)
    return sum(mat[i][i] for i in range(len(mat))) % p


def ext_norm(p: int, f: list[int], a: list[int]) -> int:
    """Return the determinant of the multiplication map by a."""
    return det_mod(mult_matrix(p, f, a), p)


# ---------------------------------------------------------------- irreducibility


def check_f(f: list[int], p: int) -> list[int]:
    """Check a polynomial argument f of degree >= 1."""
    f = check_poly("f", f, p)
    if len(f) < 2:
        error_message = "f"
        raise bad(error_message)
    return f


def rabin_irreducible(f: list[int], p: int) -> bool:
    """Return whether f (degree n >= 1) is irreducible, by Rabin's test."""
    f = pmonic(f, p)
    n = len(f) - 1
    x = [0, 1]

    def frob_power(k: int) -> list[int]:
        h = prem(x, f, p)
        for _ in range(k):
            h = ppowmod(h, p, f, p)
        return h

    if psub(frob_power(n), prem(x, f, p), p):
        return False
    return all(pgcd(psub(frob_power(n // q), prem(x, f, p), p), f, p) == [1]
               for q in prime_factors(n))


def order_of_x(f: list[int], p: int) -> int:
    """Return the order of x modulo an irreducible f with f(0) != 0."""
    f = check_f(f, p)
    if f[0] == 0:
        error_message = "f"
        raise bad(error_message)
    if not rabin_irreducible(f, p):
        error_message = "f"
        raise bad(error_message)
    m = len(f) - 1
    big = p**m - 1
    if big > U64:
        error_message = "Overflow"
        raise OracleError(error_message)
    e = big
    for q in prime_factors_big(big):
        while e % q == 0 and ppowmod([0, 1], e // q, f, p) == [1]:
            e //= q
    return e


def prime_factors_big(n: int) -> list[int]:
    """Return the distinct prime factors of n < 2^64 (trial division, then Pollard rho)."""
    out, q = set(), 2
    while q < 1 << 16 and q * q <= n:
        if n % q == 0:
            out.add(q)
            while n % q == 0:
                n //= q
        q += 1
    stack = [n] if n > 1 else []
    while stack:
        v = stack.pop()
        if miller_rabin(v):
            out.add(v)
            continue
        d = rho(v)
        stack += [d, v // d]
    return sorted(out)


def miller_rabin(n: int) -> bool:
    """Return whether n < 2^64 is a prime (deterministic bases)."""
    if n < 2:
        return False
    for q in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37):
        if n % q == 0:
            return n == q
    d, s = n - 1, 0
    while d % 2 == 0:
        d //= 2
        s += 1
    for b in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37):
        x = pow(b, d, n)
        if x in (1, n - 1):
            continue
        for _ in range(s - 1):
            x = x * x % n
            if x == n - 1:
                break
        else:
            return False
    return True


def rho(n: int) -> int:
    """Return a proper divisor of the composite n by Pollard's rho method (Floyd form)."""
    c = 1
    while True:
        x = y = 2
        d = 1
        while d == 1:
            x = (x * x + c) % n
            y = (y * y + c) % n
            y = (y * y + c) % n
            d = math.gcd(abs(x - y), n)
        if d != n:
            return d
        c += 1


def is_primitive(f: list[int], p: int) -> bool:
    """Return whether f is primitive: irreducible, f(0) != 0, x of order p^m - 1."""
    f = check_f(f, p)
    if f[0] == 0 or not rabin_irreducible(f, p):
        return False
    m = len(f) - 1
    if p**m - 1 > U64:
        error_message = "Overflow"
        raise OracleError(error_message)
    return order_of_x(f, p) == p**m - 1


def candidates(m: int, p: int) -> Iterator[list[int]]:
    """Yield the monic polynomials of degree m in the search order of first_irreducible.

    Order: by the height h = the largest lower coefficient (h = 0, 1, ..., p - 1), then by
    the integer N = sum c_i p^i of the lower coefficients. Within one height this is the
    counting order of the digit vectors in base h + 1 (the top digit c_(m-1) most significant).
    """
    for h in range(p):
        digits = [0] * m
        while True:
            if max(digits, default=0) == h:
                yield [*digits, 1]
            i = 0
            while i < m and digits[i] == h:
                digits[i] = 0
                i += 1
            if i == m:
                break
            digits[i] += 1


def first_irreducible(m: int, p: int) -> list[int]:
    """Return the first monic irreducible polynomial of degree m (candidates order)."""
    if not 1 <= m <= MAX_DEGREE:
        error_message = "m"
        raise bad(error_message)
    return next(f for f in candidates(m, p) if rabin_irreducible(f, p))


def first_primitive(m: int, p: int) -> list[int]:
    """Return the first monic primitive polynomial of degree m (candidates order)."""
    if not 1 <= m <= MAX_DEGREE:
        error_message = "m"
        raise bad(error_message)
    if p**m - 1 > U64:
        error_message = "Overflow"
        raise OracleError(error_message)
    return next(f for f in candidates(m, p) if is_primitive(f, p))


# ---------------------------------------------------------------- factoring


def pth_root(f: list[int], p: int) -> list[int]:
    """Return g with g(x)^p = f(x) when f' = 0 (the coefficients at multiples of p)."""
    return trim([f[i] for i in range(0, len(f), p)])


def squarefree(f: list[int], p: int) -> list[tuple[list[int], int]]:
    """Return the square-free factorization [(g_i, i)] of f, sorted by i (Yun, char p form)."""
    f = check_poly("f", f, p)
    if not f:
        error_message = "f"
        raise bad(error_message)
    out: dict[int, list[int]] = {}

    def run(f: list[int], mult: int) -> None:
        f = pmonic(f, p)
        if len(f) <= 1:
            return
        d = pderiv(f, p)
        if not d:
            run(pth_root(f, p), mult * p)
            return
        c = pgcd(f, d, p)
        w = pdivmod(f, c, p)[0]
        i = 1
        while len(w) > 1:
            y = pgcd(w, c, p)
            z = pdivmod(w, y, p)[0]
            if len(z) > 1:
                out[i * mult] = pmul(out.get(i * mult, [1]), z, p)
            i += 1
            w = y
            c = pdivmod(c, y, p)[0]
        if len(c) > 1:
            run(pth_root(c, p), mult * p)

    run(f, 1)
    return [(pmonic(g, p), i) for i, g in sorted(out.items())]


def ddf(f: list[int], p: int) -> list[tuple[list[int], int]]:
    """Return the distinct-degree factorization [(g_d, d)] of a square-free f."""
    f = check_poly("f", f, p)
    if not f:
        error_message = "f"
        raise bad(error_message)
    f = pmonic(f, p)
    if len(f) > 1 and pgcd(f, pderiv(f, p), p) != [1]:
        error_message = "f"
        raise bad(error_message)
    out = []
    h = prem([0, 1], f, p) if len(f) > 1 else []
    d = 0
    while len(f) - 1 >= 2 * (d + 1):
        d += 1
        h = ppowmod(h, p, f, p)
        g = pgcd(psub(h, [0, 1], p), f, p)
        if len(g) > 1:
            out.append((g, d))
            f = pdivmod(f, g, p)[0]
            h = prem(h, f, p)
    if len(f) > 1:
        out.append((f, len(f) - 1))
    return out


def split_value(a: list[int], h: list[int], d: int, p: int) -> list[int]:
    """Return the splitting polynomial of a modulo h for factors of degree d.

    p odd: a^((p^d - 1)/2) - 1, with the exponent as (1 + p + ... + p^(d-1)) (p - 1)/2.
    p = 2: the trace a + a^2 + ... + a^(2^(d-1)).
    """
    if p == 2:
        t, s = [], prem(a, h, p)
        for _ in range(d):
            t = padd(t, s, p)
            s = pmulmod(s, s, h, p)
        return t
    b, s = prem([1], h, p), prem(a, h, p)
    for _ in range(d):
        b = pmulmod(b, s, h, p)
        s = ppowmod(s, p, h, p)
    return psub(ppowmod(b, (p - 1) // 2, h, p), [1], p)


class SplitMix64:
    """The splitmix64 sequence for the trial polynomials of the equal-degree split.

    Add 0x9E3779B97F4A7C15 to the state, then apply two xor-shift-multiply steps.
    """

    def __init__(self) -> None:
        """Start at state 0."""
        self.state = 0

    def next(self) -> int:
        """Return the next 64-bit value."""
        self.state = (self.state + 0x9E3779B97F4A7C15) & U64
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & U64
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & U64
        return z ^ (z >> 31)


def edf(f: list[int], d: int, p: int) -> list[list[int]]:
    """Return the monic irreducible factors (all of degree d) of a square-free f, sorted.

    Cantor-Zassenhaus. Each unsplit part u (deg u > d) takes the trial polynomial a with the
    coefficients c_i = next() mod p, i < deg u, from one splitmix64 sequence (seed 0) that
    runs through the whole call.
    """
    f = check_poly("f", f, p)
    if len(f) < 2:
        error_message = "f"
        raise bad(error_message)
    n = len(f) - 1
    if not 1 <= d <= n or n % d:
        error_message = "d"
        raise bad(error_message)
    f = pmonic(f, p)
    parts = ddf(f, p)
    if len(parts) != 1 or parts[0][1] != d:
        error_message = "f"
        raise bad(error_message)
    rng = SplitMix64()
    done, todo = [], [f]
    while todo:
        h = todo.pop()
        if len(h) - 1 == d:
            done.append(h)
            continue
        a = trim([rng.next() % p for _ in range(len(h) - 1)])
        g = pgcd(split_value(a, h, d, p), h, p)
        if 1 < len(g) < len(h):
            todo += [g, pdivmod(h, g, p)[0]]
        else:
            todo.append(h)
    return sorted(done, key=lambda g: factor_key(g, p))


def index_poly(n: int, p: int) -> list[int]:
    """Return the polynomial whose coefficients are the base-p digits of n."""
    out = []
    while n:
        out.append(n % p)
        n //= p
    return out


def factor(f: list[int], p: int) -> list[tuple[list[int], int]]:
    """Return the factorization [(irreducible monic, multiplicity)] of f, sorted."""
    out = []
    for g, i in squarefree(f, p):
        for h, d in ddf(g, p):
            out += [(q, i) for q in edf(h, d, p)]
    return sorted(out, key=lambda t: factor_key(t[0], p))


# ---------------------------------------------------------------- Hamming codes


def hamming_n(r: int) -> int:
    """Return n = 2^r - 1 after the range check of r."""
    if not 2 <= r <= 6:
        error_message = "r"
        raise bad(error_message)
    return (1 << r) - 1


def data_positions(r: int) -> list[int]:
    """Return the positions 1..n that are not powers of two, ascending."""
    n = (1 << r) - 1
    return [i for i in range(1, n + 1) if i & (i - 1)]


def hamming_encode(r: int, msg: int) -> int:
    """Return the codeword of msg: data bits at the non-power-of-two positions."""
    n = hamming_n(r)
    k = n - r
    if msg >> k:
        error_message = "message"
        raise bad(error_message)
    word = 0
    for j, pos in enumerate(data_positions(r)):
        if msg >> j & 1:
            word |= 1 << (pos - 1)
    s = hamming_syn_raw(r, word)
    for b in range(r):
        if s >> b & 1:
            word |= 1 << ((1 << b) - 1)
    return word


def hamming_syn_raw(r: int, word: int) -> int:
    """Return the XOR of the positions of the set bits of word."""
    s = 0
    for i in range((1 << r) - 1):
        if word >> i & 1:
            s ^= i + 1
    return s


def hamming_syndrome(r: int, word: int) -> int:
    """Return the syndrome (XOR of positions of set bits)."""
    n = hamming_n(r)
    if word >> n:
        error_message = "word"
        raise bad(error_message)
    return hamming_syn_raw(r, word)


def hamming_message(r: int, word: int) -> int:
    """Return the data bits of a codeword."""
    return sum(1 << j for j, pos in enumerate(data_positions(r)) if word >> (pos - 1) & 1)


def hamming_decode(r: int, word: int) -> tuple[int, int, int]:
    """Return (codeword, message, errors): flip the bit at the syndrome position."""
    s = hamming_syndrome(r, word)
    c = word ^ (1 << (s - 1)) if s else word
    return c, hamming_message(r, c), int(s != 0)


def ext_hamming_encode(r: int, msg: int) -> int:
    """Return the Hamming codeword with the overall parity bit at bit 2^r - 1."""
    if not 2 <= r <= 6:
        error_message = "r"
        raise bad(error_message)
    c = hamming_encode(r, msg)
    return c | ((c).bit_count() & 1) << ((1 << r) - 1)


def ext_hamming_decode(r: int, word: int) -> tuple[int, int, int]:
    """Return (codeword, message, errors) of the extended Hamming code; double error fails."""
    if not 2 <= r <= 6:
        error_message = "r"
        raise bad(error_message)
    n = 1 << r
    if n < 64 and word >> n:
        error_message = "word"
        raise bad(error_message)
    low = word & ((1 << (n - 1)) - 1)
    s = hamming_syn_raw(r, low)
    par = (word).bit_count() & 1
    if s == 0 and par == 0:
        c = word
    elif par == 1:
        c = word ^ (1 << (s - 1)) if s else word ^ (1 << (n - 1))
    else:
        error_message = "DecodingFailure"
        raise OracleError(error_message)
    return c, hamming_message(r, c & ((1 << (n - 1)) - 1)), (c ^ word).bit_count()


# ---------------------------------------------------------------- Reed-Muller codes


def rm_check(r: int, m: int) -> None:
    """Check 1 <= m <= 6 and 0 <= r <= m."""
    if not 1 <= m <= 6:
        error_message = "m"
        raise bad(error_message)
    if not 0 <= r <= m:
        error_message = "r"
        raise bad(error_message)


def rm_monomials(r: int, m: int) -> list[tuple[int, ...]]:
    """Return the monomials of degree <= r: by degree, then in combinations order."""
    return [s for deg in range(r + 1) for s in itertools.combinations(range(m), deg)]


def rm_row(s: tuple[int, ...], m: int) -> int:
    """Return the evaluation vector of the monomial s (bit j: point j)."""
    return sum(1 << j for j in range(1 << m) if all(j >> i & 1 for i in s))


def rm_dimension(r: int, m: int) -> int:
    """Return k = sum_{i <= r} C(m, i)."""
    rm_check(r, m)
    return sum(math.comb(m, i) for i in range(r + 1))


def rm_generator(r: int, m: int) -> list[int]:
    """Return the generator rows in monomial order."""
    rm_check(r, m)
    return [rm_row(s, m) for s in rm_monomials(r, m)]


def rm_encode(r: int, m: int, msg: int) -> int:
    """Return the XOR of the rows of the set message bits."""
    rows = rm_generator(r, m)
    if msg >> len(rows):
        error_message = "message"
        raise bad(error_message)
    c = 0
    for t, row in enumerate(rows):
        if msg >> t & 1:
            c ^= row
    return c


def rm_decode(r: int, m: int, word: int) -> tuple[int, int, int]:
    """Return (codeword, message, errors) by Reed's majority logic; a tie fails."""
    rm_check(r, m)
    n = 1 << m
    if n < 64 and word >> n:
        error_message = "word"
        raise bad(error_message)
    mons = rm_monomials(r, m)
    coef = {}
    w = word
    for deg in range(r, -1, -1):
        for s in [s for s in mons if len(s) == deg]:
            rest = [i for i in range(m) if i not in s]
            ones = 0
            for b in range(1 << len(rest)):
                base = sum(1 << rest[i] for i in range(len(rest)) if b >> i & 1)
                v = 0
                for c in range(1 << deg):
                    pt = base | sum(1 << s[i] for i in range(deg) if c >> i & 1)
                    v ^= w >> pt & 1
                ones += v
            votes = 1 << len(rest)
            if 2 * ones == votes:
                error_message = "DecodingFailure"
                raise OracleError(error_message)
            coef[s] = int(2 * ones > votes)
        for s in [s for s in mons if len(s) == deg]:
            if coef[s]:
                w ^= rm_row(s, m)
    msg = sum(coef[s] << t for t, s in enumerate(mons))
    c = rm_encode(r, m, msg)
    return c, msg, (c ^ word).bit_count()


# ---------------------------------------------------------------- weights and MacWilliams


def weight_distribution(p: int, k: int, n: int, gen: list[int]) -> list[int]:
    """Return A_0..A_n over all p^k messages."""
    if not 1 <= n <= 64:
        error_message = "n"
        raise bad(error_message)
    if not 1 <= k <= n:
        error_message = "k"
        raise bad(error_message)
    if p**k > 1 << 24:
        error_message = "k"
        raise bad(error_message)
    if len(gen) != k * n or any(c >= p for c in gen):
        error_message = "generator"
        raise bad(error_message)
    a = [0] * (n + 1)
    for msg in itertools.product(range(p), repeat=k):
        w = sum(1 for j in range(n) if sum(msg[i] * gen[i * n + j] for i in range(k)) % p)
        a[w] += 1
    return a


def krawtchouk(q: int, n: int, j: int, x: int) -> int:
    """Return K_j(x) = sum_s (-1)^s (q-1)^(j-s) C(x, s) C(n-x, j-s).

    The sum runs over s = max(0, j - (n - x)) .. min(j, x) (the terms with nonzero binomials),
    ascending; Overflow when a term or a partial sum is above 2^127 - 1 in absolute value.
    """
    if q < 2:
        error_message = "q"
        raise bad(error_message)
    if n > 64:
        error_message = "n"
        raise bad(error_message)
    if j > n:
        error_message = "j"
        raise bad(error_message)
    if x > n:
        error_message = "x"
        raise bad(error_message)
    v = 0
    for s in range(max(0, j - (n - x)), min(j, x) + 1):
        term = (q - 1) ** (j - s) * math.comb(x, s) * math.comb(n - x, j - s)
        v += -term if s % 2 else term
        if term > I128 or abs(v) > I128:
            error_message = "Overflow"
            raise OracleError(error_message)
    return v


def macwilliams(q: int, n: int, k: int, a: list[int]) -> list[int]:
    """Return B_j = q^-k sum_i A_i K_j(i).

    Checks: q >= 2, n <= 64, a has n + 1 entries with the sum q^k (else InvalidInput a).
    The sum over i runs ascending; Overflow when K, a product or a partial sum is above
    2^127 - 1 in absolute value, or a B_j above 2^64 - 1; InvalidInput a when a sum is not a
    nonnegative multiple of q^k.
    """
    if q < 2:
        error_message = "q"
        raise bad(error_message)
    if n > 64:
        error_message = "n"
        raise bad(error_message)
    if len(a) != n + 1 or sum(a) != q**k:
        error_message = "a"
        raise bad(error_message)
    out = []
    for j in range(n + 1):
        tot = 0
        for i in range(n + 1):
            term = a[i] * krawtchouk(q, n, j, i)
            tot += term
            if abs(term) > I128 or abs(tot) > I128:
                error_message = "Overflow"
                raise OracleError(error_message)
        if tot % q**k or tot < 0:
            error_message = "a"
            raise bad(error_message)
        out.append(tot // q**k)
        if out[-1] > U64:
            error_message = "Overflow"
            raise OracleError(error_message)
    return out


# ---------------------------------------------------------------- bounds


def fit128(v: int) -> int:
    """Return v when it fits a u128, else raise Overflow."""
    if v > U128:
        error_message = "Overflow"
        raise OracleError(error_message)
    return v


def sphere_volume(q: int, n: int, r: int) -> int:
    """Return V_q(n, r) = sum_{i <= r} C(n, i) (q-1)^i."""
    if q < 2:
        error_message = "q"
        raise bad(error_message)
    if r > n:
        error_message = "r"
        raise bad(error_message)
    return fit128(sum(math.comb(n, i) * (q - 1)**i for i in range(r + 1)))


def check_nd(n: int, d: int) -> None:
    """Check 1 <= d <= n."""
    if n < 1:
        error_message = "n"
        raise bad(error_message)
    if not 1 <= d <= n:
        error_message = "d"
        raise bad(error_message)


def singleton_bound(q: int, n: int, d: int) -> int:
    """Return q^(n - d + 1)."""
    if q < 2:
        error_message = "q"
        raise bad(error_message)
    check_nd(n, d)
    return fit128(q**(n - d + 1))


def hamming_bound(q: int, n: int, d: int) -> int:
    """Return floor(q^n / V_q(n, floor((d - 1)/2)))."""
    if q < 2:
        error_message = "q"
        raise bad(error_message)
    check_nd(n, d)
    fit128(q**n)
    return q**n // sphere_volume(q, n, (d - 1) // 2)


def gilbert_varshamov_bound(q: int, n: int, d: int) -> int:
    """Return ceil(q^n / V_q(n, d - 1))."""
    if q < 2:
        error_message = "q"
        raise bad(error_message)
    check_nd(n, d)
    fit128(q**n)
    v = sphere_volume(q, n, d - 1)
    return -(-(q**n) // v)


def plotkin_bound(n: int, d: int) -> int:
    """Return the binary Plotkin bound in its four cases, else NoValue."""
    check_nd(n, d)
    if d % 2 == 0:
        if 2 * d > n:
            return 2 * (d // (2 * d - n))
        if n == 2 * d:
            return 4 * d
    else:
        if 2 * d + 1 > n:
            return 2 * ((d + 1) // (2 * d + 1 - n))
        if n == 2 * d + 1:
            return 4 * d + 4
    error_message = "NoValue"
    raise OracleError(error_message)


def griesmer_length(q: int, k: int, d: int) -> int:
    """Return sum_{i < k} ceil(d / q^i)."""
    if q < 2:
        error_message = "q"
        raise bad(error_message)
    if k < 1:
        error_message = "k"
        raise bad(error_message)
    if d < 1:
        error_message = "d"
        raise bad(error_message)
    v = sum(-(-d // q**i) for i in range(k))
    if v > U64:
        error_message = "Overflow"
        raise OracleError(error_message)
    return v


# ---------------------------------------------------------------- Reed-Solomon over GF(p)


def rs_check(p: int, n: int, k: int, alpha: int) -> None:
    """Check 2 <= n <= 64, 1 <= k < n, alpha of order n."""
    if not 2 <= n <= MAX_DEGREE:
        error_message = "n"
        raise bad(error_message)
    if not 1 <= k < n:
        error_message = "k"
        raise bad(error_message)
    if alpha % p == 0 or mult_order(alpha, p) != n:
        error_message = "alpha"
        raise bad(error_message)


def rs_generator(p: int, n: int, k: int, alpha: int) -> list[int]:
    """Return g = prod_{i=1}^{n-k} (x - alpha^i)."""
    rs_check(p, n, k, alpha)
    g = [1]
    for i in range(1, n - k + 1):
        g = pmul(g, [(-pow(alpha, i, p)) % p, 1], p)
    return g


def rs_encode(p: int, n: int, k: int, alpha: int, msg: list[int]) -> list[int]:
    """Return the systematic codeword: parity at 0..n-k-1, message at n-k..n-1."""
    g = rs_generator(p, n, k, alpha)
    if len(msg) != k or any(c >= p for c in msg):
        error_message = "message"
        raise bad(error_message)
    shifted = [0] * (n - k) + list(msg)
    r = prem(shifted, g, p)
    return pad(psub(trim(shifted), r, p), n)


def rs_syndromes(p: int, n: int, k: int, alpha: int, word: list[int]) -> list[int]:
    """Return S_j = w(alpha^j), j = 1..n-k."""
    rs_check(p, n, k, alpha)
    if len(word) != n or any(c >= p for c in word):
        error_message = "word"
        raise bad(error_message)
    return [peval(trim(word), pow(alpha, j, p), p) for j in range(1, n - k + 1)]


def berlekamp_massey(s: list[int], p: int) -> tuple[list[int], int]:
    """Return (Lambda, L): the connection polynomial (Lambda_0 = 1) and the length L."""
    lam, b = [1], [1]
    ell, mm, bb = 0, 1, 1
    for i in range(len(s)):
        disc = s[i]
        for j in range(1, ell + 1):
            if j < len(lam):
                disc = (disc + lam[j] * s[i - j]) % p
        if disc == 0:
            mm += 1
            continue
        coef = disc * pow(bb, p - 2, p) % p
        before = lam
        lam = psub(lam, [0] * mm + pscale(b, coef, p), p)
        if 2 * ell <= i:
            ell, b, bb, mm = i + 1 - ell, before, disc, 1
        else:
            mm += 1
    return trim(lam), ell


def rs_decode(p: int, n: int, k: int, alpha: int, word: list[int]) -> tuple[list[int], int]:
    """Return (codeword, errors) by Berlekamp-Massey, Chien search and Forney's formula."""
    s = rs_syndromes(p, n, k, alpha, word)
    t = (n - k) // 2
    if not any(s):
        return list(word), 0
    lam, nu = berlekamp_massey(s, p)
    if nu > t or len(lam) - 1 != nu:
        error_message = "DecodingFailure"
        raise OracleError(error_message)
    # Error positions: Lambda(alpha^-i) = 0.
    pos = [i for i in range(n) if peval(lam, pow(alpha, (n - i) % n, p), p) == 0]
    if len(pos) != nu:
        error_message = "DecodingFailure"
        raise OracleError(error_message)
    # Omega = S(x) Lambda(x) mod x^(n-k), S(x) = sum S_{j+1} x^j.
    omega = trim(pmul(s, lam, p)[: n - k])
    dlam = pderiv(lam, p)
    c = list(word)
    for i in pos:
        xinv = pow(alpha, (n - i) % n, p)
        num = peval(omega, xinv, p)
        den = peval(dlam, xinv, p)
        if den == 0:
            error_message = "DecodingFailure"
            raise OracleError(error_message)
        # e_i = -X_i^(1 - b) Omega(X_i^-1) / Lambda'(X_i^-1) with b = 1: e_i = -Omega/Lambda'.
        e = (-num * pow(den, p - 2, p)) % p
        c[i] = (c[i] - e) % p
    if any(rs_syndromes(p, n, k, alpha, c)):
        error_message = "DecodingFailure"
        raise OracleError(error_message)
    return c, sum(1 for a, b in zip(c, word, strict=True) if a != b)


# ---------------------------------------------------------------- binary BCH codes


def gf2_mulmod(a: int, b: int, prim: int, m: int) -> int:
    """Return a b in GF(2^m) = GF(2)[x]/(prim), elements as bit masks."""
    r = 0
    while b:
        if b & 1:
            r ^= a
        b >>= 1
        a <<= 1
        if a >> m & 1:
            a ^= prim
    return r


def gf2_pow(a: int, e: int, prim: int, m: int) -> int:
    """Return a^e in GF(2^m)."""
    r = 1
    for _ in range(e):
        r = gf2_mulmod(r, a, prim, m)
    return r


def bch_check(m: int, prim: int, t: int) -> tuple[int, int]:
    """Check m, prim and t; return (n, the generator bit mask)."""
    if not 2 <= m <= 6:
        error_message = "m"
        raise bad(error_message)
    n = (1 << m) - 1
    if prim >> m != 1:
        error_message = "prim"
        raise bad(error_message)
    # x has order n modulo prim (prim primitive).
    order = None
    v = 1
    for e in range(1, n + 1):
        v = gf2_mulmod(v, 2, prim, m)
        if v == 1:
            order = e
            break
    if order != n:
        error_message = "prim"
        raise bad(error_message)
    if t < 1:
        error_message = "t"
        raise bad(error_message)
    g = bch_gen_raw(m, prim, t)
    if g.bit_length() - 1 >= n:
        error_message = "t"
        raise bad(error_message)
    return n, g


def bch_gen_raw(m: int, prim: int, t: int) -> int:
    """Return the product of the distinct minimal polynomials of alpha^1..alpha^2t."""
    n = (1 << m) - 1
    seen: set[int] = set()
    g = 1
    for i in range(1, 2 * t + 1):
        e = i % n
        if e in seen:
            continue
        coset = []
        x = e
        while x not in coset:
            coset.append(x)
            x = 2 * x % n
        seen.update(coset)
        # Minimal polynomial: prod over the coset of (x - alpha^j), coefficients in GF(2^m).
        poly = [1]
        for j in coset:
            root = gf2_pow(2, j, prim, m)
            new = [0] * (len(poly) + 1)
            for d, c in enumerate(poly):
                new[d + 1] ^= c
                new[d] ^= gf2_mulmod(c, root, prim, m)
            poly = new
        mp = sum(1 << d for d, c in enumerate(poly) if c)
        g = clmul(g, mp)
    return g


def clmul(a: int, b: int) -> int:
    """Return the carry-less product of two bit masks (product over GF(2))."""
    r = 0
    while b:
        if b & 1:
            r ^= a
        a <<= 1
        b >>= 1
    return r


def clmod(a: int, b: int) -> int:
    """Return a mod b over GF(2) (bit masks)."""
    db = b.bit_length() - 1
    while a and a.bit_length() - 1 >= db:
        a ^= b << (a.bit_length() - 1 - db)
    return a


def bch_generator(m: int, prim: int, t: int) -> int:
    """Return the generator polynomial bit mask."""
    return bch_check(m, prim, t)[1]


def bch_dimension(m: int, prim: int, t: int) -> int:
    """Return k = n - deg g."""
    n, g = bch_check(m, prim, t)
    return n - (g.bit_length() - 1)


def bch_encode(m: int, prim: int, t: int, msg: int) -> int:
    """Return the systematic codeword msg x^(n-k) + (msg x^(n-k) mod g)."""
    n, g = bch_check(m, prim, t)
    k = n - (g.bit_length() - 1)
    if msg >> k:
        error_message = "message"
        raise bad(error_message)
    s = msg << (n - k)
    return s ^ clmod(s, g)


def bch_syndromes(m: int, prim: int, t: int, word: int) -> list[int]:
    """Return S_j = w(alpha^j), j = 1..2t, as bit masks."""
    n, _ = bch_check(m, prim, t)
    if word >> n:
        error_message = "word"
        raise bad(error_message)
    out = []
    for j in range(1, 2 * t + 1):
        s = 0
        for i in range(n):
            if word >> i & 1:
                s ^= gf2_pow(2, i * j % n, prim, m)
        out.append(s)
    return out


def _bch_inverses(m: int, prim: int) -> dict[int, int]:
    """Return the nonzero field inverses by exhaustive multiplication."""
    inv = {}
    for a in range(1, 1 << m):
        for b in range(1, 1 << m):
            if gf2_mulmod(a, b, prim, m) == 1:
                inv[a] = b
                break
    return inv


def _bch_locator(s: list[int], m: int, prim: int, t: int) -> tuple[list[int], int]:
    """Return the error locator and its degree by Berlekamp-Massey over GF(2^m)."""
    inv = _bch_inverses(m, prim)
    lam, b = [1], [1]
    ell, mm, bb = 0, 1, 1
    for i in range(2 * t):
        disc = s[i]
        for j in range(1, ell + 1):
            if j < len(lam):
                disc ^= gf2_mulmod(lam[j], s[i - j], prim, m)
        if disc == 0:
            mm += 1
            continue
        coef = gf2_mulmod(disc, inv[bb], prim, m)
        tmp = list(lam)
        shifted = [0] * mm + [gf2_mulmod(c, coef, prim, m) for c in b]
        size = max(len(lam), len(shifted))
        lam = [(lam[i2] if i2 < len(lam) else 0) ^ (shifted[i2] if i2 < len(shifted) else 0)
               for i2 in range(size)]
        if 2 * ell <= i:
            ell, b, bb, mm = i + 1 - ell, tmp, disc, 1
        else:
            mm += 1
    while lam and lam[-1] == 0:
        lam.pop()
    return lam, ell


def bch_decode(m: int, prim: int, t: int, word: int) -> tuple[int, int, int]:
    """Return (codeword, message, errors): the codeword within t of word, by BM and Chien."""
    n, g = bch_check(m, prim, t)
    k = n - (g.bit_length() - 1)
    s = bch_syndromes(m, prim, t, word)
    if not any(s):
        return word, word >> (n - k), 0
    lam, ell = _bch_locator(s, m, prim, t)
    nu = ell
    if nu > t or len(lam) - 1 != nu:
        error_message = "DecodingFailure"
        raise OracleError(error_message)
    pos = []
    for i in range(n):
        xinv = gf2_pow(2, (n - i) % n, prim, m)
        v, pw = 0, 1
        for c in lam:
            v ^= gf2_mulmod(c, pw, prim, m)
            pw = gf2_mulmod(pw, xinv, prim, m)
        if v == 0:
            pos.append(i)
    if len(pos) != nu:
        error_message = "DecodingFailure"
        raise OracleError(error_message)
    c = word
    for i in pos:
        c ^= 1 << i
    if any(bch_syndromes(m, prim, t, c)):
        error_message = "DecodingFailure"
        raise OracleError(error_message)
    return c, c >> (n - k), len(pos)
