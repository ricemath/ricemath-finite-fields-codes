# ricemath-finite-fields-codes

This crate calculates exact finite field (Galois field) arithmetic in GF(p) and GF(p^m).
It also factors polynomials over GF(p) with Rabin's test and the Cantor-Zassenhaus method.
It encodes and corrects words with Hamming, Reed-Muller, Reed-Solomon and binary BCH codes.
It is for engineers and scientists who need exact integer results with no floating point.

- `no_std`, with no allocation.
- No unsafe code and no dependency.
- No `f32` and no `f64`: every value is an exact integer.
- The same result on every platform.

## Install

```sh
cargo add ricemath-finite-fields-codes
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-finite-fields-codes = "0.1"
```

For `no_std`, turn off the default feature `std`: add `default-features = false` to that line.

## Example

This example encodes two symbols over GF(7). It damages two symbols and then corrects them:

```rust
use ricemath_finite_fields_codes::{Fp, rs_decode, rs_encode};

let gf7 = Fp::new(7)?;
let (mut sent, mut fixed) = ([0; 6], [0; 6]);
rs_encode(gf7, 6, 2, 3, &[4, 5], &mut sent)?; // n = 6, k = 2, alpha = 3
let mut received = sent;
received[0] = gf7.add(received[0], 1);
received[3] = gf7.add(received[3], 2);
let errors = rs_decode(gf7, 6, 2, 3, &received, &mut fixed)?;
assert_eq!((errors, fixed), (2, sent));
assert_eq!(fixed[4..], [4, 5]); // the message is in the high positions
```

## What you can calculate

Start at the [guide index and “Which function do I need?”](docs/guide/index.md).

- [Prime field GF(p) arithmetic](docs/guide/prime-field-arithmetic-gf-p.md): inverse, power, multiplicative order, primitive root, prime test (`p < 2^32`).
- [Extension field GF(p^m) arithmetic](docs/guide/extension-field-arithmetic-gf-p-m.md): product, inverse, Frobenius, trace, norm (degree 1 to 32).
- [Irreducible and primitive polynomials](docs/guide/irreducible-and-primitive-polynomials.md): Rabin's test, order of `x`, first polynomial of a degree.
- [Polynomial factoring over GF(p)](docs/guide/polynomial-factoring-over-gf-p.md): square-free, distinct-degree and Cantor-Zassenhaus factorization (degree up to 64).
- [Hamming and Reed-Muller codes](docs/guide/hamming-and-reed-muller-codes.md): encode and correct binary words, SECDED with the extended Hamming code.
- [Reed-Solomon encode and decode](docs/guide/reed-solomon-encode-and-decode.md): codes over GF(p) with Berlekamp-Massey, Chien search and Forney's formula.
- [BCH encode and decode](docs/guide/bch-encode-and-decode.md): binary primitive narrow-sense BCH codes, length up to 63.
- [Weight distribution and MacWilliams identity](docs/guide/weight-distribution-and-macwilliams-identity.md): codeword weight counts, dual code, Krawtchouk polynomials.
- [Bounds on code size](docs/guide/code-size-bounds.md): Singleton, Hamming (sphere packing), Gilbert-Varshamov, Plotkin, Griesmer.

## Function validation and ranges

The counts and fixture routes come from [the validation report](docs/validation-report.json).
The ranges and methods come from `spec/*.yaml`. Names are the fixture identifiers: `field` methods
belong to `Fp`, and `ext` methods belong to `ExtField`. The routes are: O = definitions, S =
independent search or formula, X = sympy values. Each module also has property tests (route P).
The table lists only routes with nonzero row counts, error rows included. Every comparison is exact.

