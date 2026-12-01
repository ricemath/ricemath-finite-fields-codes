# Finite fields and error-correcting codes: how-to guides

Find a Rust function for finite-field arithmetic, polynomial factoring, error correction, weight enumerators or code bounds.

## What you can compute

The groups follow [README](../../README.md).

- [Prime field GF(p) arithmetic](prime-field-arithmetic-gf-p.md): compute inverses, powers, orders and primitive roots.
- [Extension field GF(p^m) arithmetic](extension-field-arithmetic-gf-p-m.md): multiply, invert and compute Frobenius, trace and norm.
- [Irreducible and primitive polynomials](irreducible-and-primitive-polynomials.md): test or find a modulus with Rabin's test and order checks.
- [Polynomial factoring over GF(p)](polynomial-factoring-over-gf-p.md): split polynomials into monic irreducibles with multiplicities.
- [Hamming and Reed-Muller codes](hamming-and-reed-muller-codes.md): correct binary words and detect double errors with extended Hamming.
- [Reed-Solomon encode and decode](reed-solomon-encode-and-decode.md): correct prime-field symbol errors.
- [BCH encode and decode](bch-encode-and-decode.md): correct bits with binary primitive narrow-sense BCH codes.
- [Weight distribution and MacWilliams identity](weight-distribution-and-macwilliams-identity.md): count weights and transform to the dual code.
- [Bounds on code size](code-size-bounds.md): compare size bounds and the Griesmer length bound.

## Which function do I need?

| Question or synonym | Function and guide |
|---|---|
| Modular inverse, Galois field GF(p), multiplicative order? | [`Fp::inv`, `Fp::order`, `Fp::primitive_root`](prime-field-arithmetic-gf-p.md) |
| GF(p^m) product, quotient ring, Frobenius, trace or norm? | [`ExtField::mul`, `inv`, `frobenius`, `trace`, `norm`](extension-field-arithmetic-gf-p-m.md) |
| Rabin test, irreducible modulus, primitive polynomial? | [`is_irreducible`, `is_primitive`, `first_primitive`](irreducible-and-primitive-polynomials.md) |
| Square-free decomposition, distinct-degree factors, Cantor-Zassenhaus? | [`squarefree_factorization`, `distinct_degree_factorization`, `factor`](polynomial-factoring-over-gf-p.md) |
| Single-bit correction, SECDED, Reed majority logic? | [`hamming_decode`, `extended_hamming_decode`, `rm_decode`](hamming-and-reed-muller-codes.md) |
| Symbol errors, Berlekamp-Massey, Chien search, Forney? | [`rs_encode`, `rs_decode`](reed-solomon-encode-and-decode.md) |
| Binary BCH, Bose-Chaudhuri-Hocquenghem, narrow-sense codes? | [`bch_encode`, `bch_decode`](bch-encode-and-decode.md) |
| Weight enumerator, dual code, Krawtchouk, MacWilliams transform? | [`weight_distribution`, `krawtchouk`, `macwilliams`](weight-distribution-and-macwilliams-identity.md) |
| Sphere packing, Singleton, Gilbert-Varshamov, Plotkin, Griesmer? | [`sphere_volume`, `hamming_bound`, `griesmer_length`](code-size-bounds.md) |
