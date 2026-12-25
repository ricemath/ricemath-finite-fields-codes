# Methods: factor.rs

Factors are returned monic, sorted by degree then by coefficients from the top; at most 64 degrees (`MAX_DEGREE`).

## factor
Calculates: the full factorization of a nonzero polynomial f over GF(p) as irreducible factors with multiplicities; returns the count of factors written.
Steps: `squarefree_factorization` splits f into parts with a multiplicity each; `distinct_degree_factorization` splits each part by the degree d of its irreducible factors; each such product is split into degree-d factors by the equal-degree routine below. Results are sorted and written to `out`.
Errors: `InvalidInput` (f is zero), `BufferTooSmall`, `Overflow` (capacity).
Source: the three-stage scheme of von zur Gathen and Gerhard; not read.

## equal_degree_factorization
Calculates: the irreducible factors of f when all have the same degree d.
Steps: a distinct-degree pass must give exactly one group of degree d, else `InvalidInput`. Then repeatedly split a polynomial u of degree above d: draw a random a of degree below deg u from a splitmix64 stream (fixed start 0, so the result is repeatable); for odd p compute b = a + a^p + ... + a^(p^(d-1)) mod u... (the trace form is computed as the product a * a^p * ... for odd p, then b^((p-1)/2) - 1); for p = 2 the sum a + a^2 + ... ; g = gcd(b, u). When g is neither 1 nor u, replace u by g and u / g; otherwise draw again. Polynomials of degree d are kept as factors.
Errors: `InvalidInput` (f constant, d does not divide the degree, or the factors are not all of degree d), `BufferTooSmall`.
Source: Cantor and Zassenhaus (1981); not read. The choice of random stream is the code's own.
