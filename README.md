# ricemath-finite-fields-codes

Exact finite-field and coding-theory math in Rust: GF(p) for a prime `p < 2^32` and GF(p^m) with any
monic modulus; dense polynomials over GF(p) up to degree 64 with irreducibility and primitivity tests
and complete factoring (square-free, distinct-degree, Cantor-Zassenhaus); binary Hamming, extended
Hamming and Reed-Muller codes; Reed-Solomon codes over GF(p) and binary BCH codes with
bounded-distance decoders; weight distributions, Krawtchouk values and the MacWilliams identity; the
Singleton, Hamming, Gilbert-Varshamov, Plotkin and Griesmer bounds. `no_std`, no allocation (caller
slices), no unsafe code, no float and no dependency.

## Status: 0.1.0 ready for the owner's publish

Release 0.1.0 implements all planned modules. See [the release checklist](docs/release-checklist-0.1.md)
for validation results and owner decisions. Nothing is published; `publish = false` remains set.

Every value is an exact integer. Each fixture value comes from two routes or more: the definitions in
Python integers, an independent search or formula, and sympy. A test compares by equality.

```rust
use ricemath_finite_fields_codes::{Fp, poly};

let f = Fp::new(13).unwrap();
assert_eq!(f.inv(5), Ok(8)); // 5 * 8 = 40 = 1 mod 13
assert_eq!(f.primitive_root(), 2);
// x^3 + 2x + 1 at x = 3: 27 + 6 + 1 = 34 = 8 mod 13.
assert_eq!(poly::eval(f, &[1, 2, 0, 1], 3), Ok(8));
```

Polynomials are slices of `u32` coefficients, lowest degree first, degree up to `MAX_DEGREE = 64`;
the caller gives the output slices.

## Functions

Counts and fixture routes below come from [the validation report](docs/validation-report.json);
ranges and methods come from `spec/*.yaml`. Names use the fixture identifiers: `field` methods
belong to `Fp`, and `ext` methods belong to `ExtField`. O = definitions, S = independent search
or formula, X = sympy values; each module also has property tests (route P). Routes listed in
the table have nonzero row counts, including error rows. Every comparison is exact.

