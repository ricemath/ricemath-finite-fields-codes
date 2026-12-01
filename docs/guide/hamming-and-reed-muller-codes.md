# Hamming and Reed-Muller codes: correct binary bit errors

Use Hamming, extended Hamming (SECDED), or Reed-Muller codes to encode binary messages and correct bit errors in `u64` words.

## Correct one bit and detect two errors

This block runs as `guide_hamming_and_reed_muller_correct_errors` in [the example tests](../../tests/doc_examples.rs).

```rust
use ricemath_finite_fields_codes::{
    Error, extended_hamming_decode, extended_hamming_encode, hamming_decode, hamming_encode,
    rm_decode, rm_encode,
};
let word = hamming_encode(3, 5)?;
assert_eq!(hamming_decode(3, word ^ 1)?.message, 5);
let extended = extended_hamming_encode(3, 5)?;
assert_eq!(extended_hamming_decode(3, extended ^ 1)?.codeword, extended);
assert_eq!(
    extended_hamming_decode(3, extended ^ 3),
    Err(Error::DecodingFailure)
);
let word = rm_encode(1, 3, 5)?;
assert_eq!(rm_decode(1, 3, word ^ 1)?.message, 5);
Ok::<(), Error>(())
```

## Inputs

Hamming uses parity bits at positions that are powers of two; `hamming_syndrome` returns the XOR of set-bit positions. Extended Hamming adds overall parity. Reed-Muller uses Reed's majority-logic decoder.

| Input | Unit and range |
|---|---|
| Hamming `r` | parity bits, `2..=6`; length `n = 2^r - 1`, dimension `k = n - r` |
| Extended Hamming | length `2^r`, same dimension; single-error correction and double-error detection |
| Reed-Muller `r`, `m` | order `0..=m`, variables `1..=6`; length `2^m`; get dimension with `rm_dimension` |
| `message`, `word` | bit masks below `2^k`, `2^n`; all `u64` values fit when the bit count is 64 |

`rm_generator` writes at least `k` packed rows to a caller buffer. Message bit `j` selects row `j`.

## Errors and how to handle them

`InvalidInput` names an invalid parameter or an oversized bit mask. `BufferTooSmall` requires more generator rows. Extended Hamming returns `DecodingFailure` for a detected double error; Reed-Muller returns it for a tied vote.

## Accuracy

Exact integers; no tolerance. The [validation report](../validation-report.json) records zero failed rows for these functions. Hamming decoder: 60 value rows and 3 error rows; Reed-Muller decoder: 136 value rows and 1 error row.

## Pitfalls

Hamming can miscorrect multiple errors. Extended Hamming guarantees SECDED only. For `r < m`, Reed-Muller corrects up to `2^(m-r-1) - 1` errors. Bit zero is coordinate zero; Hamming position one is bit zero.

## Related

[Hamming spec](../../spec/hamming.yaml), [Reed-Muller spec](../../spec/reed_muller.yaml), [BCH codes](bch-encode-and-decode.md). See the [guide index](index.md).
