# Methods: ext.rs

GF(p^m) as polynomials of degree below m over GF(p) modulo a monic polynomial f of degree m (m up to 32). An element is a slice of exactly m coefficients below p, lowest power first. Every operation first checks that its inputs have m coefficients below p (`InvalidInput`, names `a`, `b`) and that `out` has room (`BufferTooSmall`).

## ExtField::new
Calculates: a field handle for the modulus f.
Steps: each coefficient must be below p; the top nonzero coefficient is at an index m in 1..=32 and equals 1 (monic). Irreducibility is not tested: with a reducible f the ring is not a field, and `inv` then reports `NoInverse` for a non-unit.
Errors: `InvalidInput` (name `modulus`).
Source: definition of the quotient ring.

## ExtField::degree
Calculates: m. Steps: returns the stored degree. Source: definition (accessor).

## ExtField::add
Calculates: a + b, coefficient by coefficient mod p. Derivation: addition in the quotient ring is the addition of representatives; the sum has degree below m, so no reduction is needed.

## ExtField::sub
Calculates: a - b, coefficient by coefficient mod p. Derivation as for `add`.

## ExtField::mul
Calculates: a * b mod f.
Steps: the product polynomial, then its remainder on division by f (`mul_mod_buf`). Remainder degree is below m, so it fits `out`.
Source: definition of multiplication in the quotient ring.

## ExtField::inv
Calculates: a^-1 mod f.
Steps: extended Euclid on (f, a): keep r, next, s, t with the update u = s - q t mod f. At the end r is the gcd; if its length is not 1 (a nonzero constant) the error is `NoInverse` (a = 0, or f reducible). The result is s times the inverse of the constant gcd.
Source: extended Euclid (von zur Gathen and Gerhard; not read).

## ExtField::pow
Calculates: a^e mod f for any `u64` e; a^0 = 1.
Steps: square and multiply modulo f (`pow_mod_buf`). Source: definition of repeated multiplication.

## ExtField::frobenius
Calculates: a^p, as `pow(a, p)`. Source: definition of the map.

## ExtField::trace
Calculates: the trace of a over GF(p).
Steps: build the m x m matrix of multiplication by a (column j holds a * x^j mod f), add its diagonal mod p.
Source: the textbook equality of this trace with the sum of the conjugates of a (Lidl and Niederreiter; not read).

## ExtField::norm
Calculates: the norm of a over GF(p), the determinant of the same matrix.
Steps: Gaussian elimination over GF(p) with row swaps (each swap negates the determinant); a column with no pivot gives 0.
Source: as `trace`; not read.

## ExtField::min_poly
Calculates: the minimal polynomial of a over GF(p); returns its length (degree + 1), monic, written to `out` (room m + 1).
Steps: write the vectors 1, a, a^2, ..., a^m as columns of a matrix, run Gauss-Jordan elimination column by column; the first column k with no pivot is a combination of the earlier ones, and its negated entries are the lower coefficients, with leading 1 at index k.
Errors: `NoValue` is returned only if no dependence appears (cannot occur in a field).
Source: linear dependence argument (Lidl and Niederreiter; not read).

## ExtField::order
Calculates: the multiplicative order of a.
Steps: e = p^m - 1 (must fit `u64`, else `Overflow`); if a^e is not 1, `NoValue` (a is zero or f is not irreducible). For each distinct prime q of e, while q divides e and a^(e/q) = 1, set e = e / q.
Source: standard order computation; not read.