| Function | What it gives | Stated range | Value rows | Error rows | Fixture routes |
|---|---|---|---:|---:|---|
| `bch::bch_dimension` | Binary BCH dimension | [m in 2..=6 (else InvalidInput m); prim of degree m and primitive (InvalidInput prim); t >= 1 and deg g < n (InvalidInput t); message below 2^k; word below 2^n](spec/bch.yaml) | 19 | 7 | O; O,S |
| `bch::bch_encode` | Systematic binary BCH codeword | [m in 2..=6 (else InvalidInput m); prim of degree m and primitive (InvalidInput prim); t >= 1 and deg g < n (InvalidInput t); message below 2^k; word below 2^n](spec/bch.yaml) | 57 | 1 | O; O,S |
| `bch::bch_generator` | Binary BCH generator polynomial | [m in 2..=6 (else InvalidInput m); prim of degree m and primitive (InvalidInput prim); t >= 1 and deg g < n (InvalidInput t); message below 2^k; word below 2^n](spec/bch.yaml) | 19 | 7 | O; O,S |
| `bch::bch_syndromes` | Binary BCH syndromes | [m in 2..=6 (else InvalidInput m); prim of degree m and primitive (InvalidInput prim); t >= 1 and deg g < n (InvalidInput t); message below 2^k; word below 2^n](spec/bch.yaml) | 213 | 1 | O; O,S |
| `bch_decode::bch_decode` | Bounded-distance binary BCH correction | [Binary; m in 2..=6; primitive prim of degree m, t >= 1, deg g < 2^m - 1; as bch_syndromes; no codeword within t: DecodingFailure](spec/bch_decode.yaml) | 179 | 35 | O; O,S |
| `bounds::gilbert_varshamov_bound` | Gilbert-Varshamov lower bound | [q >= 2, n >= 1, d in 1..=n; u128 overflow checked](spec/bounds.yaml) | 30 | 18 | O; O,S |
| `bounds::griesmer_length` | Griesmer minimum length | [q >= 2, k >= 1, d >= 1 (u64); u64 overflow checked](spec/bounds.yaml) | 7 | 4 | O; O,S |
| `bounds::hamming_bound` | Hamming upper bound | [q >= 2, n >= 1, d in 1..=n; u128 overflow checked](spec/bounds.yaml) | 30 | 18 | O; O,S |
| `bounds::plotkin_bound` | Binary Plotkin upper bound | [Binary; n >= 1, d in 1..=n; NoValue outside the stated Plotkin cases](spec/bounds.yaml) | 14 | 5 | O; O,S |
| `bounds::singleton_bound` | Singleton upper bound | [q >= 2, n >= 1, d in 1..=n; u128 overflow checked](spec/bounds.yaml) | 36 | 12 | O; O,S |
| `bounds::sphere_volume` | Hamming sphere volume | [q >= 2, 0 <= r <= n (n = 0 allowed); u128 overflow checked](spec/bounds.yaml) | 6 | 4 | O; O,S |
| `ext::add` | Sum | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p](spec/ext.yaml) | 49 | 1 | O; O,S |
| `ext::frobenius` | Frobenius image | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p](spec/ext.yaml) | 49 | 0 | O,X |
| `ext::inv` | Multiplicative inverse | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p; zero divisors give NoInverse](spec/ext.yaml) | 37 | 12 | O,X |
| `ext::mul` | Product | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p](spec/ext.yaml) | 49 | 1 | O; O,X |
| `ext::new` | Checked field constructor | [Monic modulus degree 1..=32, coefficients below p](spec/ext.yaml) | 8 | 5 | O; O,X |
| `ext::norm` | Norm to GF(p) | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p](spec/ext.yaml) | 49 | 0 | O,S; O,S,X; O,X |
| `ext::pow` | Power | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p](spec/ext.yaml) | 196 | 0 | O,X |
| `ext::sub` | Difference | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p](spec/ext.yaml) | 49 | 0 | O,S |
| `ext::trace` | Trace to GF(p) | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p](spec/ext.yaml) | 49 | 0 | O,S; O,S,X |
| `factor::equal_degree_factorization` | Equal-degree irreducible factors | [f not zero, degree at most MAX_DEGREE, coefficients below p (else InvalidInput f); equal-degree: deg f >= 1, d &#124; deg f (InvalidInput d), f a product of distinct irreducibles of degree d (InvalidInput f)](spec/factor.yaml) | 8 | 5 | O; O,S,X; O,X |
| `factor::factor` | Complete monic irreducible factorization | [f not zero, degree at most MAX_DEGREE, coefficients below p (else InvalidInput f); equal-degree: deg f >= 1, d &#124; deg f (InvalidInput d), f a product of distinct irreducibles of degree d (InvalidInput f)](spec/factor.yaml) | 29 | 2 | O; O,S,X; O,X |
| `field::add` | Sum | [Prime p < 2^32; element arguments any u32, reduced mod p](spec/field.yaml) | 63 | 0 | O,S |
| `field::div` | Quotient | [Prime p < 2^32; element arguments any u32, reduced mod p; inverse/divisor must be nonzero mod p](spec/field.yaml) | 51 | 12 | O,S |
| `field::inv` | Multiplicative inverse | [Prime p < 2^32; element arguments any u32, reduced mod p; inverse/divisor must be nonzero mod p](spec/field.yaml) | 34 | 20 | O,S,X |
| `field::is_prime` | Deterministic primality test | [Any u32 n, including composites and 0](spec/field.yaml) | 14 | 0 | O,S,X |
| `field::mul` | Product | [Prime p < 2^32; element arguments any u32, reduced mod p](spec/field.yaml) | 63 | 0 | O,S |
| `field::neg` | Additive inverse | [Prime p < 2^32; element arguments any u32, reduced mod p](spec/field.yaml) | 54 | 0 | O,S |
| `field::new` | Checked field constructor | [Any u32 p; accepts exactly primes](spec/field.yaml) | 5 | 9 | O,S,X |
| `field::order` | Multiplicative order | [Prime p < 2^32; element arguments any u32, reduced mod p; a must be nonzero mod p](spec/field.yaml) | 34 | 20 | O,S,X; O,X |
| `field::pow` | Power | [Prime p < 2^32; element arguments any u32, reduced mod p; exponent any u64](spec/field.yaml) | 54 | 0 | O,S |
| `field::primitive_root` | Least primitive root | [Prime p < 2^32; element arguments any u32, reduced mod p](spec/field.yaml) | 9 | 0 | O,S,X; O,X |
| `field::sub` | Difference | [Prime p < 2^32; element arguments any u32, reduced mod p](spec/field.yaml) | 63 | 0 | O,S |
| `hamming::extended_hamming_decode` | Extended Hamming correction and double-error detection | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](spec/hamming.yaml) | 40 | 23 | O; O,S |
| `hamming::extended_hamming_encode` | Extended Hamming codeword | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](spec/hamming.yaml) | 20 | 3 | O; O,S |
| `hamming::hamming_decode` | Corrected Hamming word and message | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](spec/hamming.yaml) | 60 | 3 | O; O,S |
| `hamming::hamming_encode` | Hamming codeword | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](spec/hamming.yaml) | 20 | 3 | O; O,S |
| `hamming::hamming_syndrome` | Hamming syndrome | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](spec/hamming.yaml) | 60 | 3 | O; O,S |
| `irreducible::first_irreducible` | First irreducible in the stated search order | [Requested degree m in 1..=64; caller output of at least m+1 entries](spec/irreducible.yaml) | 17 | 2 | O; O,S,X; O,X |
| `irreducible::first_primitive` | First primitive in the stated search order | [Requested degree m in 1..=64; caller output of at least m+1 entries; p^degree - 1 must fit u64](spec/irreducible.yaml) | 16 | 3 | O; O,S; O,S,X; O,X |
| `irreducible::is_irreducible` | Rabin irreducibility test | [Polynomial degree 1..=64, coefficients below p](spec/irreducible.yaml) | 66 | 4 | O; O,S,X; O,X |
| `irreducible::is_primitive` | Primitive polynomial test | [Polynomial degree 1..=64, coefficients below p; p^degree - 1 must fit u64](spec/irreducible.yaml) | 66 | 4 | O; O,S,X; O,X |
| `irreducible::order_of_x` | Order of x modulo a polynomial | [Polynomial degree 1..=64, coefficients below p; irreducible with nonzero constant coefficient; p^degree - 1 must fit u64](spec/irreducible.yaml) | 24 | 46 | O; O,S,X; O,X |
| `poly::add` | Sum | [Coefficients below p, input degree <= 64; caller output buffers](spec/poly.yaml) | 50 | 2 | O; O,X |
| `poly::degree` | Polynomial degree | [Any coefficient slice; trailing zeros ignored; zero polynomial gives None](spec/poly.yaml) | 6 | 0 | O,S |
| `poly::derivative` | Formal derivative | [Coefficients below p, input degree <= 64; caller output buffers](spec/poly.yaml) | 50 | 0 | O,X |
| `poly::div_rem` | Quotient and remainder | [Coefficients below p, input degree <= 64; caller output buffers; divisor nonzero](spec/poly.yaml) | 50 | 1 | O; O,X |
| `poly::eval` | Polynomial value | [Coefficients below p, input degree <= 64; caller output buffers](spec/poly.yaml) | 50 | 1 | O; O,S,X |
| `poly::gcd` | Monic greatest common divisor | [Coefficients below p, input degree <= 64; caller output buffers](spec/poly.yaml) | 50 | 2 | O; O,X |
| `poly::monic` | Monic normalization | [Coefficients below p, input degree <= 64; caller output buffers](spec/poly.yaml) | 44 | 1 | O; O,X |
| `poly::mul` | Product | [Coefficients below p, input degree <= 64; caller output buffers](spec/poly.yaml) | 50 | 2 | O; O,S,X |
| `poly::mul_mod` | Product modulo a polynomial | [Coefficients below p, input degree <= 64; caller output buffers; modulus nonzero](spec/poly.yaml) | 50 | 1 | O; O,X |
| `poly::pow_mod` | Power modulo a polynomial | [Coefficients below p, input degree <= 64; caller output buffers; modulus nonzero](spec/poly.yaml) | 250 | 2 | O; O,X |
| `poly::rem` | Remainder | [Coefficients below p, input degree <= 64; caller output buffers; divisor nonzero](spec/poly.yaml) | 50 | 1 | O; O,X |
| `poly::scale` | Scalar product | [Coefficients below p, input degree <= 64; caller output buffers](spec/poly.yaml) | 50 | 0 | O,X |
| `poly::sub` | Difference | [Coefficients below p, input degree <= 64; caller output buffers](spec/poly.yaml) | 50 | 2 | O; O,X |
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
| `weights::krawtchouk` | Krawtchouk polynomial value | [q >= 2; j, x <= n <= 64; i128 overflow checked](spec/weights.yaml) | 6 | 8 | O; O,S |
| `weights::macwilliams` | Dual weight distribution | [q >= 2, n <= 64; a has n+1 entries and is a linear-code distribution of size q^k; overflow checked](spec/weights.yaml) | 7 | 7 | O; O,S; O,S,X |
| `weights::weight_distribution` | Enumerated linear-code weight distribution | [n in 1..=64, k in 1..=n, p^k <= 2^24; k*n generator entries below p](spec/weights.yaml) | 8 | 7 | O; O,S |

