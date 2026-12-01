# Reed-Solomon: encode symbols and correct symbol errors

Use Reed-Solomon codes over the prime field GF(p) to encode symbol messages and correct symbol errors with Berlekamp-Massey, Chien search and Forney's formula.

## Correct damaged symbols over GF(7)

This block runs as `guide_reed_solomon_encode_and_decode` in [the example tests](../../tests/doc_examples.rs).

```rust
use ricemath_finite_fields_codes::{Error, Fp, rs_decode, rs_encode, rs_syndromes};
let field = Fp::new(7)?;
let (mut sent, mut fixed, mut syndromes) = ([0; 6], [0; 6], [0; 4]);
rs_encode(field, 6, 2, 3, &[4, 5], &mut sent)?;
rs_syndromes(field, 6, 2, 3, &sent, &mut syndromes)?;
assert_eq!(syndromes, [0; 4]);
let mut received = sent;
received[0] = field.add(received[0], 1);
received[3] = field.add(received[3], 2);
assert_eq!(rs_decode(field, 6, 2, 3, &received, &mut fixed)?, 2);
assert_eq!(fixed, sent);
assert_eq!(fixed[4..], [4, 5]);
Ok::<(), Error>(())
```

## Inputs

| Input | Unit and range |
|---|---|
| `field`, `n`, `k` | prime field; `n` symbols in `2..=64`, dividing `p - 1`; `1 <= k < n` message symbols |
| `alpha` | field element of multiplicative order exactly `n`; check with `Fp::order` |
| `message`, `word` | exactly `k`, `n` symbols, each below `p` |
| `out` | at least `n` entries for encode/decode, `n-k` for syndromes, `n-k+1` for `rs_generator` |

The decoder returns the number of corrected symbols. The correction radius is `floor((n-k)/2)`.

## Errors and how to handle them

`InvalidInput` names invalid code parameters, lengths or symbols. `BufferTooSmall` gives the needed output length. `DecodingFailure` means no codeword lies within the correction radius.

## Accuracy

Exact integers; no tolerance. The [validation report](../validation-report.json) records zero failed rows for these functions. `rs_decode`: 80 value rows and 44 error rows.

## Pitfalls

These are prime-field symbols, not GF(2^8) bytes. Coefficients are lowest degree first. Parity occupies the low `n-k` positions; the message occupies the high positions. Beyond the correction radius, decoding can choose a different codeword.

## Related

[Encoder spec](../../spec/reed_solomon.yaml), [decoder spec](../../spec/rs_decode.yaml), [prime fields](prime-field-arithmetic-gf-p.md). See the [guide index](index.md).
