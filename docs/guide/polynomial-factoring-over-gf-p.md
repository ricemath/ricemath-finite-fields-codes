# Polynomial factoring over GF(p): square-free, distinct-degree, Cantor-Zassenhaus

Use `factor` to split a polynomial over GF(p) into monic irreducible factors with multiplicities. It chains the square-free, distinct-degree and equal-degree (Cantor-Zassenhaus) stages. `equal_degree_factorization` runs the last stage alone. Results are exact.

## Factor x^2 + 6 over GF(7)

Polynomials are coefficient slices, lowest degree first. This block runs as `guide_factor_polynomial_over_gf_p` in `tests/doc_examples.rs`.

```rust
use ricemath_finite_fields_codes::{Error, Factor, Fp, factor};

fn main() -> Result<(), Error> {
    let gf7 = Fp::new(7)?;
    let mut out = [Factor::EMPTY; 4];
    // x^2 + 6 = x^2 - 1 = (x + 1)(x + 6) over GF(7)
    let count = factor(gf7, &[6, 0, 1], &mut out)?;
    assert_eq!(count, 2);
    assert_eq!(out[0].poly(), &[1, 1]);
    assert_eq!(out[1].poly(), &[6, 1]);
    // (x + 1)^2 has one factor with multiplicity 2
    let count = factor(gf7, &[1, 2, 1], &mut out)?;
    assert_eq!((count, out[0].multiplicity), (1, 2));
    println!("{count} distinct factor");
    Ok(())
}
```

The result is `f = lead(f) * product of g^multiplicity`. Factors are sorted by degree, then by the integer of the lower coefficients. A constant `f` has no factor. Unused entries of `out` are `Factor::EMPTY`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `f` | coefficients, lowest first | not zero, degree at most 64 (`MAX_DEGREE`), each below `p` | `InvalidInput` (name `f`) |
| `d` (equal-degree) | degree | divides `deg f`, 1 to `deg f` | `InvalidInput` (name `d`) |
| `out` | `Factor` entries | long enough for the factor count | `BufferTooSmall` (name `out`) |

`equal_degree_factorization` also needs `f` square-free with every irreducible factor of degree `d`; otherwise `InvalidInput` (name `f`).

## Errors and how to handle them

This block runs as `guide_factor_equal_degree_and_errors`.

```rust
use ricemath_finite_fields_codes::{Error, Factor, Fp, equal_degree_factorization, factor};

fn main() -> Result<(), Error> {
    let gf7 = Fp::new(7)?;
    let mut out = [Factor::EMPTY; 4];
    let count = equal_degree_factorization(gf7, &[6, 0, 1], 1, &mut out)?;
    assert_eq!(count, 2);
    assert!(matches!(factor(gf7, &[0], &mut out), Err(Error::InvalidInput { .. })));
    let mut none: [Factor; 0] = [];
    assert!(matches!(
        factor(gf7, &[6, 0, 1], &mut none),
        Err(Error::BufferTooSmall { .. })
    ));
    Ok(())
}
```

- `InvalidInput`: the zero polynomial, a coefficient not below `p`, or a degree above 64.
- `BufferTooSmall`: give `out` more entries; the error holds the count needed. A degree-`n` polynomial has at most `n` factors.

## Accuracy

Exact; no tolerance. `docs/validation-report.json` has 0 failed rows: `factor::factor` 29 value rows and 2 error rows, `factor::equal_degree_factorization` 8 value rows and 5 error rows. Routes include sympy (`spec/factor.yaml`).

## Pitfalls

- `Factor::len` is the coefficient count (degree plus 1). Use `poly()` instead of `coeffs`, which is padded with zeros.
- In the result of `distinct_degree_factorization`, `multiplicity` means the degree of the factors, not an exponent.
- Factors are monic. The leading coefficient of `f` is not in the list.

## Related

- [Irreducible and primitive polynomials](irreducible-and-primitive-polynomials.md)
- [Extension field GF(p^m) arithmetic](extension-field-arithmetic-gf-p-m.md)
- [Prime field arithmetic GF(p)](prime-field-arithmetic-gf-p.md)