Total: 69 fixture functions, 3359 value rows and 396 error rows; no failed rows.
`Fp::modulus`, `Fp::reduce`, and `ExtField::degree` are accessors without fixture rows;
properties cover them in the module tests. Caller buffers must have the required output capacity.

## Function index

All values are exact integers. They have no physical unit. The unit words below say what is counted:
element (`0..p`), symbol, bit, coefficient, codeword. Polynomials are `&[u32]` coefficient slices,
lowest degree first. A binary word is a `u64`; bit `i` is coordinate `i`. `field` is an `Fp`.
Slices named `out` or `rows` are filled by the function.

### Free functions at the crate root

| Function | Returns (unit) | Main inputs (unit) | Note |
|---|---|---|---|
| `is_prime` | `bool` | `n` (integer) | Deterministic prime test for `u32`. |
| `is_irreducible` | `bool` | `field`, `f` (coefficients) | Rabin's test; degree 1 to 64. |
| `is_primitive` | `bool` | `field`, `f` (coefficients) | Primitive polynomial test. |
| `order_of_x` | order (powers of `x`) | `field`, `f` (coefficients) | `f` irreducible with `f(0) != 0`. |
| `first_irreducible` | length (coefficients); polynomial in `out` | `field`, `m` (degree) | Fixed search order. |
| `first_primitive` | length (coefficients); polynomial in `out` | `field`, `m` (degree) | `p^m - 1` must fit `u64`. |
| `squarefree_factorization` | count (parts) in `out` | `field`, `f` (coefficients) | `multiplicity` is the exponent. |
| `distinct_degree_factorization` | count (parts) in `out` | `field`, square-free `f` | `multiplicity` is the factor degree. |
| `equal_degree_factorization` | count (factors) in `out` | `field`, `f`, `d` (degree) | Cantor-Zassenhaus split. |
| `factor` | count (factors) in `out` | `field`, `f` (coefficients) | Complete factorization into monic irreducibles. |
| `hamming_encode` | codeword (bits) | `r` (parity bits, 2 to 6), `message` (bits) | `[2^r - 1, 2^r - 1 - r, 3]` code. |
| `hamming_syndrome` | syndrome (bit position, 0 is none) | `r`, `word` (bits) | XOR of the positions of the set bits. |
| `hamming_decode` | `BinaryDecoded` (codeword and message bits, error count) | `r`, `word` (bits) | Corrects one bit. |
| `extended_hamming_encode` | codeword (bits) | `r`, `message` (bits) | `[2^r, 2^r - 1 - r, 4]` code. |
| `extended_hamming_decode` | `BinaryDecoded` (bits, error count) | `r`, `word` (bits) | Corrects one error, detects two. |
| `rm_dimension` | dimension `k` (message bits) | `r` (order), `m` (1 to 6) | Reed-Muller `RM(r, m)`. |
| `rm_generator` | `k` (rows); generator rows in `rows` (bits) | `r`, `m` | Generator matrix. |
| `rm_encode` | codeword (`2^m` bits) | `r`, `m`, `message` (bits) | Evaluation code. |
| `rm_decode` | `BinaryDecoded` (bits, error count) | `r`, `m`, `word` (bits) | Reed's majority-logic decoder. |
| `rs_generator` | length (coefficients); `g(x)` in `out` | `field`, `n`, `k` (symbols), `alpha` (element) | Roots `alpha^1` to `alpha^(n-k)`. |
| `rs_encode` | `()`; `n` symbols in `out` | `field`, `n`, `k`, `alpha`, `message` (`k` symbols) | Systematic; parity in low positions. |
| `rs_syndromes` | `()`; `n - k` elements in `out` | `field`, `n`, `k`, `alpha`, `word` (`n` symbols) | All zero for a codeword. |
| `rs_decode` | changed symbols (count); codeword in `out` | `field`, `n`, `k`, `alpha`, `word` (`n` symbols) | Corrects up to `floor((n - k) / 2)` symbols. |
| `bch_generator` | generator polynomial (bit mask) | `m` (2 to 6), `prim` (bit mask), `t` (errors) | Designed distance `2t + 1`. |
| `bch_dimension` | dimension `k` (message bits) | `m`, `prim`, `t` | Length `n = 2^m - 1`. |
| `bch_encode` | codeword (bits) | `m`, `prim`, `t`, `message` (bits) | Systematic. |
| `bch_syndromes` | `()`; `2t` elements of GF(2^m) in `out` | `m`, `prim`, `t`, `word` (bits) | Elements are `m`-bit masks. |
| `bch_decode` | `BinaryDecoded` (bits, error count) | `m`, `prim`, `t`, `word` (bits) | Corrects up to `t` bits. |
| `weight_distribution` | `()`; codewords per weight in `out` | `field`, `n`, `k`, `generator` (`k x n`, row-major) | Counts messages; `p^k <= 2^24`. |
| `krawtchouk` | `K_j(x)` (`i128`) | `q` (alphabet size), `n`, `j`, `x` | Krawtchouk polynomial value. |
| `macwilliams` | `()`; dual weight counts in `out` | `q`, `n`, `k`, `a` (`n + 1` counts) | MacWilliams identity. |
| `sphere_volume` | words in a Hamming ball (`u128`) | `q`, `n`, `r` (radius, symbols) | `V_q(n, r)`. |
| `singleton_bound` | codewords, upper bound (`u128`) | `q`, `n`, `d` (symbols) | `q^(n - d + 1)`. |
| `hamming_bound` | codewords, upper bound (`u128`) | `q`, `n`, `d` | Sphere-packing bound. |
| `gilbert_varshamov_bound` | codewords, lower bound (`u128`) | `q`, `n`, `d` | A code of this size exists. |
| `plotkin_bound` | codewords, upper bound (`u128`) | `n`, `d` (bits) | Binary only; `NoValue` outside its condition. |
| `griesmer_length` | least length (symbols, `u64`) | `q`, `k` (symbols), `d` | Linear codes. |

