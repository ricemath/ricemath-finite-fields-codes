# Function tables of the Rust crate

This page holds the tables that were in the README of `ricemath-finite-fields-codes`: the stated range of each function with its test counts, and the short index of all functions. The README has one section for each function.

## Function validation and ranges

The counts and fixture routes come from [the validation report](validation-report.json).
The ranges and methods come from `spec/*.yaml`. Names are the fixture identifiers: `field` methods
belong to `Fp`, and `ext` methods belong to `ExtField`. The routes are: O = definitions, S =
independent search or formula, X = sympy values, D = data files of the module tests. Each module also has property tests (route P).
The table lists only routes with nonzero row counts, error rows included. Every comparison is exact.

| Function | What it gives | Stated range | Value rows | Error rows | Fixture routes |
|---|---|---|---:|---:|---|
| `bch::bch_dimension` | Binary BCH dimension | [m in 2..=6 (else InvalidInput m); prim of degree m and primitive (InvalidInput prim); t >= 1 and deg g < n (InvalidInput t); message below 2^k; word below 2^n](../spec/bch.yaml) | 19 | 7 | O; O,S |
| `bch::bch_encode` | Systematic binary BCH codeword | [m in 2..=6 (else InvalidInput m); prim of degree m and primitive (InvalidInput prim); t >= 1 and deg g < n (InvalidInput t); message below 2^k; word below 2^n](../spec/bch.yaml) | 57 | 1 | O; O,S |
| `bch::bch_generator` | Binary BCH generator polynomial | [m in 2..=6 (else InvalidInput m); prim of degree m and primitive (InvalidInput prim); t >= 1 and deg g < n (InvalidInput t); message below 2^k; word below 2^n](../spec/bch.yaml) | 19 | 7 | O; O,S |
| `bch::bch_syndromes` | Binary BCH syndromes | [m in 2..=6 (else InvalidInput m); prim of degree m and primitive (InvalidInput prim); t >= 1 and deg g < n (InvalidInput t); message below 2^k; word below 2^n](../spec/bch.yaml) | 213 | 1 | O; O,S |
| `bch_decode::bch_decode` | Bounded-distance binary BCH correction | [Binary; m in 2..=6; primitive prim of degree m, t >= 1, deg g < 2^m - 1; as bch_syndromes; no codeword within t: DecodingFailure](../spec/bch_decode.yaml) | 179 | 35 | O; O,S |
| `bounds::gilbert_varshamov_bound` | Gilbert-Varshamov lower bound | [q >= 2, n >= 1, d in 1..=n; u128 overflow checked](../spec/bounds.yaml) | 30 | 18 | O; O,S |
| `bounds::griesmer_length` | Griesmer minimum length | [q >= 2, k >= 1, d >= 1 (u64); u64 overflow checked](../spec/bounds.yaml) | 7 | 4 | O; O,S |
| `bounds::hamming_bound` | Hamming upper bound | [q >= 2, n >= 1, d in 1..=n; u128 overflow checked](../spec/bounds.yaml) | 30 | 18 | O; O,S |
| `bounds::plotkin_bound` | Binary Plotkin upper bound | [Binary; n >= 1, d in 1..=n; NoValue outside the stated Plotkin cases](../spec/bounds.yaml) | 14 | 5 | O; O,S |
| `bounds::singleton_bound` | Singleton upper bound | [q >= 2, n >= 1, d in 1..=n; u128 overflow checked](../spec/bounds.yaml) | 36 | 12 | O; O,S |
| `bounds::sphere_volume` | Hamming sphere volume | [q >= 2, 0 <= r <= n (n = 0 allowed); u128 overflow checked](../spec/bounds.yaml) | 6 | 4 | O; O,S |
| `ext::add` | Sum | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p](../spec/ext.yaml) | 49 | 1 | O; O,S |
| `ext::frobenius` | Frobenius image | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p](../spec/ext.yaml) | 49 | 0 | O,X |
| `ext::inv` | Multiplicative inverse | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p; zero divisors give NoInverse](../spec/ext.yaml) | 37 | 12 | O,X |
| `ext::mul` | Product | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p](../spec/ext.yaml) | 49 | 1 | O; O,X |
| `ext::new` | Checked field constructor | [Monic modulus degree 1..=32, coefficients below p](../spec/ext.yaml) | 8 | 5 | O; O,X |
| `ext::norm` | Norm to GF(p) | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p](../spec/ext.yaml) | 49 | 0 | O,S; O,S,X; O,X |
| `ext::pow` | Power | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p](../spec/ext.yaml) | 196 | 0 | O,X |
| `ext::sub` | Difference | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p](../spec/ext.yaml) | 49 | 0 | O,S |
| `ext::trace` | Trace to GF(p) | [Monic modulus degree 1..=32, coefficients below p; elements exactly m coefficients below p](../spec/ext.yaml) | 49 | 0 | O,S; O,S,X |
| `factor::equal_degree_factorization` | Equal-degree irreducible factors | [f not zero, degree at most MAX_DEGREE, coefficients below p (else InvalidInput f); equal-degree: deg f >= 1, d &#124; deg f (InvalidInput d), f a product of distinct irreducibles of degree d (InvalidInput f)](../spec/factor.yaml) | 8 | 5 | O; O,S,X; O,X |
| `factor::factor` | Complete monic irreducible factorization | [f not zero, degree at most MAX_DEGREE, coefficients below p (else InvalidInput f); equal-degree: deg f >= 1, d &#124; deg f (InvalidInput d), f a product of distinct irreducibles of degree d (InvalidInput f)](../spec/factor.yaml) | 29 | 2 | O; O,S,X; O,X |
| `field::add` | Sum | [Prime p < 2^32; element arguments any u32, reduced mod p](../spec/field.yaml) | 63 | 0 | O,S |
| `field::div` | Quotient | [Prime p < 2^32; element arguments any u32, reduced mod p; inverse/divisor must be nonzero mod p](../spec/field.yaml) | 51 | 12 | O,S |
| `field::inv` | Multiplicative inverse | [Prime p < 2^32; element arguments any u32, reduced mod p; inverse/divisor must be nonzero mod p](../spec/field.yaml) | 34 | 20 | O,S,X |
| `field::is_prime` | Deterministic primality test | [Any u32 n, including composites and 0](../spec/field.yaml) | 14 | 0 | O,S,X |
| `field::mul` | Product | [Prime p < 2^32; element arguments any u32, reduced mod p](../spec/field.yaml) | 63 | 0 | O,S |
| `field::neg` | Additive inverse | [Prime p < 2^32; element arguments any u32, reduced mod p](../spec/field.yaml) | 54 | 0 | O,S |
| `field::new` | Checked field constructor | [Any u32 p; accepts exactly primes](../spec/field.yaml) | 5 | 9 | O,S,X |
| `field::order` | Multiplicative order | [Prime p < 2^32; element arguments any u32, reduced mod p; a must be nonzero mod p](../spec/field.yaml) | 34 | 20 | O,S,X; O,X |
| `field::pow` | Power | [Prime p < 2^32; element arguments any u32, reduced mod p; exponent any u64](../spec/field.yaml) | 54 | 0 | O,S |
| `field::primitive_root` | Least primitive root | [Prime p < 2^32; element arguments any u32, reduced mod p](../spec/field.yaml) | 9 | 0 | O,S,X; O,X |
| `field::sub` | Difference | [Prime p < 2^32; element arguments any u32, reduced mod p](../spec/field.yaml) | 63 | 0 | O,S |
| `hamming::extended_hamming_decode` | Extended Hamming correction and double-error detection | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](../spec/hamming.yaml) | 40 | 23 | O; O,S |
| `hamming::extended_hamming_encode` | Extended Hamming codeword | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](../spec/hamming.yaml) | 20 | 3 | O; O,S |
| `hamming::hamming_decode` | Corrected Hamming word and message | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](../spec/hamming.yaml) | 60 | 3 | O; O,S |
| `hamming::hamming_encode` | Hamming codeword | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](../spec/hamming.yaml) | 20 | 3 | O; O,S |
| `hamming::hamming_syndrome` | Hamming syndrome | [Binary; r in 2..=6 (else InvalidInput r); message below 2^k (InvalidInput message); word below 2^n (InvalidInput word); a double error of the extended code: DecodingFailure](../spec/hamming.yaml) | 60 | 3 | O; O,S |
| `irreducible::first_irreducible` | First irreducible in the stated search order | [Requested degree m in 1..=64; caller output of at least m+1 entries](../spec/irreducible.yaml) | 17 | 2 | O; O,S,X; O,X |
| `irreducible::first_primitive` | First primitive in the stated search order | [Requested degree m in 1..=64; caller output of at least m+1 entries; p^degree - 1 must fit u64](../spec/irreducible.yaml) | 16 | 3 | O; O,S; O,S,X; O,X |
| `irreducible::is_irreducible` | Rabin irreducibility test | [Polynomial degree 1..=64, coefficients below p](../spec/irreducible.yaml) | 66 | 4 | O; O,S,X; O,X |
| `irreducible::is_primitive` | Primitive polynomial test | [Polynomial degree 1..=64, coefficients below p; p^degree - 1 must fit u64](../spec/irreducible.yaml) | 66 | 4 | O; O,S,X; O,X |
| `irreducible::order_of_x` | Order of x modulo a polynomial | [Polynomial degree 1..=64, coefficients below p; irreducible with nonzero constant coefficient; p^degree - 1 must fit u64](../spec/irreducible.yaml) | 24 | 46 | O; O,S,X; O,X |
| `ntt::convolve_cyclic_mod` | Cyclic convolution modulo p | [n a power of two that divides p - 1 (else InvalidInput); root of order exactly n; elements below p](../spec/ntt.yaml) | 68 | 4 | D |
| `ntt::convolve_mod` | Convolution modulo p | [n a power of two that divides p - 1 (else InvalidInput); root of order exactly n; elements below p](../spec/ntt.yaml) | 24 | 6 | D |
| `ntt::intt` | Inverse number-theoretic transform | [n a power of two that divides p - 1 (else InvalidInput); root of order exactly n; elements below p](../spec/ntt.yaml) | 85 | 5 | D |
| `ntt::ntt` | Number-theoretic transform | [n a power of two that divides p - 1 (else InvalidInput); root of order exactly n; elements below p](../spec/ntt.yaml) | 85 | 8 | D |
| `ntt::ntt_root` | Root of unity of order n | [n a power of two that divides p - 1 (else InvalidInput); root of order exactly n; elements below p](../spec/ntt.yaml) | 17 | 4 | D |
| `poly::add` | Sum | [Coefficients below p, input degree <= 64; caller output buffers](../spec/poly.yaml) | 50 | 2 | O; O,X |
| `poly::degree` | Polynomial degree | [Any coefficient slice; trailing zeros ignored; zero polynomial gives None](../spec/poly.yaml) | 6 | 0 | O,S |
| `poly::derivative` | Formal derivative | [Coefficients below p, input degree <= 64; caller output buffers](../spec/poly.yaml) | 50 | 0 | O,X |
| `poly::div_rem` | Quotient and remainder | [Coefficients below p, input degree <= 64; caller output buffers; divisor nonzero](../spec/poly.yaml) | 50 | 1 | O; O,X |
| `poly::eval` | Polynomial value | [Coefficients below p, input degree <= 64; caller output buffers](../spec/poly.yaml) | 50 | 1 | O; O,S,X |
| `poly::gcd` | Monic greatest common divisor | [Coefficients below p, input degree <= 64; caller output buffers](../spec/poly.yaml) | 50 | 2 | O; O,X |
| `poly::monic` | Monic normalization | [Coefficients below p, input degree <= 64; caller output buffers](../spec/poly.yaml) | 44 | 1 | O; O,X |
| `poly::mul` | Product | [Coefficients below p, input degree <= 64; caller output buffers](../spec/poly.yaml) | 50 | 2 | O; O,S,X |
| `poly::mul_mod` | Product modulo a polynomial | [Coefficients below p, input degree <= 64; caller output buffers; modulus nonzero](../spec/poly.yaml) | 50 | 1 | O; O,X |
| `poly::pow_mod` | Power modulo a polynomial | [Coefficients below p, input degree <= 64; caller output buffers; modulus nonzero](../spec/poly.yaml) | 250 | 2 | O; O,X |
| `poly::rem` | Remainder | [Coefficients below p, input degree <= 64; caller output buffers; divisor nonzero](../spec/poly.yaml) | 50 | 1 | O; O,X |
| `poly::scale` | Scalar product | [Coefficients below p, input degree <= 64; caller output buffers](../spec/poly.yaml) | 50 | 0 | O,X |
| `poly::sub` | Difference | [Coefficients below p, input degree <= 64; caller output buffers](../spec/poly.yaml) | 50 | 2 | O; O,X |
| `reed_muller::rm_decode` | Majority-logic decoded word and message | [m in 1..=6 (else InvalidInput m), r in 0..=m (InvalidInput r); message below 2^k; word below 2^(2^m); a tie of the votes: DecodingFailure](../spec/reed_muller.yaml) | 136 | 1 | O; O,S |
| `reed_muller::rm_dimension` | Reed-Muller dimension | [m in 1..=6 (else InvalidInput m), r in 0..=m (InvalidInput r); message below 2^k; word below 2^(2^m); a tie of the votes: DecodingFailure](../spec/reed_muller.yaml) | 15 | 3 | O; O,S |
| `reed_muller::rm_encode` | Reed-Muller codeword | [m in 1..=6 (else InvalidInput m), r in 0..=m (InvalidInput r); message below 2^k; word below 2^(2^m); a tie of the votes: DecodingFailure](../spec/reed_muller.yaml) | 60 | 4 | O; O,S |
| `reed_muller::rm_generator` | Reed-Muller generator rows | [m in 1..=6 (else InvalidInput m), r in 0..=m (InvalidInput r); message below 2^k; word below 2^(2^m); a tie of the votes: DecodingFailure](../spec/reed_muller.yaml) | 15 | 0 | O,S |
| `reed_solomon::rs_encode` | Systematic Reed-Solomon codeword | [Prime field; n divides p - 1; n in 2..=64, k in 1..n, alpha of order exactly n (else InvalidInput n, k or alpha); message k and word n entries below p](../spec/reed_solomon.yaml) | 27 | 1 | O; O,S |
| `reed_solomon::rs_generator` | Reed-Solomon generator polynomial | [Prime field; n divides p - 1; n in 2..=64, k in 1..n, alpha of order exactly n (else InvalidInput n, k or alpha); message k and word n entries below p](../spec/reed_solomon.yaml) | 9 | 7 | O; O,S |
| `reed_solomon::rs_syndromes` | Reed-Solomon syndromes | [Prime field; n divides p - 1; n in 2..=64, k in 1..n, alpha of order exactly n (else InvalidInput n, k or alpha); message k and word n entries below p](../spec/reed_solomon.yaml) | 123 | 1 | O; O,S |
| `rs_decode::rs_decode` | Bounded-distance Reed-Solomon correction | [Prime field; n divides p - 1; n in 2..=64, k in 1..n, alpha of order n; as rs_syndromes; no codeword within floor((n - k)/2): DecodingFailure](../spec/rs_decode.yaml) | 80 | 44 | O; O,S |
| `rs_gf2m::rs2m_decode` | Reed-Solomon decoding over GF(2^m) | [2 <= m <= 16; n < 2^m; k < n; erasure positions distinct and below n; the byte forms need m = 8; no codeword within reach: DecodingFailure](../spec/rs_gf2m.yaml) | 781 | 491 | D |
| `rs_gf2m::rs2m_decode_bytes` | Byte-form Reed-Solomon decoding | [2 <= m <= 16; n < 2^m; k < n; erasure positions distinct and below n; the byte forms need m = 8; no codeword within reach: DecodingFailure](../spec/rs_gf2m.yaml) | 210 | 0 | D |
| `rs_gf2m::rs2m_encode` | Systematic Reed-Solomon codeword over GF(2^m) | [2 <= m <= 16; n < 2^m; k < n; erasure positions distinct and below n; the byte forms need m = 8; no codeword within reach: DecodingFailure](../spec/rs_gf2m.yaml) | 42 | 0 | D |
| `rs_gf2m::rs2m_encode_bytes` | Byte-form Reed-Solomon codeword | [2 <= m <= 16; n < 2^m; k < n; erasure positions distinct and below n; the byte forms need m = 8; no codeword within reach: DecodingFailure](../spec/rs_gf2m.yaml) | 15 | 0 | D |
| `rs_gf2m::rs2m_generator` | Reed-Solomon generator over GF(2^m) | [2 <= m <= 16; n < 2^m; k < n; erasure positions distinct and below n; the byte forms need m = 8; no codeword within reach: DecodingFailure](../spec/rs_gf2m.yaml) | 18 | 0 | D |
| `rs_gf2m::rs2m_syndromes` | Reed-Solomon syndromes over GF(2^m) | [2 <= m <= 16; n < 2^m; k < n; erasure positions distinct and below n; the byte forms need m = 8; no codeword within reach: DecodingFailure](../spec/rs_gf2m.yaml) | 42 | 0 | D |
| `rs_gf2m::rs2m_syndromes_bytes` | Byte-form Reed-Solomon syndromes | [2 <= m <= 16; n < 2^m; k < n; erasure positions distinct and below n; the byte forms need m = 8; no codeword within reach: DecodingFailure](../spec/rs_gf2m.yaml) | 15 | 0 | D |
| `sqfree::distinct_degree_factorization` | Factors grouped by irreducible degree | [f not zero, degree at most MAX_DEGREE, coefficients below p (else InvalidInput f); distinct-degree: f square-free (InvalidInput f); a short out: BufferTooSmall](../spec/sqfree.yaml) | 29 | 3 | O; O,S,X; O,X |
| `sqfree::squarefree_factorization` | Square-free factors and multiplicities | [f not zero, degree at most MAX_DEGREE, coefficients below p (else InvalidInput f); distinct-degree: f square-free (InvalidInput f); a short out: BufferTooSmall](../spec/sqfree.yaml) | 29 | 2 | O; O,S,X; O,X |
| `weights::krawtchouk` | Krawtchouk polynomial value | [q >= 2; j, x <= n <= 64; i128 overflow checked](../spec/weights.yaml) | 6 | 8 | O; O,S |
| `weights::macwilliams` | Dual weight distribution | [q >= 2, n <= 64; a has n+1 entries and is a linear-code distribution of size q^k; overflow checked](../spec/weights.yaml) | 7 | 7 | O; O,S; O,S,X |
| `weights::weight_distribution` | Enumerated linear-code weight distribution | [n in 1..=64, k in 1..=n, p^k <= 2^24; k*n generator entries below p](../spec/weights.yaml) | 8 | 7 | O; O,S |

Total: 81 fixture functions, 4761 value rows and 914 error rows; no failed rows.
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
