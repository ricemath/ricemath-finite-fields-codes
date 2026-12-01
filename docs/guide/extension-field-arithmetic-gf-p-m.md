# Extension field arithmetic GF(p^m): product, inverse, Frobenius, trace, norm

Use `ExtField` to compute in the finite field GF(p^m) = GF(p)[x] / (f), for a monic modulus polynomial `f` of degree `m` from 1 to 32 (`MAX_EXT_DEGREE`). It gives sum, difference, product, inverse, power, Frobenius map, trace and norm. All results are exact.

## Multiply and invert in GF(2^3)

An element is a slice of exactly `m` coefficients, lowest degree first, each below `p`. This block runs as `guide_extension_field_multiply_and_invert` in `tests/doc_examples.rs`.

```rust
use ricemath_finite_fields_codes::{Error, ExtField, Fp};

fn main() -> Result<(), Error> {
    // GF(2^3) = GF(2)[x] / (x^3 + x + 1)
    let gf8 = ExtField::new(Fp::new(2)?, &[1, 1, 0, 1])?;
    let (mut product, mut inverse, mut check) = ([0; 3], [0; 3], [0; 3]);
    gf8.mul(&[0, 1, 0], &[0, 0, 1], &mut product)?; // x * x^2 = x + 1
    assert_eq!(product, [1, 1, 0]);
    gf8.inv(&[0, 1, 0], &mut inverse)?;
    gf8.mul(&[0, 1, 0], &inverse, &mut check)?;
    assert_eq!(check, [1, 0, 0]);
    println!("x * x^2 = {product:?}");
    Ok(())
}
```

## Compute the Frobenius map, trace and norm

This block runs as `guide_extension_field_trace_norm_errors`.

```rust
use ricemath_finite_fields_codes::{Error, ExtField, Fp};

fn main() -> Result<(), Error> {
    let gf8 = ExtField::new(Fp::new(2)?, &[1, 1, 0, 1])?;
    let (mut frob, mut again) = ([0; 3], [0; 3]);
    gf8.frobenius(&[0, 1, 0], &mut frob)?; // x -> x^p
    gf8.pow(&[0, 1, 0], 2, &mut again)?;
    assert_eq!(frob, again);
    println!("trace of x = {}", gf8.trace(&[0, 1, 0])?);
    println!("norm of 1 = {}", gf8.norm(&[1, 0, 0])?);
    let mut out = [0; 3];
    assert_eq!(gf8.inv(&[0, 0, 0], &mut out), Err(Error::NoInverse));
    Ok(())
}
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `modulus` | coefficients, lowest first | monic, degree 1 to 32, each coefficient below `p` | `InvalidInput` (name `modulus`) |
| `a`, `b` | coefficients | exactly `m` entries, each below `p` | `InvalidInput` (name `a` or `b`) |
| `out` | coefficients | at least `m` entries | `BufferTooSmall` (name `out`) |
| `e` (`pow`) | exponent | any `u64` | no error |

## Errors and how to handle them

- `InvalidInput`: read the `name` field to see which argument failed. Inputs are checked in argument order.
- `BufferTooSmall`: grow `out`; the error says how many entries are needed.
- `NoInverse`: `inv` of zero, or of a zero divisor when the modulus is not irreducible. Test the modulus with `is_irreducible` first.

## Accuracy

Results are exact integers with no tolerance. `docs/validation-report.json` shows 0 failed rows for every `ext::` function: for example `ext::mul` 49 value rows, `ext::pow` 196, `ext::inv` 37 value and 12 error rows, `ext::trace` and `ext::norm` 49 each. The check routes are exact Python integers, and sympy for several of them (`spec/ext.yaml`).

## Pitfalls

- The modulus is not required to be irreducible. A reducible modulus gives a ring, not a field.
- An element with fewer or more than `m` coefficients is an error. Pad with zeros.
- `out` receives `m` coefficients, zeros included; entries after `m` are set to zero.
- Trace and norm return an element of GF(p) as a `u32`.

## Related

- [Prime field arithmetic GF(p)](prime-field-arithmetic-gf-p.md)
- [Irreducible and primitive polynomials](irreducible-and-primitive-polynomials.md)
- [Polynomial factoring over GF(p)](polynomial-factoring-over-gf-p.md)