### Types and constants at the crate root

`Fp`, `ExtField`, `Factor`, `BinaryDecoded`, `Error`, `MAX_DEGREE` (64), `MAX_LEN` (65
coefficients), `MAX_EXT_DEGREE` (32) and `VERSION`. `Factor::poly` gives the coefficients of one
factor.

### Methods of `Fp` (GF(p), `p < 2^32` prime)

| Method | Returns (unit) | Main inputs (unit) | Note |
|---|---|---|---|
| `Fp::new` | `Fp` | `p` (prime) | Checks that `p` is prime. |
| `modulus` | `p` | none | |
| `reduce` | element | `a` (`u64` integer) | `a mod p`. |
| `add`, `sub`, `mul` | element | `a`, `b` (elements) | Any `u32` is reduced first. |
| `neg` | element | `a` (element) | Additive inverse. |
| `pow` | element | `a` (element), `e` (exponent) | |
| `inv`, `div` | element | `a`, and `b` for `div` | `NoInverse` for zero. |
| `order` | multiplicative order (count) | `a` (nonzero element) | |
| `primitive_root` | element | none | Least primitive root. |

### Methods of `ExtField` (GF(p^m) = GF(p)[x] / (f))

An element is a slice of exactly `m` coefficients. The modulus `f` need not be irreducible; then the
ring is not a field. Use `is_irreducible` to test it.

