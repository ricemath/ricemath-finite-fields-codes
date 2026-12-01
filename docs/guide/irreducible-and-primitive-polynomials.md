# Irreducible and primitive polynomials over GF(p): Rabin's test, order of x

Use `is_irreducible` to test whether a polynomial over GF(p) is irreducible (Rabin's test). Use `is_primitive` and `order_of_x` for primitive polynomials, and `first_irreducible` or `first_primitive` to get the first such polynomial of a degree. Results are exact.

## Test a polynomial and find the first one of a degree

Polynomials are coefficient slices, lowest degree first. This block runs as `guide_irreducible_test_and_first_polynomial` in `tests/doc_examples.rs`.

```rust
use ricemath_finite_fields_codes::{
    Error, Fp, first_irreducible, first_primitive, is_irreducible, is_primitive, order_of_x,
};

fn main() -> Result<(), Error> {
    let gf2 = Fp::new(2)?;
    assert!(is_irreducible(gf2, &[1, 1, 0, 1])?); // x^3 + x + 1
    assert!(!is_irreducible(gf2, &[1, 0, 1])?); // x^2 + 1 = (x + 1)^2
    assert_eq!(order_of_x(gf2, &[1, 1, 0, 1])?, 7);
    assert!(is_primitive(gf2, &[1, 1, 0, 1])?);
    let mut out = [0; 4];
    let len = first_irreducible(gf2, 3, &mut out)?; // returns m + 1
    println!("first irreducible of degree 3: {:?}", out.get(..len));
    let mut prim = [0; 5];
    let len = first_primitive(gf2, 4, &mut prim)?;
    println!("first primitive of degree 4: {:?}", prim.get(..len));
    Ok(())
}
```

The search order is by height, then by the integer of the lower coefficients (`spec/irreducible.yaml`).

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `f` | coefficients, lowest first | degree 1 to 64 (`MAX_DEGREE`), each below `p`; need not be monic | `InvalidInput` (name `f`) |
| `m` | degree | 1 to 64 | `InvalidInput` (name `m`) |
| `out` | coefficients | at least `m + 1` entries | `BufferTooSmall` (name `out`) |

## Errors and how to handle them

This block runs as `guide_irreducible_errors`.

```rust
use ricemath_finite_fields_codes::{Error, Fp, first_irreducible, order_of_x};

fn main() -> Result<(), Error> {
    let gf2 = Fp::new(2)?;
    assert!(matches!(order_of_x(gf2, &[1, 0, 1]), Err(Error::InvalidInput { .. })));
    let mut small = [0; 2];
    assert!(matches!(
        first_irreducible(gf2, 3, &mut small),
        Err(Error::BufferTooSmall { .. })
    ));
    Ok(())
}
```

- `order_of_x` needs an irreducible `f` with `f(0)` not 0; otherwise it returns `InvalidInput` (name `f`). Run `is_irreducible` first.
- `order_of_x` and the primitive functions return `Overflow` when `p^m - 1` does not fit in a `u64`.
- On `BufferTooSmall`, pass an `out` of `m + 1` entries.

## Accuracy

Exact; no tolerance. `docs/validation-report.json` has 0 failed rows for `irreducible::`: `is_irreducible` 66 value rows, `is_primitive` 66, `order_of_x` 24 value and 46 error rows, `first_irreducible` 17, `first_primitive` 16. Routes include sympy (`spec/irreducible.yaml`).

## Pitfalls

- The returned length is `m + 1`, the coefficient count, not the degree.
- Degree above 64 is rejected, even when `p^m - 1` would fit.
- `order_of_x` on a reducible polynomial is an error, not a value.

## Related

- [Extension field GF(p^m) arithmetic](extension-field-arithmetic-gf-p-m.md)
- [Polynomial factoring over GF(p)](polynomial-factoring-over-gf-p.md)
- [Prime field arithmetic GF(p)](prime-field-arithmetic-gf-p.md)
