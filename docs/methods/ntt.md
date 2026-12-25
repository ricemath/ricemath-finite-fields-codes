# Methods: ntt.rs

Number-theoretic transform over GF(p) for a length n that is a power of two dividing p - 1. A root must satisfy root^(n/2) = -1 (for n = 1, root = 1); that makes it a primitive n-th root of unity.

## ntt_root
Calculates: a primitive n-th root of unity.
Equation: w = g^((p-1)/n), where g is `primitive_root`.
Derivation: g has order p - 1, so w^n = g^(p-1) = 1, and w^k = g^(k(p-1)/n) = 1 only when p - 1 divides k(p-1)/n, i.e. when n divides k. So the order of w is exactly n.
Errors: `InvalidInput` (name `n`) unless n is a power of two dividing p - 1.

## ntt
Calculates, in place: X_k = sum over j of x_j w^(jk).
Steps: check the length, that values are below p and the root; reorder the data by bit reversal; then for block length 2, 4, ..., n, combine halves: (u, v) -> (u + w^i v, u - w^i v) with the twiddle w^i advanced by a multiplication.
Errors: `InvalidInput` (data length, data value, root).
Source: Cooley and Tukey (1965); not read.

## intt
Calculates, in place: the inverse transform.
Steps: the same checks, the same transform with root^-1, then multiplication of every value by n^-1 mod p.
Source: the inversion formula of the transform (sum of w^(jk) over k is 0 unless j = 0, and n then); standard, not read.

## convolve_cyclic_mod
Calculates: the cyclic convolution of a and b (length n each) mod p into `out[..n]`, using `scratch[..n]`.
Steps: copy a and b into the two buffers, transform both with the root from `ntt_root`, multiply point by point, transform back.
Errors: `InvalidInput` (a length, b length, values), `BufferTooSmall`.
Source: the convolution theorem (von zur Gathen and Gerhard); not read.

## convolve_mod
Calculates: the linear convolution mod p; returns the number of result entries m = len(a) + len(b) - 1. The buffers need the next power of two n >= m; `out[m..n]` is zero.
Steps: as the cyclic form with zero padding to n.
Errors: `InvalidInput` (empty input, values, n does not divide p - 1), `Overflow`, `BufferTooSmall`.
Source: as above; not read.
