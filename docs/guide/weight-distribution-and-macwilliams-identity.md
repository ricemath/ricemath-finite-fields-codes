# Weight distribution, Krawtchouk polynomials and MacWilliams identity

Use `weight_distribution` to count linear-code messages by Hamming weight, and the MacWilliams identity to compute the dual weight enumerator.

## Find the dual weight distribution

This block runs as `guide_weight_distribution_and_macwilliams_identity` in [the example tests](../../tests/doc_examples.rs).

```rust
use ricemath_finite_fields_codes::{Error, Fp, krawtchouk, macwilliams, weight_distribution};
let (mut weights, mut dual, mut recovered) = ([0; 4], [0; 4], [0; 4]);
weight_distribution(Fp::new(2)?, 3, 2, &[1, 1, 0, 0, 1, 1], &mut weights)?;
assert_eq!(weights, [1, 0, 3, 0]);
macwilliams(2, 3, 2, &weights, &mut dual)?;
assert_eq!(dual, [1, 0, 0, 1]);
macwilliams(2, 3, 1, &dual, &mut recovered)?;
assert_eq!(recovered, weights);
assert_eq!(krawtchouk(2, 3, 0, 0)?, 1);
Ok::<(), Error>(())
```

## Inputs

| Input | Unit and range |
|---|---|
| `field`, `n`, `k` | prime field, `1 <= k <= n <= 64`; enumeration requires `p^k <= 2^24` |
| `generator` | exactly `k*n` coefficients below `p`, row-major |
| `q`, `n`, `j`, `x` | Krawtchouk alphabet size `q >= 2`, `j, x <= n <= 64` |
| MacWilliams `a`, `k` | exactly `n+1` counts summing to `q^k`; `n <= 64`, `q >= 2` |
| `out` | at least `n+1` `u64` counts, indexed by weight |

`krawtchouk` returns an `i128`; `macwilliams` uses these coefficients to transform the distribution.

## Errors and how to handle them

`InvalidInput` names invalid dimensions, coefficients or a distribution that fails the checked sum or transform conditions. `BufferTooSmall` requires more counts. `Overflow` reports checked integer overflow.

## Accuracy

Exact integers; no tolerance. The [validation report](../validation-report.json) records zero failed rows for these functions. `weight_distribution`: 8 value rows and 7 error rows; `macwilliams`: 7 value rows and 7 error rows.

## Pitfalls

Rank-deficient generators count each codeword multiple times. Use independent rows when counting distinct codewords. Enumeration grows with `p^k`; for high-rate codes, enumerate the dual first and transform back. Passing the transform checks does not prove that a distribution comes from a code.

## Related

[Weight spec](../../spec/weights.yaml), [code bounds](code-size-bounds.md), [binary codes](hamming-and-reed-muller-codes.md). See the [guide index](index.md).