| Method | Returns (unit) | Main inputs (unit) | Note |
|---|---|---|---|
| `ExtField::new` | `ExtField` | `field`, monic `modulus` (coefficients) | Degree 1 to 32. |
| `degree` | `m` (degree) | none | |
| `add`, `sub`, `mul` | `m` coefficients in `out` | `a`, `b` (elements) | |
| `inv` | `m` coefficients in `out` | `a` | `NoInverse` for zero or a zero divisor. |
| `pow` | `m` coefficients in `out` | `a`, `e` (exponent) | |
| `frobenius` | `m` coefficients in `out` | `a` | `a^p`. |
| `trace`, `norm` | element of GF(p) | `a` | Trace and determinant of multiplication by `a`. |

### Polynomial arithmetic over GF(p) (module `poly`, not at the crate root)

| Function | Returns | Note |
|---|---|---|
| `poly::degree` | degree, or `None` for zero | |
| `poly::add`, `poly::sub`, `poly::scale`, `poly::mul` | length (coefficients) | Sum, difference, scaling, product. |
| `poly::div_rem`, `poly::rem` | lengths (coefficients) | Division with remainder. |
| `poly::monic`, `poly::gcd` | length (coefficients) | Monic form and monic gcd. |
| `poly::derivative` | length (coefficients) | |
| `poly::eval` | element | Value at a point. |
| `poly::mul_mod`, `poly::pow_mod` | length (coefficients) | Arithmetic modulo a polynomial. |

