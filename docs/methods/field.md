# Methods: field.rs

Arithmetic in the prime field GF(p), p below 2^32. Values are `u32` in `0..p`.

## Fp::new
Calculates: a field handle for the modulus p.
Equation: accepted when `is_prime(p)` is true.
Steps: one call of `is_prime`; no other work.
Range and errors: `InvalidInput` (name `p`) when p is not prime, including 0 and 1.
Source: definition of a prime field.

## Fp::modulus
Calculates: the stored p. Steps: returns the field. No error.
Source: definition (accessor).

## Fp::reduce
Calculates: `a mod p` for a `u64`.
Equation: result = a - p * floor(a / p).
Steps: one `%` on `u64`, then narrowing to `u32` (the result is below p, so it fits).
Range and errors: any `u64`; no error.
Source: definition of the residue.

## Fp::add
Calculates: `(a + b) mod p`.
Steps: add as `u64` (no overflow), then `reduce`. Inputs need not be below p.
Range and errors: none.
Source: definition of addition in Z/p.

## Fp::sub
Calculates: `(a - b) mod p`.
Steps: reduce both inputs below p, compute `a' + p - b'` in `u64` (never negative), then `reduce`.
Range and errors: none.
Source: definition of subtraction in Z/p.

## Fp::neg
Calculates: `-a mod p`, as `sub(0, a)`.
Range and errors: none. Source: definition.

## Fp::mul
Calculates: `(a * b) mod p`.
Steps: product as `u64` (both factors below 2^32, so no overflow), then `reduce`.
Range and errors: none. Source: definition of multiplication in Z/p.

## Fp::pow
Calculates: `a^e mod p`, with `0^0 = 1`.
Equation: a^e = product of a^(2^i) over the set bits i of e.
Steps: for odd p, convert a to Montgomery form (a * 2^64 mod p), square and multiply from the low bit of e up, convert back; for p = 2, the same loop with plain 128-bit modular products.
Range and errors: any `a` (reduced first) and any `u64` e; no error.
Source: square and multiply is the code's own loop; the Montgomery reduction is the technique of the cited paper, which nobody read for this library.

## Fp::inv
Calculates: the inverse of a modulo p.
Equation: a^(p-2) mod p (Fermat's little theorem: a^(p-1) = 1 for a not 0).
Steps: reduce a; if it is 0 return the error; otherwise `pow(a, p - 2)`. For p = 2 the exponent is 0 and the result is 1.
Range and errors: `NoInverse` when a is 0 mod p.
Source: Fermat's little theorem; the citation was not read.

## Fp::div
Calculates: `a * b^-1 mod p`. Steps: `inv(b)` then `mul`. Errors: `NoInverse` when b is 0 mod p.
Source: definition of division.

## Fp::order
Calculates: the multiplicative order of a.
Equation: start e = p - 1; for each distinct prime q dividing p - 1, while q divides e and a^(e/q) = 1, set e = e / q.
Steps: reduce a, reject 0, factor p - 1 (`distinct_prime_factors`: trial division below 2^16, then Miller-Rabin and Pollard rho), run the loop with Montgomery powers for odd p.
Range and errors: `InvalidInput` (name `a`) when a is 0 mod p.
Source: the standard order computation; the citation was not read.

## Fp::primitive_root
Calculates: the smallest primitive root of p.
Equation: the least g in 1..p with order(g) = p - 1; for p = 2 it is 1.
Steps: scan g upward and call `order`; falls back to 1 only if none is found (cannot happen for a prime).
Range and errors: none. Source: definition (smallest generator).

## is_prime
Calculates: whether n is a prime, for any `u32`.
Steps: n below 2 is not prime; trial division by the 18 primes up to 61 (n is prime only if it equals one that divides it); n below 4096 after that is prime; otherwise write n - 1 = d * 2^s and run the strong probable-prime test for the seven fixed bases 2, 325, 9375, 28178, 450775, 9780504, 1795265022. All seven must pass.
Range and errors: none.
Source: Miller-Rabin style test; the bases are written in the code and no source was read for them. The result is checked against the generator in `tools/oracle`.
