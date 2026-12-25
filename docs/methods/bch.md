# Methods: bch.rs

Binary BCH codes of length n = 2^m - 1 (m in 2..=6) and cyclic codes. Bit i of a word is the coefficient of x^i; GF(2^m) is built from the mask `prim` (leading term included).

## bch_generator
Calculates: the generator polynomial mask g(x).
Equation: g = product of the distinct minimal polynomials of alpha^1, ..., alpha^(2t), where alpha is the class of x.
Steps: `check_code` validates m, then that `prim` has degree m and x has order exactly 2^m - 1, then that 1 <= t <= (n-1)/2. For each exponent e in 1..=2t not yet used, take its cyclotomic coset e, 2e, 4e, ... mod n; multiply out (X - beta^j) over the coset in GF(2^m) to get a polynomial with 0/1 coefficients; multiply it into g with a carry-less product.
Range and errors: `InvalidInput` for m, prim, t in that order, and for t when the degree of g would be n or more.
Source: textbook construction (MacWilliams and Sloane; not read).

## bch_dimension
Calculates: k = n - deg g.
Derivation: a word is a multiple of g of degree below n, so it is g times a polynomial of degree below n - deg g; those polynomials are the n - deg g free bits.
Steps: `check_code`, then `n - ilog2(g)`. Errors as `bch_generator`.

## bch_encode
Calculates: the systematic codeword of a k-bit message.
Equation: c(x) = m(x) x^d + (m(x) x^d mod g(x)), with d = deg g.
Derivation: over GF(2) subtraction is addition. m x^d mod g is the remainder r, so m x^d = q g + r and c = q g + r + r = q g. So g divides c, c has degree below n, and its top k bits are m.
Steps: validate, check message < 2^k, shift by d, XOR the remainder from binary long division.
Errors: `InvalidInput` for m, prim, t, or message (>= 2^k).

## bch_syndromes
Calculates: S_j = word(alpha^j) for j = 1..=2t; the rest of `out` is zero.
Steps: for each j, alpha^j is built by repeated multiplication by x; word is evaluated by Horner's rule from bit n-1 down to bit 0 in GF(2^m).
Range and errors: `InvalidInput` for m, prim, t, or word >= 2^n; `BufferTooSmall` when `out` has fewer than 2t entries.
Source: definition of a syndrome (the value of the received polynomial at the roots of g).

## qr_generators
Calculates: the two generator masks of the binary quadratic-residue code of prime length n.
Steps: S = set of squares mod n (bit r*r mod n for r in 1..n), N = the other nonzero residues. Four candidate idempotents S, S+1, N, N+1 (as masks); for each take gcd with x^n + 1 by the Euclid loop on binary polynomials. Keep those of degree (n-1)/2; exactly two must remain, returned smaller mask first.
Range and errors: `InvalidInput` (name `n`) unless n is prime in 7..=63 and n mod 8 is 1 or 7; `NoValue` when the count of generators is not two.
Source: textbook route (MacWilliams and Sloane; not read). Verified against the generator values.

## cyclic_encode
Calculates: the systematic codeword of a cyclic code with generator g.
Equation and derivation: as `bch_encode` with n and g given; c = m x^d + (m x^d mod g) is a multiple of g, which divides x^n + 1.
Steps: check n in 2..=63, g of degree 1..n and g divides x^n + 1 (remainder 0), message < 2^(n-d); shift and XOR the remainder.
Errors: `InvalidInput` for n, g, message in that order.