## Handle errors and input rules

Every fallible function returns `Result<_, Error>`. `Error` is `#[non_exhaustive]`, implements
`Display` and `core::error::Error`, and has these cases. Inputs are checked before any computation.

| Error | When |
|---|---|
| `InvalidInput { name, reason }` | A modulus that is not prime, a coefficient not below `p`, a size out of range, a wrong slice length, or a missing property (not square-free, `alpha` of the wrong order, `prim` not primitive). |
| `BufferTooSmall { name, needed }` | An output slice is too short. |
| `NoInverse` | `Fp::inv`, `Fp::div` or `ExtField::inv` of an element without an inverse. |
| `NoValue { reason }` | `plotkin_bound` outside its condition; `first_irreducible` or `first_primitive` if the search finds none. |
| `Overflow { reason }` | An exact value does not fit its integer type (bounds, Krawtchouk, MacWilliams, `order_of_x`, `is_primitive`, `first_primitive`). |
| `DecodingFailure` | `rs_decode`, `bch_decode`, `rm_decode` or `extended_hamming_decode` found no codeword it can accept. |

```rust
use ricemath_finite_fields_codes::{Error, Fp, plotkin_bound};

assert_eq!(Fp::new(13)?.inv(0), Err(Error::NoInverse));
assert!(matches!(Fp::new(12), Err(Error::InvalidInput { .. })));
assert!(matches!(plotkin_bound(10, 2), Err(Error::NoValue { .. })));
```

