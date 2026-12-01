# ricemath-finite-fields-codes

Exact finite-field and coding-theory math in Rust: GF(p) for a prime `p < 2^32` and GF(p^m) with any
monic modulus; dense polynomials over GF(p) up to degree 64 with irreducibility and primitivity tests
and complete factoring (square-free, distinct-degree, Cantor-Zassenhaus); binary Hamming, extended
Hamming and Reed-Muller codes; Reed-Solomon codes over GF(p) and binary BCH codes with
bounded-distance decoders; weight distributions, Krawtchouk values and the MacWilliams identity; the
Singleton, Hamming, Gilbert-Varshamov, Plotkin and Griesmer bounds. `no_std`, no allocation (caller
slices), no unsafe code, no float and no dependency.

## Status: started, nothing published

The repository is seeded: the shared API, `field` and `poly`, the exact fixtures of every planned
function and the gate. The SkyBuild factory writes the other functions row by row (`PLAN.md`). Nothing is
on crates.io; the crate has `publish = false`.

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

The release row fills this table (function, what it gives, stated range, fixture rows).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
