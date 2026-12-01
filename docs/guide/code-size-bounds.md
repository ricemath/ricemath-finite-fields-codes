# Code size bounds: Singleton, Hamming, Gilbert-Varshamov, Plotkin, Griesmer

Use code size bounds to constrain the number of codewords at a given length and minimum Hamming distance, or Griesmer's bound to constrain linear-code length.

## Compare bounds for a binary code

This block runs as `guide_code_size_bounds` in [the example tests](../../tests/doc_examples.rs).

```rust
use ricemath_finite_fields_codes::{
    Error, gilbert_varshamov_bound, griesmer_length, hamming_bound, plotkin_bound,
    singleton_bound, sphere_volume,
};
assert_eq!(sphere_volume(2, 7, 1)?, 8);
assert_eq!(hamming_bound(2, 7, 3)?, 16);
assert!(gilbert_varshamov_bound(2, 7, 3)? <= 16);
assert!(singleton_bound(2, 7, 3)? >= 16);
assert_eq!(griesmer_length(2, 4, 3)?, 7);
assert_eq!(sphere_volume(2, 0, 0)?, 1);
assert!(matches!(plotkin_bound(10, 2), Err(Error::NoValue { .. })));
assert!(matches!(
    hamming_bound(2, 128, 3),
    Err(Error::Overflow { .. })
));
Ok::<(), Error>(())
```

## Inputs

| Input | Unit and range |
|---|---|
| `q`, `n`, `d` | alphabet size `q >= 2`, length `n >= 1`, distance `1..=n` |
| sphere `r` | radius in symbols `0..=n`; `n = 0` is also valid |
| Griesmer `k`, `d` | dimension `k >= 1`, distance `d >= 1` (`u64`) |

Singleton and Hamming (sphere packing) give upper bounds on code size. Gilbert-Varshamov gives an existence lower bound. Plotkin is binary only. Griesmer returns a lower bound on linear-code length, not code size. Size bounds and sphere volume return `u128`; Griesmer returns `u64`.

## Errors and how to handle them

`InvalidInput` names an out-of-range argument. `Overflow` reports a value or intermediate that does not fit. Hamming and Gilbert-Varshamov require `q^n` to fit `u128`. `NoValue` means the binary Plotkin case does not apply; it is not a size of zero.

## Accuracy

Exact integers; no tolerance. The [validation report](../validation-report.json) records zero failed rows for these functions. `hamming_bound`: 30 value rows and 18 error rows; `griesmer_length`: 7 value rows and 4 error rows.

## Pitfalls

A bound need not be attained. Gilbert-Varshamov does not construct a code. The bound formulas accept any integer `q >= 2`; a field interpretation requires a suitable field alphabet.

## Related

[Bounds spec](../../spec/bounds.yaml), [weight distribution](weight-distribution-and-macwilliams-identity.md), [binary codes](hamming-and-reed-muller-codes.md). See the [guide index](index.md).
