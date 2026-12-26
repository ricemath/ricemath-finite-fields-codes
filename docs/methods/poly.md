# Methods: poly.rs

Polynomials over GF(p) are slices of coefficients, lowest degree first. Each coefficient must be below p and the degree at most `MAX_DEGREE` (`InvalidInput`, names `a`, `b`, `m`). Trailing zeros are ignored. Each function writes the trimmed result to `out` and returns its length (degree plus 1; 0 for the zero polynomial); a short `out` gives `BufferTooSmall`. Work is done on a stack polynomial of `2 * MAX_LEN` coefficients.

## degree
Calculates: the degree of a, or `None` for the zero polynomial.
Steps: the index of the last nonzero coefficient (`rposition`). No input check.
Source: definition of degree.

## add
Calculates: a + b.
Equation: (a + b)_i = a_i + b_i mod p.
Steps: check both inputs, add coefficient by coefficient with field addition, trim.
Errors: `InvalidInput`, `BufferTooSmall`.
Source: definition of polynomial addition.

## sub
Calculates: a - b, with (a - b)_i = a_i - b_i mod p. Steps and errors as for `add`, with field subtraction.
Source: definition.

## scale
Calculates: c * a, with (c a)_i = c a_i mod p.
Steps: check a, multiply each coefficient by c with field multiplication, trim (c = 0 gives the zero polynomial). c is reduced by the field.
Source: definition.

## mul
Calculates: a * b.
Equation: (a b)_k = sum over i + j = k of a_i b_j mod p.
Steps: for each k from the top, add the products a_i b_(k-i) over the valid i in a 64-bit accumulator reduced mod p after every product; trim. The schoolbook method, cost len(a) * len(b).
Range and errors: `Overflow` when the product length exceeds the stack capacity; `InvalidInput`, `BufferTooSmall`. A zero factor gives the zero polynomial.
Source: definition of the product.

## div_rem
Calculates: the quotient q and remainder r with a = q b + r and deg r < deg b.
Steps: school long division. Let db = deg b and inv = 1 / lead(b). While r is not zero and deg r >= db: shift = deg r - db, t = lead(r) * inv, set q_shift = t, and subtract t * x^shift * b from r. The loop ends because deg r falls each round.
Errors: `InvalidInput` when b is zero (name `b`), `BufferTooSmall` (names `q`, `r`). Returns (len q, len r).
Source: definition of division with remainder in the Euclidean domain GF(p)[x]; uniqueness of q and r is the standard result.

## rem
Calculates: the remainder of a / b. Steps: the same division as `div_rem`; the quotient is dropped. Errors as for `div_rem` with name `out`.
Source: definition.

## monic
Calculates: a / lead(a), the scalar multiple of a whose top coefficient is 1.
Steps: check that a is not zero (`InvalidInput`), multiply a by the field inverse of its top coefficient.
Source: definition.

## gcd
Calculates: the monic greatest common divisor of a and b; the zero polynomial when both are zero.
Steps: Euclid's algorithm: (x, y) = (a, b); while y is not zero, (x, y) = (y, x mod y); then make x monic.
Errors: `InvalidInput`, `BufferTooSmall`.
Source: Euclid's algorithm for polynomials (von zur Gathen and Gerhard); the book was not read, so the function is a gap.

## eval
Calculates: a(x).
Steps: Horner's rule: acc = 0; for the coefficients from the top, acc = acc * x + c. The point x is first reduced mod p. The zero polynomial gives 0.
Errors: `InvalidInput` for a.
Source: definition of the value; Horner's rule is the nested form a_0 + x(a_1 + x(a_2 + ...)), equal to the sum by expansion.

## derivative
Calculates: the formal derivative a'.
Equation: a'_(i-1) = i * a_i, with i reduced mod p.
Steps: for i from the top down to 1, set the coefficient i-1 to (i mod p) * a_i. A constant gives the zero polynomial; for the exponents that are multiples of p the term vanishes.
Source: definition of the formal derivative.

## mul_mod
Calculates: a * b mod m.
Steps: the product as in `mul`, then the remainder on division by m as in `div_rem`.
Errors: `InvalidInput` (m is zero, or an input is bad), `Overflow`, `BufferTooSmall`. The result has degree below deg m.
Source: definition of arithmetic in the quotient ring.

## pow_mod
Calculates: a^e mod m.
Steps: reduce a modulo m and set acc = 1 mod m. For each bit of e from the top: acc = acc * acc mod m, and when the bit is 1, acc = acc * a mod m. e = 0 gives 1 mod m (zero when m is a constant).
Errors: as for `mul_mod`.
Source: square-and-multiply (von zur Gathen and Gerhard); the book was not read, so the function is a gap.
