"""Route S of the fixtures: a second calculation that does not use the method of route O.

Each function returns the same quantity as its namesake in formulas.py by another way: brute
force search, a linear system, a generating function, a substitution, or a second formula.
Written new from the mathematics; it does not import formulas.py, so a fault there cannot
hide here. A function returns None when the case is too large for its method.
"""

from __future__ import annotations

import itertools
import math
from fractions import Fraction
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator

LIMIT = 200_000


class BruteError(Exception):
    """The brute route found no value; the text is the fixture error text."""


def strip(a: list[int]) -> list[int]:
    """Return a without trailing zeros."""
    a = list(a)
    while a and a[-1] == 0:
        a.pop()
    return a


# ---------------------------------------------------------------- integers


def is_prime(n: int) -> bool:
    """Return whether n < 2^64 is a prime, by the strong probable-prime test to 12 bases."""
    if n < 2:
        return False
    small = (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37)
    if n in small:
        return True
    if any(n % q == 0 for q in small):
        return False
    d, s = n - 1, 0
    while d % 2 == 0:
        d //= 2
        s += 1
    for b in small:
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


def order(a: int, p: int) -> int | None:
    """Return the multiplicative order of a modulo p by repeated multiplication."""
    a %= p
    if a == 0:
        msg = "InvalidInput:a"
        raise BruteError(msg)
    if p > LIMIT:
        return None
    v, e = a, 1
    while v != 1:
        v = v * a % p
        e += 1
    return e


def primitive_root(p: int) -> int | None:
    """Return the least g whose powers fill 1..p-1."""
    if p > 20_000:
        return None
    for g in range(1, p):
        seen, v = set(), 1
        for _ in range(p - 1):
            v = v * g % p
            seen.add(v)
        if len(seen) == p - 1:
            return g
    return None


# ---------------------------------------------------------------- polynomials


def kron_mul(a: list[int], b: list[int], p: int) -> list[int]:
    """Return a b over GF(p) by Kronecker substitution (one integer product)."""
    a, b = strip(a), strip(b)
    if not a or not b:
        return []
    bits = (2 * (p - 1).bit_length() + max(len(a), len(b)).bit_length() + 2)
    big = 1 << bits
    va = sum(c << (bits * i) for i, c in enumerate(a))
    vb = sum(c << (bits * i) for i, c in enumerate(b))
    v = va * vb
    out = []
    while v:
        out.append((v % big) % p)
        v //= big
    return strip(out)


def eval_direct(a: list[int], x: int, p: int) -> int:
    """Return sum a_i x^i with separate powers."""
    return sum(c * pow(x, i, p) for i, c in enumerate(a)) % p


def monic_polys(d: int, p: int) -> Iterator[list[int]]:
    """Yield every monic polynomial of degree d."""
    for low in itertools.product(range(p), repeat=d):
        yield [*low, 1]


def divides(g: list[int], f: list[int], p: int) -> bool:
    """Return whether the monic g divides f."""
    r = list(f)
    dg = len(g) - 1
    while len(r) - 1 >= dg and r:
        t = r[-1]
        shift = len(r) - 1 - dg
        for j, c in enumerate(g):
            r[shift + j] = (r[shift + j] - t * c) % p
        r = strip(r)
    return not r


def brute_factor(f: list[int], p: int) -> list[tuple[list[int], int]] | None:
    """Return the factorization of f by trial division by every monic polynomial, or None."""
    f = strip(f)
    if not f:
        msg = "InvalidInput:f"
        raise BruteError(msg)
    inv = pow(f[-1], p - 2, p)
    f = [c * inv % p for c in f]
    out = []
    d = 1
    while len(f) - 1 >= 2 * d:
        if p**d > LIMIT // 10:
            return None
        for g in monic_polys(d, p):
            k = 0
            while len(f) > 1 and divides(g, f, p):
                f = exact_div(f, g, p)
                k += 1
            if k:
                out.append((g, k))
        d += 1
    if len(f) > 1:
        # f is now irreducible (or a power found above); merge equal factors.
        for i, (g, k) in enumerate(out):
            if g == f:
                out[i] = (g, k + 1)
                break
        else:
            out.append((f, 1))
    return sorted(out, key=lambda t: (len(t[0]) - 1,
                                      sum(c * p**i for i, c in enumerate(t[0][:-1]))))


