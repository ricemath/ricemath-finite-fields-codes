# Methods: rs_gf2m.rs

GF(2^m) with 2 <= m <= 16: an element is an integer below 2^m, bit i is the coefficient of x^i modulo a reduction polynomial for which x is primitive; the element alpha is x. Every operation first checks that its field elements are below 2^m (`InvalidInput`, names `a`, `b`). In a word the highest power is the last entry. A code has n in 2..=2^m - 1, k in 1..n and first_root below 2^m - 1 (`InvalidInput`); the parity is n - k.

## Gf2m::new
Calculates: a field handle for (m, polynomial).
Steps: m in 2..=16; the polynomial has bit m set, no higher bit and constant term 1; x must have order exactly 2^m - 1: x^(2^m - 1) = 1 and, for each prime q dividing 2^m - 1, x^((2^m - 1) / q) is not 1 (`InvalidInput`, name `polynomial`).
Source: definition of a primitive polynomial.

## Gf2m::m
Calculates: m. Steps: returns the stored value. Source: definition (accessor).

## Gf2m::polynomial
Calculates: the reduction polynomial. Steps: returns the stored value. Source: definition (accessor).

## Gf2m::order
Calculates: 2^m - 1, the order of the multiplicative group. Steps: shift and subtract. Source: definition (accessor).

## Gf2m::add
Calculates: a + b = a XOR b. Derivation: the coefficients add mod 2 and the sum has degree below m, so no reduction is needed. Errors: `InvalidInput`.

## Gf2m::mul
Calculates: a * b modulo the reduction polynomial.
Steps: shift-and-add multiplication with reduction when bit m appears. Errors: `InvalidInput`.
Source: definition of the product in the quotient ring.

## Gf2m::pow
Calculates: a^e. Steps: square-and-multiply with the field product; a^0 = 1. Errors: `InvalidInput`.
Source: definition (repeated product).

## Gf2m::inv
Calculates: a^-1 as a^(2^m - 2).
Steps: a = 0 gives `NoInverse`; otherwise `pow` with the exponent 2^m - 2.
Source: Fermat's little theorem in a finite field (Lidl and Niederreiter); the book was not read, so the function is a gap.

## Gf2m::fill_tables
Calculates: the antilog table exp[i] = alpha^i (i = 0..2^m - 2) and the log table log[alpha^i] = i, with log[0] = 0.
Steps: start with 1 and multiply by x (the element 2) n times. Errors: `BufferTooSmall` (names `exp`, `log`: lengths 2^m - 1 and 2^m).
Source: definition.

## Gf2m::mul_tables
Calculates: a * b from the tables.
Steps: 0 if a or b is 0; else exp[(log a + log b) mod (2^m - 1)]. Errors: `InvalidInput` (short tables or element out of range).
Derivation: a = alpha^log(a), so a b = alpha^(log a + log b) and alpha has order 2^m - 1.

## rs2m_generator
Calculates: g(x) = prod over i < parity of (x - alpha^(first_root + i)); parity + 1 coefficients, lowest first.
Steps: start with 1; for each root multiply the current polynomial by (x + root). Errors: `InvalidInput` (parity in 1..2^m - 1; first_root), `BufferTooSmall`.
Source: definition of the code by its generator.

## rs2m_encode
Calculates: the systematic word of a message of k symbols: parity symbols first, then the message.
Steps: build g in the scratch memory (at least 2 * (n - k) + 1 symbols); the parity is the remainder of m(x) x^parity modulo g(x), found by a feedback shift register over the message from the top symbol down: feedback = message symbol XOR top register symbol, then each cell takes the cell below XOR feedback * g_j. Characteristic 2, so subtraction is addition.
Errors: `InvalidInput`, `BufferTooSmall` (names `out`, `scratch`).
Source: definition; the register is polynomial long division by the monic g.

## rs2m_encode_bytes
Same as `rs2m_encode` for m = 8 with u8 symbols (`InvalidInput`, name `field`, for other m).

## rs2m_syndromes
Calculates: S_i = c(alpha^(first_root + i)) for i < n - k.
Steps: Horner's rule over the n symbols at each point. Errors: `InvalidInput`, `BufferTooSmall`.
Source: definition of the syndromes.

## rs2m_syndromes_bytes
Same as `rs2m_syndromes` for m = 8 with u8 symbols.

## rs2m_decode
Calculates: the corrected word, with erasures at the given places, and the number of changed symbols.
Steps: syndromes S; all zero gives 0 changes. Berlekamp-Massey seeded with the erasure locator Gamma = prod (1 + X_j x), X_j = alpha^place, gives Lambda. Omega = S Lambda mod x^parity; Lambda' keeps the odd powers (characteristic 2). Over the places 0..n, Lambda(alpha^-i) = 0 marks a root; the error value is X^(1 - first_root) Omega(X^-1) / Lambda'(X^-1). A root count different from deg Lambda, or a zero derivative, is `DecodingFailure`. The result is checked by recomputing the syndromes of the corrections.
Errors: `InvalidInput` (erasures at most n - k, distinct, below n), `BufferTooSmall` (scratch needs 8 * (n - k + 1) symbols), `DecodingFailure`.
Source: Berlekamp-Massey (Massey 1969); not read, so the function is a gap.

## rs2m_decode_bytes
Same as `rs2m_decode` for m = 8 with u8 symbols.
