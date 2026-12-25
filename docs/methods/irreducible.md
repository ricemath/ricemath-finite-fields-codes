# Methods: irreducible.rs

Polynomials over GF(p) are slices with the lowest power first. The input f is made monic first (`InvalidInput`, name `f`, when f is zero or constant).

## is_irreducible
Calculates: whether f of degree n is irreducible.
Equation (Rabin): f is irreducible iff x^(p^n) = x mod f and gcd(x^(p^(n/q)) - x, f) = 1 for each distinct prime q dividing n.
Steps: h = x; for k = 1..=n set h = h^p mod f; when k = n/q for a prime q, require gcd(h - x, f) = 1; at the end require h = x.
Source: Rabin (1980); not read.

## order_of_x
Calculates: the order of x modulo f.
Steps: f must be irreducible with f(0) not 0 (else `InvalidInput`); e = p^n - 1 (`Overflow` if over `u64`); for each distinct prime q of e, while q divides e and x^(e/q) = 1 mod f, set e = e / q.
Source: standard order computation; not read.

## is_primitive
Calculates: whether f is primitive.
Definition: f is primitive when it is irreducible, f(0) is not 0 and the order of x modulo f is p^n - 1. The code returns false when the first two tests fail, then compares the order from `order_of_x`'s loop with p^n - 1.
Errors: `InvalidInput`; `Overflow` when p^n - 1 exceeds `u64`.

## first_irreducible
Calculates: the first irreducible monic polynomial of degree m (1..=MAX_DEGREE), written to `out` (room m + 1); returns the length.
Search order (this is the code's definition of "first"): for height h = 0, 1, ..., p - 1, enumerate the monic polynomials whose lower coefficients are all at most h and at least one equals h, with the lowest coefficient counting up first; return the first that passes the Rabin test.
Errors: `InvalidInput` (m), `BufferTooSmall`, `NoValue`.

## first_primitive
Calculates: the first primitive polynomial of degree m, in the same order; also requires f(0) not 0 and order p^m - 1.
Errors: as above, plus `Overflow`.

## count_irreducible
Calculates: the number of monic irreducible polynomials of degree m over GF(p).
Equation: (1 / m) * sum over d dividing m of mu(d) p^(m/d), with mu the Moebius function.
Steps: factor m; for each divisor d, mu(d) is 0 if d has a square factor, else (-1)^(number of primes); positive and negative terms are summed apart, subtracted, divided by m, all checked in `u128`.
Errors: `InvalidInput` (m), `Overflow`. Source: the counting formula of Lidl and Niederreiter; not read.

## count_primitive
Calculates: the number of primitive monic polynomials of degree m: phi(p^m - 1) / m.
Steps: phi by the product formula over the distinct primes q of p^m - 1: phi = phi / q * (q - 1).
Errors: `InvalidInput` (m), `Overflow`. Source: Lidl and Niederreiter; not read.
