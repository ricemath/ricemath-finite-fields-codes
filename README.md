# ricemath-finite-fields-codes: finite fields and error-correcting codes in Rust

Exact finite field (Galois field, GF(p) and GF(p^m)) arithmetic, polynomial factoring over GF(p)
(Rabin, Cantor-Zassenhaus) and error-correcting codes (Hamming, Reed-Muller, Reed-Solomon, binary
BCH) for engineers and scientists who need integer results with no floating point.

The crate is `no_std`, allocates nothing, has no unsafe code and has no dependency. The version is
0.0.0 and it is not published on crates.io (`publish = false`).

## What you can compute

- [Prime field GF(p) arithmetic](docs/guide/prime-field-arithmetic-gf-p.md): inverse, power, multiplicative order, primitive root, prime test (`p < 2^32`).
- [Extension field GF(p^m) arithmetic](docs/guide/extension-field-arithmetic-gf-p-m.md): product, inverse, Frobenius, trace, norm (degree 1 to 32).
- [Irreducible and primitive polynomials](docs/guide/irreducible-and-primitive-polynomials.md): Rabin's test, order of `x`, first polynomial of a degree.
- [Polynomial factoring over GF(p)](docs/guide/polynomial-factoring-over-gf-p.md): square-free, distinct-degree and Cantor-Zassenhaus factorization (degree up to 64).
- [Hamming and Reed-Muller codes](docs/guide/hamming-and-reed-muller-codes.md): encode and correct binary words, SECDED with the extended Hamming code.
- [Reed-Solomon encode and decode](docs/guide/reed-solomon-encode-and-decode.md): codes over GF(p) with Berlekamp-Massey, Chien search and Forney's formula.
- [BCH encode and decode](docs/guide/bch-encode-and-decode.md): binary primitive narrow-sense BCH codes, length up to 63.
- [Weight distribution and MacWilliams identity](docs/guide/weight-distribution-and-macwilliams-identity.md): codeword weight counts, dual code, Krawtchouk polynomials.
- [Bounds on code size](docs/guide/code-size-bounds.md): Singleton, Hamming (sphere packing), Gilbert-Varshamov, Plotkin, Griesmer.

## Install and correct errors with Reed-Solomon

The crate is not on crates.io. Use a local copy of this repository:

```toml
[dependencies]
ricemath-finite-fields-codes = { path = "../ricemath-finite-fields-codes-rust" }
```

Encode two symbols over GF(7), damage two symbols and correct them:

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

The crate uses no `f32` and no `f64`: every value is an exact integer and there is no tolerance. For
`no_std`, turn off the default feature `std`:
`ricemath-finite-fields-codes = { path = "...", default-features = false }`.

## Accuracy and validation

[docs/validation-report.json](docs/validation-report.json) covers 69 functions with 3755 fixture
rows (3359 value rows, 396 error rows) and records 0 failed rows. A test compares by equality.
Rows by route, error rows included: O 227; O,S 1865; O,S,X 546; O,X 1117. O is the definition or
textbook method in Python integers. S is a second method, such as brute-force search or linear
algebra. X is sympy 1.14.0. These fixtures show agreement on these cases, not a proof for all
inputs. Speed is not measured.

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
