# Methods: reed_solomon.rs

Reed-Solomon codes over GF(p), narrow sense (first root alpha^1). Checks in order: n in 2..=64, k in 1..n, alpha not 0 and of multiplicative order exactly n (`InvalidInput`, names `n`, `k`, `alpha`); the symbol slices have exactly the stated length with symbols below p (names `message`, `word`); `out` has room (`BufferTooSmall`).

## rs_generator
Calculates: g(x) = prod over i = 1..n-k of (x - alpha^i); n - k + 1 coefficients, lowest first.
Steps: start with 1 and multiply by each linear factor (x - alpha^i) in ascending i with `mul_buf`.
Errors: `InvalidInput`, `BufferTooSmall`.
Source: definition of the code by its generator polynomial.

## rs_encode
Calculates: the systematic codeword of a message of k symbols; n symbols in `out`.
Equation: c(x) = m(x) x^(n-k) - (m(x) x^(n-k) mod g(x)).
Steps: build g; shift the message by n - k places; take the remainder on division by g; subtract it. The parity is c_0..c_(n-k-1) and the message sits in c_(n-k)..c_(n-1).
Derivation: c is a multiple of g because it differs from m x^(n-k) by its remainder, so c(alpha^i) = 0 for i = 1..n-k, and the top k coefficients are the message.
Errors: `InvalidInput`, `BufferTooSmall`.

## rs_syndromes
Calculates: S_j = c(alpha^j) for j = 1..n-k, in out[j-1].
Steps: evaluate the word polynomial at each alpha^j with Horner's rule (`eval_buf`). A codeword has all syndromes 0 by the definition of g.
Errors: `InvalidInput`, `BufferTooSmall`.
Source: definition of the syndromes.