The crate uses no `f32` and no `f64`. Every value is an exact integer, and there is no tolerance.
For `no_std`, turn off the default feature `std`:
`ricemath-finite-fields-codes = { version = "0.1", default-features = false }`.

## Accuracy and validation

[docs/validation-report.json](docs/validation-report.json) covers 69 functions with 3755 fixture
rows (3359 value rows, 396 error rows) and records 0 failed rows. A test compares by equality.
Rows by route, error rows included: O 227; O,S 1865; O,S,X 546; O,X 1117. O is the definition or
textbook method in Python integers. S is a second method, such as brute-force search or linear
algebra. X is sympy 1.14.0. These fixtures show agreement on these cases, not a proof for all
inputs. Speed is not measured.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathfinitefieldscodes`).
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the C library for C (`capi/`, 60 C functions).
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

Install the JavaScript package from npm:

```sh
npm install @ricemath/finite-fields-codes
```

The repository of this crate also contains a binding over this crate for WebAssembly and JavaScript (`wasm/`, 57 functions).
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (`go/`, package `finitefieldscodes`).
Status: complete, not yet published.
Install: `go get ricemath.com/finite-fields-codes@latest`. Documentation: https://pkg.go.dev/ricemath.com/finite-fields-codes and [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a complete port for Perl (`perl/`, `Math::RiceMath::FiniteFieldsCodes`).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the WebAssembly module for Excel (Office add-in).
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL add-in).
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave.
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The code is written from the mathematical definitions. The specs in `spec/` cite these sources with
`read: none`: no text was read, and no page or section locator is given.

- Lidl, R. and Niederreiter, H., *Finite Fields*.
- von zur Gathen, J. and Gerhard, J., *Modern Computer Algebra*.
- MacWilliams, F. J. and Sloane, N. J. A., *The Theory of Error-Correcting Codes*.
- Hamming, R. W., Error detecting and error correcting codes (1950).
- Reed, I. S., A class of multiple-error-correcting codes and the decoding scheme (1954).
- Reed, I. S. and Solomon, G., Polynomial codes over certain finite fields (1960).
- MacWilliams, F. J., A theorem on the distribution of weights in a systematic code (1963).
- Forney, G. D., On decoding BCH codes (1965).
- Massey, J. L., Shift-register synthesis and BCH decoding (1969).
- Rabin, M. O., Probabilistic algorithms in finite fields (1980).
- Cantor, D. G. and Zassenhaus, H., A new algorithm for factoring polynomials over finite fields (1981).
- sympy 1.14.0 (BSD-3-Clause): route X values of the fixtures; its source was not read.

Licence: `MIT OR Apache-2.0`. See `NOTICE` and `PROVENANCE.md`.
