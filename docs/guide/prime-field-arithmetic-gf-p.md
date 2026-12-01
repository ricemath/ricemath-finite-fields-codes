# Prime field arithmetic GF(p): inverse, power, order, primitive root, prime test

Use `Fp` for modular arithmetic mod a prime `p < 2^32`: add, multiply, power, inverse (division), multiplicative order, least primitive root (primitive element). `is_prime` is a deterministic prime test for `u32`. All results are exact integers.

## Compute a modular inverse and the order of an element

Example, in GF(7). This block runs as the test `guide_prime_field_inverse_and_order` in `tests/doc_examples.rs`.

```rust
use ricemath_finite_fields_codes::{Error, Fp};

fn main() -> Result<(), Error> {
    let gf7 = Fp::new(7)?;
    let inverse = gf7.inv(3)?;
    assert_eq!(gf7.mul(3, inverse), 1); // 3 * 5 = 15 = 1 mod 7
    assert_eq!(gf7.order(3)?, 6);
    assert_eq!(gf7.primitive_root(), 3);
    assert_eq!(gf7.pow(3, 6), 1);
    println!("inverse of 3 mod 7 = {inverse}");
    Ok(())
}
```

## Test whether a u32 is prime

```rust
use ricemath_finite_fields_codes::{Error, Fp, is_prime};

fn main() -> Result<(), Error> {
    assert!(is_prime(4_294_967_291)); // the largest prime below 2^32
    assert!(!is_prime(4_294_967_295));
    assert!(Fp::new(15).is_err());
    Ok(())
}
```

This block runs as `guide_prime_field_prime_test_and_errors`. The method is a strong probable-prime test to the bases 2, 7 and 61 (`spec/field.yaml`).

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `p` (`Fp::new`) | none (integer modulus) | prime, below 2^32 | `Error::InvalidInput` (name `p`) |
| `a`, `b` (elements) | residue | any `u32`; reduced mod `p` first | no error |
| `e` (`pow`) | exponent | any `u64` | no error |
| `a` in `inv`, `div` divisor | residue | not 0 mod `p` | `Error::NoInverse` |
| `a` in `order` | residue | not 0 | `Error::InvalidInput` (name `a`) |

## Errors and how to handle them

- `Fp::new` returns `InvalidInput` when `p` is not prime. Call `is_prime(p)` first if you need to branch.
- `inv` and `div` return `NoInverse` for zero. Match on it and treat it as division by zero.
- `order(0)` returns `InvalidInput`. Zero has no multiplicative order.
- `add`, `sub`, `neg`, `mul`, `pow` and `primitive_root` cannot fail.

## Accuracy

There is no tolerance: every function is exact. `docs/validation-report.json` lists 0 failed rows for every `field::` function. For example `field::inv` has 34 value rows and 20 error rows, `field::order` 34 value rows and 20 error rows, `field::is_prime` 14 rows, `field::primitive_root` 9 rows. Routes: exact Python integers, Python built-ins and sympy (see `spec/field.yaml`).

## Pitfalls

- Elements are `u32`, not `i32`. Do not pass a negative number cast to `u32`; use `neg` or `sub`.
- An element above `p` is reduced mod `p`, so `add(9, 5)` in GF(7) is 0, not an error.
- `Fp` needs a prime `p`. A composite such as 15 is rejected, not treated as a ring.
- `order` runs in terms of the factors of `p - 1`; the result is a `u64`.

## Related

- [Extension field GF(p^m) arithmetic](extension-field-arithmetic-gf-p-m.md)
- [Irreducible and primitive polynomials](irreducible-and-primitive-polynomials.md)
- [Polynomial factoring over GF(p)](polynomial-factoring-over-gf-p.md)
- [Reed-Solomon encode and decode](reed-solomon-encode-and-decode.md)