def exact_div(f: list[int], g: list[int], p: int) -> list[int]:
    """Return f / g for a monic g that divides f."""
    r = list(f)
    dg = len(g) - 1
    q = [0] * (len(f) - dg)
    while len(r) - 1 >= dg and r:
        t = r[-1]
        shift = len(r) - 1 - dg
        q[shift] = t
        for j, c in enumerate(g):
            r[shift + j] = (r[shift + j] - t * c) % p
        r = strip(r)
    return strip(q)


def brute_irreducible(f: list[int], p: int) -> bool | None:
    """Return whether f has no monic factor of degree 1..deg f / 2, or None when too large."""
    f = strip(f)
    n = len(f) - 1
    if p ** (n // 2) > LIMIT // 10:
        return None
    return not any(divides(g, f, p) for d in range(1, n // 2 + 1) for g in monic_polys(d, p))


def mulmod_poly(a: list[int], b: list[int], f: list[int], p: int) -> list[int]:
    """Return a b mod the monic f, by Kronecker product and long division."""
    prod = kron_mul(a, b, p)
    r = list(prod)
    df = len(f) - 1
    while len(r) - 1 >= df and r:
        t = r[-1]
        shift = len(r) - 1 - df
        for j, c in enumerate(f):
            r[shift + j] = (r[shift + j] - t * c) % p
        r = strip(r)
    return r


def brute_order_of_x(f: list[int], p: int) -> int | None:
    """Return the least e with x^e = 1 mod f by stepping, or None when it is too large."""
    f = strip(f)
    inv = pow(f[-1], p - 2, p)
    f = [c * inv % p for c in f]
    v, e = [0, 1], 1
    if len(f) == 2:
        v = mulmod_poly([0, 1], [1], f, p)
    while v != [1]:
        v = mulmod_poly(v, [0, 1], f, p)
        e += 1
        if e > LIMIT:
            return None
    return e


# ---------------------------------------------------------------- extension fields


def newton_trace(p: int, f: list[int], a: list[int]) -> int:
    """Return sum over the roots t of f of a(t), from the power sums of the roots of f."""
    m = len(f) - 1
    # Power sums s_k of the roots of the monic f by Newton's identities.
    e = [1] + [(-1) ** i * f[m - i] % p for i in range(1, m + 1)]
    s = [m % p]
    for k in range(1, len(a)):
        v = (-1) ** (k - 1) * k * e[k] if k <= m else 0
        for i in range(1, k):
            if i <= m:
                v += (-1) ** (i - 1) * e[i] * s[k - i]
        s.append(v % p)
    return sum(c * s[i] for i, c in enumerate(a)) % p


def resultant_norm(p: int, f: list[int], a: list[int]) -> int:
    """Return Res(f, a) for the monic f, as the Sylvester determinant modulo p."""
    a = strip(a)
    if not a:
        return 0
    m, da = len(f) - 1, len(a) - 1
    if da == 0:
        return pow(a[0], m, p)
    size = m + da
    rows = []
    for i in range(da):
        row = [0] * size
        for j, c in enumerate(reversed(f)):
            row[i + j] = c
        rows.append(row)
    for i in range(m):
        row = [0] * size
        for j, c in enumerate(reversed(a)):
            row[i + j] = c
        rows.append(row)
    return det_fraction(rows) % p


def det_fraction(rows: list[list[int]]) -> int:
    """Return the determinant over the rationals (exact)."""
    mat = [[Fraction(x) for x in r] for r in rows]
    n, det = len(mat), Fraction(1)
    for c in range(n):
        piv = next((r for r in range(c, n) if mat[r][c] != 0), None)
        if piv is None:
            return 0
        if piv != c:
            mat[c], mat[piv] = mat[piv], mat[c]
            det = -det
        det *= mat[c][c]
        for r in range(c + 1, n):
            t = mat[r][c] / mat[c][c]
            mat[r] = [x - t * y for x, y in zip(mat[r], mat[c], strict=True)]
    return int(det)


# ---------------------------------------------------------------- codes


def hamming_matrix(r: int) -> list[int]:
    """Return the parity-check matrix rows as bit masks: row b has bit i-1 when bit b of i."""
    n = (1 << r) - 1
    return [sum(1 << (i - 1) for i in range(1, n + 1) if i >> b & 1) for b in range(r)]


def in_hamming(r: int, word: int) -> bool:
    """Return whether H word = 0."""
    return all((h & word).bit_count() % 2 == 0 for h in hamming_matrix(r))


def hamming_encode(r: int, msg: int) -> int:
    """Return the codeword with the data bits of msg, by search over the 2^r parity bits."""
    n = (1 << r) - 1
    data = [i for i in range(1, n + 1) if i & (i - 1)]
    base = sum(1 << (pos - 1) for j, pos in enumerate(data) if msg >> j & 1)
    for par in range(1 << r):
        w = base | sum(1 << ((1 << b) - 1) for b in range(r) if par >> b & 1)
        if in_hamming(r, w):
            return w
    error = "none"
    raise BruteError(error)


def hamming_message(r: int, word: int) -> int:
    """Return the data bits of a codeword."""
    n = (1 << r) - 1
    data = [i for i in range(1, n + 1) if i & (i - 1)]
    return sum(1 << j for j, pos in enumerate(data) if word >> (pos - 1) & 1)


def hamming_decode(r: int, word: int) -> tuple[int, int, int]:
    """Return the codeword within distance 1, by trying each flip."""
    n = (1 << r) - 1
    for flip in [0] + [1 << i for i in range(n)]:
        if in_hamming(r, word ^ flip):
            c = word ^ flip
            return c, hamming_message(r, c), flip.bit_count()
    msg = "DecodingFailure"
    raise BruteError(msg)


def ext_hamming_decode(r: int, word: int) -> tuple[int, int, int]:
    """Return the extended codeword within distance 1, or DecodingFailure."""
    n = 1 << r
    for flip in [0] + [1 << i for i in range(n)]:
        c = word ^ flip
        low = c & ((1 << (n - 1)) - 1)
        if in_hamming(r, low) and c.bit_count() % 2 == 0:
            return c, hamming_message(r, low), flip.bit_count()
    msg = "DecodingFailure"
    raise BruteError(msg)


def rm_monomials(r: int, m: int) -> list[tuple[int, ...]]:
    """Return the monomials of degree <= r in the fixture order."""
    return [s for deg in range(r + 1) for s in itertools.combinations(range(m), deg)]


def rm_encode(r: int, m: int, msg: int) -> int:
    """Return the evaluation of the Boolean polynomial of msg at each point."""
    mons = rm_monomials(r, m)
    word = 0
    for j in range(1 << m):
        v = 0
        for t, s in enumerate(mons):
            if msg >> t & 1:
                v ^= int(all(j >> i & 1 for i in s))
        word |= v << j
    return word


def rm_decode(r: int, m: int, word: int) -> tuple[int, int, int] | None:
    """Return the unique codeword within distance 2^(m-r-1) - 1 by search over all messages."""
    k = len(rm_monomials(r, m))
    if k > 16:
        return None
    t = (1 << (m - r - 1)) - 1 if r < m else 0
    best = None
    for msg in range(1 << k):
        c = rm_encode(r, m, msg)
        dist = (c ^ word).bit_count()
        if dist <= t:
            best = (c, msg, dist)
    if best is None:
        error = "DecodingFailure"
        raise BruteError(error)
    return best


def weight_distribution(p: int, k: int, n: int, gen: list[int]) -> list[int]:
    """Return A_i from the set of distinct codewords times the multiplicity p^(k - rank)."""
    words = set()
    for msg in itertools.product(range(p), repeat=k):
        words.add(tuple(sum(msg[i] * gen[i * n + j] for i in range(k)) % p for j in range(n)))
    mult = p**k // len(words)
    a = [0] * (n + 1)
    for w in words:
        a[sum(1 for c in w if c)] += mult
    return a


def dual_distribution(p: int, k: int, n: int, gen: list[int]) -> list[int] | None:
    """Return the weight distribution of the dual code by search over all p^n words."""
    if p**n > 1 << 20:
        return None
    a = [0] * (n + 1)
    for w in itertools.product(range(p), repeat=n):
        if all(sum(w[j] * gen[i * n + j] for j in range(n)) % p == 0 for i in range(k)):
            a[sum(1 for c in w if c)] += 1
    return a


def krawtchouk(q: int, n: int, j: int, x: int) -> int:
    """Return the coefficient of z^j in (1 + (q-1) z)^(n-x) (1 - z)^x."""
    poly = [1]
    for _ in range(n - x):
        poly = [(poly[i] if i < len(poly) else 0) + (q - 1) * (poly[i - 1] if i else 0)
                for i in range(len(poly) + 1)]
    for _ in range(x):
        poly = [(poly[i] if i < len(poly) else 0) - (poly[i - 1] if i else 0)
                for i in range(len(poly) + 1)]
    return poly[j] if j < len(poly) else 0


def macwilliams(q: int, n: int, k: int, a: list[int]) -> list[int]:
    """Return B from W_B(x, y) = q^-k W_A(x + (q-1) y, x - y), expanded in y."""
    total = [Fraction(0)] * (n + 1)
    for i, ai in enumerate(a):
        if not ai:
            continue
        poly = [Fraction(1)]
        for _ in range(n - i):
            poly = [(poly[t] if t < len(poly) else 0) + (q - 1) * (poly[t - 1] if t else 0)
                    for t in range(len(poly) + 1)]
        for _ in range(i):
            poly = [(poly[t] if t < len(poly) else 0) - (poly[t - 1] if t else 0)
                    for t in range(len(poly) + 1)]
        for t in range(n + 1):
            total[t] += ai * poly[t]
    out = [v / q**k for v in total]
    if any(v.denominator != 1 or v < 0 for v in out):
        msg = "InvalidInput:a"
        raise BruteError(msg)
    return [int(v) for v in out]


def sphere_volume(q: int, n: int, r: int) -> int:
    """Return V_q(n, r) by the recursion V(n, r) = V(n-1, r) + (q-1) V(n-1, r-1)."""
    table = [[1] * (r + 1)]
    for _ in range(n):
        prev = table[-1]
        table.append([prev[s] + ((q - 1) * prev[s - 1] if s else 0) for s in range(r + 1)])
    return table[n][r]


def hamming_bound(q: int, n: int, d: int) -> int:
    """Return floor of the Fraction q^n / V."""
    return math.floor(Fraction(q**n, sphere_volume(q, n, (d - 1) // 2)))


def gilbert_varshamov_bound(q: int, n: int, d: int) -> int:
    """Return the ceiling of the Fraction q^n / V(n, d - 1)."""
    return math.ceil(Fraction(q**n, sphere_volume(q, n, d - 1)))


def plotkin_bound(n: int, d: int) -> int:
    """Return the binary Plotkin bound from its even form: A(n, d) = A(n + 1, d + 1) for odd d."""
    if d % 2 == 1:
        n, d = n + 1, d + 1
    if 2 * d > n:
        return 2 * math.floor(Fraction(d, 2 * d - n))
    if n == 2 * d:
        return 4 * d
    msg = "NoValue"
    raise BruteError(msg)


def griesmer_length(q: int, k: int, d: int) -> int:
    """Return the Griesmer sum with Fractions."""
    return sum(math.ceil(Fraction(d, q**i)) for i in range(k))


def rs_generator(p: int, n: int, k: int, alpha: int) -> list[int]:
    """Return prod (x - r_i) from the elementary symmetric functions of the roots."""
    roots = [pow(alpha, i, p) for i in range(1, n - k + 1)]
    e = [1]
    for r in roots:
        e = [(e[i] if i < len(e) else 0) + (r * e[i - 1] if i else 0) for i in range(len(e) + 1)]
    deg = len(roots)
    return [((-1) ** (deg - i) * e[deg - i]) % p for i in range(deg + 1)]


def solve_mod(mat: list[list[int]], rhs: list[int], p: int) -> list[int]:
    """Return the solution of the square system mat x = rhs modulo p (Gauss-Jordan)."""
    n = len(mat)
    aug = [[*row[:], v] for row, v in zip(mat, rhs, strict=True)]
    for c in range(n):
        piv = next(r for r in range(c, n) if aug[r][c] % p)
        aug[c], aug[piv] = aug[piv], aug[c]
        inv = pow(aug[c][c], p - 2, p)
        aug[c] = [x * inv % p for x in aug[c]]
        for r in range(n):
            if r != c and aug[r][c]:
                t = aug[r][c]
                aug[r] = [(x - t * y) % p for x, y in zip(aug[r], aug[c], strict=True)]
    return [aug[r][n] for r in range(n)]


def rs_encode(p: int, n: int, k: int, alpha: int, msg: list[int]) -> list[int]:
    """Return the systematic codeword by solving c(alpha^j) = 0, j = 1..n-k, for the parity."""
    nk = n - k
    mat = [[pow(alpha, j * i, p) for i in range(nk)] for j in range(1, nk + 1)]
    rhs = [-sum(msg[i] * pow(alpha, j * (nk + i), p) for i in range(k)) % p
           for j in range(1, nk + 1)]
    return solve_mod(mat, rhs, p) + list(msg)


def rs_syndromes(p: int, n: int, k: int, alpha: int, word: list[int]) -> list[int]:
    """Return sum_i w_i alpha^(i j) with separate powers."""
    return [sum(c * pow(alpha, i * j, p) for i, c in enumerate(word)) % p
            for j in range(1, n - k + 1)]


def rs_decode(p: int, n: int, k: int, alpha: int, word: list[int]) -> tuple[list[int], int] | None:
    """Return the codeword within distance t by trying every error pattern of weight <= t."""
    t = (n - k) // 2
    count = sum(math.comb(n, e) * (p - 1) ** e for e in range(t + 1))
    if count > LIMIT:
        return None
    for e in range(t + 1):
        for pos in itertools.combinations(range(n), e):
            for vals in itertools.product(range(1, p), repeat=e):
                c = list(word)
                for i, v in zip(pos, vals, strict=True):
                    c[i] = (c[i] - v) % p
                if not any(rs_syndromes(p, n, k, alpha, c)):
                    return c, e
    msg = "DecodingFailure"
    raise BruteError(msg)


def gf2m_mul(a: int, b: int, prim: int, m: int) -> int:
    """Return a b in GF(2^m) by a table-free shift and add."""
    r = 0
    for i in range(m):
        if b >> i & 1:
            r ^= a << i
    for i in range(2 * m - 2, m - 1, -1):
        if r >> i & 1:
            r ^= prim << (i - m)
    return r


def minimal_polynomial(beta: int, prim: int, m: int) -> int:
    """Return the minimal polynomial of beta over GF(2): the first linear dependency of powers."""
    powers = [1]
    for _ in range(m):
        powers.append(gf2m_mul(powers[-1], beta, prim, m))
    for d in range(1, m + 1):
        for low in range(1 << d):
            acc = powers[d]
            for i in range(d):
                if low >> i & 1:
                    acc ^= powers[i]
            if acc == 0:
                return (1 << d) | low
    msg = "none"
    raise BruteError(msg)


def bch_generator(m: int, prim: int, t: int) -> int:
    """Return the lcm of the minimal polynomials (product of the distinct ones)."""
    beta = 1
    mins = set()
    for _ in range(1, 2 * t + 1):
        beta = gf2m_mul(beta, 2, prim, m)
        mins.add(minimal_polynomial(beta, prim, m))
    g = 1
    for mp in mins:
        r = 0
        a = g
        b = mp
        while b:
            if b & 1:
                r ^= a
            a <<= 1
            b >>= 1
        g = r
    return g


def bch_syndromes(m: int, prim: int, t: int, word: int) -> list[int]:
    """Return w(alpha^j) by Horner's rule in GF(2^m)."""
    n = (1 << m) - 1
    out = []
    aj = 1
    for _ in range(1, 2 * t + 1):
        aj = gf2m_mul(aj, 2, prim, m)
        acc = 0
        for i in range(n - 1, -1, -1):
            acc = gf2m_mul(acc, aj, prim, m) ^ (word >> i & 1)
        out.append(acc)
    return out


def bch_decode(m: int, prim: int, t: int, word: int) -> tuple[int, int] | None:
    """Return (codeword, errors) within distance t by trying every error pattern."""
    n = (1 << m) - 1
    if sum(math.comb(n, e) for e in range(t + 1)) > LIMIT:
        return None
    for e in range(t + 1):
        for pos in itertools.combinations(range(n), e):
            c = word
            for i in pos:
                c ^= 1 << i
            if not any(bch_syndromes(m, prim, t, c)):
                return c, e
    msg = "DecodingFailure"
    raise BruteError(msg)