| Function | What it gives | Stated range | Value rows | Error rows | Fixture routes |
|---|---|---|---:|---:|---|
| `bch::bch_dimension` | Binary BCH dimension | [m in 2..=6 (else InvalidInput m); prim of degree m and primitive (InvalidInput prim); t >= 1 and deg g < n (InvalidInput t); message below 2^k; word below 2^n](spec/bch.yaml) | 19 | 7 | O; O,S |
| `bch::bch_encode` | Systematic binary BCH codeword | [m in 2..=6 (else InvalidInput m); prim of degree m and primitive (InvalidInput prim); t >= 1 and deg g < n (InvalidInput t); message below 2^k; word below 2^n](spec/bch.yaml) | 57 | 1 | O; O,S |
| `bch::bch_generator` | Binary BCH generator polynomial | [m in 2..=6 (else InvalidInput m); prim of degree m and primitive (InvalidInput prim); t >= 1 and deg g < n (InvalidInput t); message below 2^k; word below 2^n](spec/bch.yaml) | 19 | 7 | O; O,S |
| `bch::bch_syndromes` | Binary BCH syndromes | [m in 2..=6 (else InvalidInput m); prim of degree m and primitive (InvalidInput prim); t >= 1 and deg g < n (InvalidInput t); message below 2^k; word below 2^n](spec/bch.yaml) | 213 | 1 | O; O,S |
| `bch_decode::bch_decode` | Bounded-distance binary BCH correction | [Binary; m in 2..=6; primitive prim of degree m, t >= 1, deg g < 2^m - 1; as bch_syndromes; no codeword within t: DecodingFailure](spec/bch_decode.yaml) | 179 | 35 | O; O,S |
| `bounds::gilbert_varshamov_bound` | Gilbert-Varshamov lower bound | [q >= 2, n >= 1, d in 1..=n, r <= n, k >= 1 (else InvalidInput with the name); a value above the return type: Overflow; Plotkin outside its cases: NoValue](spec/bounds.yaml) | 30 | 18 | O; O,S |
| `bounds::griesmer_length` | Griesmer minimum length | [q >= 2, n >= 1, d in 1..=n, r <= n, k >= 1 (else InvalidInput with the name); a value above the return type: Overflow; Plotkin outside its cases: NoValue](spec/bounds.yaml) | 7 | 4 | O; O,S |
| `bounds::hamming_bound` | Hamming upper bound | [q >= 2, n >= 1, d in 1..=n, r <= n, k >= 1 (else InvalidInput with the name); a value above the return type: Overflow; Plotkin outside its cases: NoValue](spec/bounds.yaml) | 30 | 18 | O; O,S |
| `bounds::plotkin_bound` | Binary Plotkin upper bound | [q >= 2, n >= 1, d in 1..=n, r <= n, k >= 1 (else InvalidInput with the name); a value above the return type: Overflow; Plotkin outside its cases: NoValue](spec/bounds.yaml) | 14 | 5 | O; O,S |
| `bounds::singleton_bound` | Singleton upper bound | [q >= 2, n >= 1, d in 1..=n, r <= n, k >= 1 (else InvalidInput with the name); a value above the return type: Overflow; Plotkin outside its cases: NoValue](spec/bounds.yaml) | 36 | 12 | O; O,S |
| `bounds::sphere_volume` | Hamming sphere volume | [q >= 2, n >= 1, d in 1..=n, r <= n, k >= 1 (else InvalidInput with the name); a value above the return type: Overflow; Plotkin outside its cases: NoValue](spec/bounds.yaml) | 6 | 4 | O; O,S |
| `ext::add` | Sum | [Monic modulus degree 1..=32; modulus monic, degree 1..=32, coefficients below p (else InvalidInput modulus); elements exactly m coefficients below p (InvalidInput a or b); a zero divisor: NoInverse](spec/ext.yaml) | 49 | 1 | O; O,S |
| `ext::frobenius` | Frobenius image | [Monic modulus degree 1..=32; modulus monic, degree 1..=32, coefficients below p (else InvalidInput modulus); elements exactly m coefficients below p (InvalidInput a or b); a zero divisor: NoInverse](spec/ext.yaml) | 49 | 0 | O,X |
| `ext::inv` | Multiplicative inverse | [Monic modulus degree 1..=32; modulus monic, degree 1..=32, coefficients below p (else InvalidInput modulus); elements exactly m coefficients below p (InvalidInput a or b); a zero divisor: NoInverse](spec/ext.yaml) | 37 | 12 | O,X |
| `ext::mul` | Product | [Monic modulus degree 1..=32; modulus monic, degree 1..=32, coefficients below p (else InvalidInput modulus); elements exactly m coefficients below p (InvalidInput a or b); a zero divisor: NoInverse](spec/ext.yaml) | 49 | 1 | O; O,X |
| `ext::new` | Checked field constructor | [Monic modulus degree 1..=32; modulus monic, degree 1..=32, coefficients below p (else InvalidInput modulus); elements exactly m coefficients below p (InvalidInput a or b); a zero divisor: NoInverse](spec/ext.yaml) | 8 | 5 | O; O,X |
| `ext::norm` | Norm to GF(p) | [Monic modulus degree 1..=32; modulus monic, degree 1..=32, coefficients below p (else InvalidInput modulus); elements exactly m coefficients below p (InvalidInput a or b); a zero divisor: NoInverse](spec/ext.yaml) | 49 | 0 | O,S; O,S,X; O,X |
| `ext::pow` | Power | [Monic modulus degree 1..=32; modulus monic, degree 1..=32, coefficients below p (else InvalidInput modulus); elements exactly m coefficients below p (InvalidInput a or b); a zero divisor: NoInverse](spec/ext.yaml) | 196 | 0 | O,X |
| `ext::sub` | Difference | [Monic modulus degree 1..=32; modulus monic, degree 1..=32, coefficients below p (else InvalidInput modulus); elements exactly m coefficients below p (InvalidInput a or b); a zero divisor: NoInverse](spec/ext.yaml) | 49 | 0 | O,S |
| `ext::trace` | Trace to GF(p) | [Monic modulus degree 1..=32; modulus monic, degree 1..=32, coefficients below p (else InvalidInput modulus); elements exactly m coefficients below p (InvalidInput a or b); a zero divisor: NoInverse](spec/ext.yaml) | 49 | 0 | O,S; O,S,X |
| `factor::equal_degree_factorization` | Equal-degree irreducible factors | [f not zero, degree at most MAX_DEGREE, coefficients below p (else InvalidInput f); equal-degree: deg f >= 1, d &#124; deg f (InvalidInput d), f a product of distinct irreducibles of degree d (InvalidInput f)](spec/factor.yaml) | 8 | 5 | O; O,S,X; O,X |
| `factor::factor` | Complete monic irreducible factorization | [f not zero, degree at most MAX_DEGREE, coefficients below p (else InvalidInput f); equal-degree: deg f >= 1, d &#124; deg f (InvalidInput d), f a product of distinct irreducibles of degree d (InvalidInput f)](spec/factor.yaml) | 29 | 2 | O; O,S,X; O,X |
| `field::add` | Sum | [p < 2^32; p prime (else InvalidInput p); element arguments are any u32 (reduced mod p); inv, div of 0: NoInverse; order of 0: InvalidInput a](spec/field.yaml) | 63 | 0 | O,S |
| `field::div` | Quotient | [p < 2^32; p prime (else InvalidInput p); element arguments are any u32 (reduced mod p); inv, div of 0: NoInverse; order of 0: InvalidInput a](spec/field.yaml) | 51 | 12 | O,S |
| `field::inv` | Multiplicative inverse | [p < 2^32; p prime (else InvalidInput p); element arguments are any u32 (reduced mod p); inv, div of 0: NoInverse; order of 0: InvalidInput a](spec/field.yaml) | 34 | 20 | O,S,X |
| `field::is_prime` | Deterministic primality test | [p < 2^32; p prime (else InvalidInput p); element arguments are any u32 (reduced mod p); inv, div of 0: NoInverse; order of 0: InvalidInput a](spec/field.yaml) | 14 | 0 | O,S,X |
| `field::mul` | Product | [p < 2^32; p prime (else InvalidInput p); element arguments are any u32 (reduced mod p); inv, div of 0: NoInverse; order of 0: InvalidInput a](spec/field.yaml) | 63 | 0 | O,S |
| `field::neg` | Additive inverse | [p < 2^32; p prime (else InvalidInput p); element arguments are any u32 (reduced mod p); inv, div of 0: NoInverse; order of 0: InvalidInput a](spec/field.yaml) | 54 | 0 | O,S |
| `field::new` | Checked field constructor | [p < 2^32; p prime (else InvalidInput p); element arguments are any u32 (reduced mod p); inv, div of 0: NoInverse; order of 0: InvalidInput a](spec/field.yaml) | 5 | 9 | O,S,X |
| `field::order` | Multiplicative order | [p < 2^32; p prime (else InvalidInput p); element arguments are any u32 (reduced mod p); inv, div of 0: NoInverse; order of 0: InvalidInput a](spec/field.yaml) | 34 | 20 | O,S,X; O,X |
| `field::pow` | Power | [p < 2^32; p prime (else InvalidInput p); element arguments are any u32 (reduced mod p); inv, div of 0: NoInverse; order of 0: InvalidInput a](spec/field.yaml) | 54 | 0 | O,S |
| `field::primitive_root` | Least primitive root | [p < 2^32; p prime (else InvalidInput p); element arguments are any u32 (reduced mod p); inv, div of 0: NoInverse; order of 0: InvalidInput a](spec/field.yaml) | 9 | 0 | O,S,X; O,X |
| `field::sub` | Difference | [p < 2^32; p prime (else InvalidInput p); element arguments are any u32 (reduced mod p); inv, div of 0: NoInverse; order of 0: InvalidInput a](spec/field.yaml) | 63 | 0 | O,S |
| `hamming::extended_hamming_decode` | Extended Hamming correction and double-error detection | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](spec/hamming.yaml) | 40 | 23 | O; O,S |
| `hamming::extended_hamming_encode` | Extended Hamming codeword | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](spec/hamming.yaml) | 20 | 3 | O; O,S |
| `hamming::hamming_decode` | Corrected Hamming word and message | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](spec/hamming.yaml) | 60 | 3 | O; O,S |
| `hamming::hamming_encode` | Hamming codeword | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](spec/hamming.yaml) | 20 | 3 | O; O,S |
| `hamming::hamming_syndrome` | Hamming syndrome | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](spec/hamming.yaml) | 60 | 3 | O; O,S |
| `irreducible::first_irreducible` | First irreducible in the stated search order | [f of degree 1..=MAX_DEGREE, coefficients below p (else InvalidInput f); m in 1..=MAX_DEGREE (InvalidInput m); p^m - 1 above u64: Overflow](spec/irreducible.yaml) | 17 | 2 | O; O,S,X; O,X |
| `irreducible::first_primitive` | First primitive in the stated search order | [f of degree 1..=MAX_DEGREE, coefficients below p (else InvalidInput f); m in 1..=MAX_DEGREE (InvalidInput m); p^m - 1 above u64: Overflow](spec/irreducible.yaml) | 16 | 3 | O; O,S; O,S,X; O,X |
| `irreducible::is_irreducible` | Rabin irreducibility test | [f of degree 1..=MAX_DEGREE, coefficients below p (else InvalidInput f); m in 1..=MAX_DEGREE (InvalidInput m); p^m - 1 above u64: Overflow](spec/irreducible.yaml) | 66 | 4 | O; O,S,X; O,X |
| `irreducible::is_primitive` | Primitive polynomial test | [f of degree 1..=MAX_DEGREE, coefficients below p (else InvalidInput f); m in 1..=MAX_DEGREE (InvalidInput m); p^m - 1 above u64: Overflow](spec/irreducible.yaml) | 66 | 4 | O; O,S,X; O,X |
| `irreducible::order_of_x` | Order of x modulo a polynomial | [f of degree 1..=MAX_DEGREE, coefficients below p (else InvalidInput f); m in 1..=MAX_DEGREE (InvalidInput m); p^m - 1 above u64: Overflow](spec/irreducible.yaml) | 24 | 46 | O; O,S,X; O,X |
| `poly::add` | Sum | [coefficients below p and degree at most MAX_DEGREE (else InvalidInput with the name); a zero divisor or modulus: InvalidInput b or m; a short output: BufferTooSmall](spec/poly.yaml) | 50 | 2 | O; O,X |
| `poly::degree` | Polynomial degree | [coefficients below p and degree at most MAX_DEGREE (else InvalidInput with the name); a zero divisor or modulus: InvalidInput b or m; a short output: BufferTooSmall](spec/poly.yaml) | 6 | 0 | O,S |
| `poly::derivative` | Formal derivative | [coefficients below p and degree at most MAX_DEGREE (else InvalidInput with the name); a zero divisor or modulus: InvalidInput b or m; a short output: BufferTooSmall](spec/poly.yaml) | 50 | 0 | O,X |
| `poly::div_rem` | Quotient and remainder | [coefficients below p and degree at most MAX_DEGREE (else InvalidInput with the name); a zero divisor or modulus: InvalidInput b or m; a short output: BufferTooSmall](spec/poly.yaml) | 50 | 1 | O; O,X |
| `poly::eval` | Polynomial value | [coefficients below p and degree at most MAX_DEGREE (else InvalidInput with the name); a zero divisor or modulus: InvalidInput b or m; a short output: BufferTooSmall](spec/poly.yaml) | 50 | 1 | O; O,S,X |
| `poly::gcd` | Monic greatest common divisor | [coefficients below p and degree at most MAX_DEGREE (else InvalidInput with the name); a zero divisor or modulus: InvalidInput b or m; a short output: BufferTooSmall](spec/poly.yaml) | 50 | 2 | O; O,X |
| `poly::monic` | Monic normalization | [coefficients below p and degree at most MAX_DEGREE (else InvalidInput with the name); a zero divisor or modulus: InvalidInput b or m; a short output: BufferTooSmall](spec/poly.yaml) | 44 | 1 | O; O,X |
| `poly::mul` | Product | [coefficients below p and degree at most MAX_DEGREE (else InvalidInput with the name); a zero divisor or modulus: InvalidInput b or m; a short output: BufferTooSmall](spec/poly.yaml) | 50 | 2 | O; O,S,X |
| `poly::mul_mod` | Product modulo a polynomial | [coefficients below p and degree at most MAX_DEGREE (else InvalidInput with the name); a zero divisor or modulus: InvalidInput b or m; a short output: BufferTooSmall](spec/poly.yaml) | 50 | 1 | O; O,X |
| `poly::pow_mod` | Power modulo a polynomial | [coefficients below p and degree at most MAX_DEGREE (else InvalidInput with the name); a zero divisor or modulus: InvalidInput b or m; a short output: BufferTooSmall](spec/poly.yaml) | 250 | 2 | O; O,X |
| `poly::rem` | Remainder | [coefficients below p and degree at most MAX_DEGREE (else InvalidInput with the name); a zero divisor or modulus: InvalidInput b or m; a short output: BufferTooSmall](spec/poly.yaml) | 50 | 1 | O; O,X |
| `poly::scale` | Scalar product | [coefficients below p and degree at most MAX_DEGREE (else InvalidInput with the name); a zero divisor or modulus: InvalidInput b or m; a short output: BufferTooSmall](spec/poly.yaml) | 50 | 0 | O,X |
| `poly::sub` | Difference | [coefficients below p and degree at most MAX_DEGREE (else InvalidInput with the name); a zero divisor or modulus: InvalidInput b or m; a short output: BufferTooSmall](spec/poly.yaml) | 50 | 2 | O; O,X |
| `reed_muller::rm_decode` | Majority-logic decoded word and message | [m in 1..=6 (else InvalidInput m), r in 0..=m (InvalidInput r); message below 2^k; word below 2^(2^m); a tie of the votes: DecodingFailure](spec/reed_muller.yaml) | 136 | 1 | O; O,S |
| `reed_muller::rm_dimension` | Reed-Muller dimension | [m in 1..=6 (else InvalidInput m), r in 0..=m (InvalidInput r); message below 2^k; word below 2^(2^m); a tie of the votes: DecodingFailure](spec/reed_muller.yaml) | 15 | 3 | O; O,S |
| `reed_muller::rm_encode` | Reed-Muller codeword | [m in 1..=6 (else InvalidInput m), r in 0..=m (InvalidInput r); message below 2^k; word below 2^(2^m); a tie of the votes: DecodingFailure](spec/reed_muller.yaml) | 60 | 4 | O; O,S |
| `reed_muller::rm_generator` | Reed-Muller generator rows | [m in 1..=6 (else InvalidInput m), r in 0..=m (InvalidInput r); message below 2^k; word below 2^(2^m); a tie of the votes: DecodingFailure](spec/reed_muller.yaml) | 15 | 0 | O,S |
| `reed_solomon::rs_encode` | Systematic Reed-Solomon codeword | [Prime field; n divides p - 1; n in 2..=64, k in 1..n, alpha of order exactly n (else InvalidInput n, k or alpha); message k and word n entries below p](spec/reed_solomon.yaml) | 27 | 1 | O; O,S |
| `reed_solomon::rs_generator` | Reed-Solomon generator polynomial | [Prime field; n divides p - 1; n in 2..=64, k in 1..n, alpha of order exactly n (else InvalidInput n, k or alpha); message k and word n entries below p](spec/reed_solomon.yaml) | 9 | 7 | O; O,S |
| `reed_solomon::rs_syndromes` | Reed-Solomon syndromes | [Prime field; n divides p - 1; n in 2..=64, k in 1..n, alpha of order exactly n (else InvalidInput n, k or alpha); message k and word n entries below p](spec/reed_solomon.yaml) | 123 | 1 | O; O,S |
| `rs_decode::rs_decode` | Bounded-distance Reed-Solomon correction | [Prime field; n divides p - 1; n in 2..=64, k in 1..n, alpha of order n; as rs_syndromes; no codeword within floor((n - k)/2): DecodingFailure](spec/rs_decode.yaml) | 80 | 44 | O; O,S |
| `sqfree::distinct_degree_factorization` | Factors grouped by irreducible degree | [f not zero, degree at most MAX_DEGREE, coefficients below p (else InvalidInput f); distinct-degree: f square-free (InvalidInput f); a short out: BufferTooSmall](spec/sqfree.yaml) | 29 | 3 | O; O,S,X; O,X |
| `sqfree::squarefree_factorization` | Square-free factors and multiplicities | [f not zero, degree at most MAX_DEGREE, coefficients below p (else InvalidInput f); distinct-degree: f square-free (InvalidInput f); a short out: BufferTooSmall](spec/sqfree.yaml) | 29 | 2 | O; O,S,X; O,X |
| `weights::krawtchouk` | Krawtchouk polynomial value | [n in 1..=64, k in 1..=n, p^k <= 2^24 (else InvalidInput n or k), generator k n entries below p; q >= 2, j, x <= n <= 64; a not a distribution of a linear code: InvalidInput a; an i128 or u64 overflow: Overflow](spec/weights.yaml) | 6 | 8 | O; O,S |
| `weights::macwilliams` | Dual weight distribution | [n in 1..=64, k in 1..=n, p^k <= 2^24 (else InvalidInput n or k), generator k n entries below p; q >= 2, j, x <= n <= 64; a not a distribution of a linear code: InvalidInput a; an i128 or u64 overflow: Overflow](spec/weights.yaml) | 7 | 7 | O; O,S; O,S,X |
| `weights::weight_distribution` | Enumerated linear-code weight distribution | [n in 1..=64, k in 1..=n, p^k <= 2^24 (else InvalidInput n or k), generator k n entries below p; q >= 2, j, x <= n <= 64; a not a distribution of a linear code: InvalidInput a; an i128 or u64 overflow: Overflow](spec/weights.yaml) | 8 | 7 | O; O,S |

Total: 69 fixture functions, 3359 value rows and 396 error rows; no failed rows.
`Fp::modulus`, `Fp::reduce`, and `ExtField::degree` are accessors without fixture rows;
properties cover them in the module tests. Caller buffers must have the required output capacity.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
