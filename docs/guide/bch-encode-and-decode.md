# BCH: encode and decode binary primitive narrow-sense codes

Use binary primitive narrow-sense BCH (Bose-Chaudhuri-Hocquenghem) codes to correct bit errors with Berlekamp-Massey over GF(2^m) and Chien search.

## Encode a message and correct one bit

This block runs as `guide_bch_encode_and_decode` in [the example tests](../../tests/doc_examples.rs).

```rust
use ricemath_finite_fields_codes::{
    Error, bch_decode, bch_dimension, bch_encode, bch_syndromes,
};
let (m, prim, t) = (3, 0b1011, 1); // x^3 + x + 1
let k = bch_dimension(m, prim, t)?;
let sent = bch_encode(m, prim, t, 5)?;
let mut syndromes = [0; 2];
bch_syndromes(m, prim, t, sent, &mut syndromes)?;
assert_eq!(syndromes, [0; 2]);
let fixed = bch_decode(m, prim, t, sent ^ 1)?;
assert_eq!((fixed.message, fixed.codeword, fixed.errors), (5, sent, 1));
assert_eq!(sent >> (7 - k), 5);
Ok::<(), Error>(())
```

## Inputs

| Input | Unit and range |
|---|---|
| `m` | extension degree `2..=6`; code length `n = 2^m - 1`, up to 63 bits |
| `prim` | primitive binary polynomial, highest set bit `m`; bit `i` is the coefficient of `x^i` |
| `t` | correction radius in bits, at least 1; generator degree must be below `n` |
| `message`, `word` | masks below `2^k`, `2^n`; `k = bch_dimension(m, prim, t)?` |
| syndrome `out` | at least `2t` `u32` entries, each an `m`-bit extension-field element |

`bch_generator` returns the packed binary generator polynomial. The designed distance is `2t + 1`.

## Errors and how to handle them

`InvalidInput` names invalid code parameters or oversized masks. `BufferTooSmall` requires more syndrome entries. `DecodingFailure` means no codeword lies within `t` bit errors.

## Accuracy

Exact integers; no tolerance. The [validation report](../validation-report.json) records zero failed rows for these functions. `bch_decode`: 179 value rows and 35 error rows.

## Pitfalls

Use a primitive polynomial, not merely an irreducible one. Bit `i` is coordinate `i`. Parity occupies the low `n-k` bits; message bits occupy the high bits. More than `t` errors can decode to a different message.

## Related

[Encoder spec](../../spec/bch.yaml), [decoder spec](../../spec/bch_decode.yaml), [primitive polynomials](irreducible-and-primitive-polynomials.md). See the [guide index](index.md).
