//! Binary Hamming codes `[2^r - 1, 2^r - 1 - r, 3]` and the extended Hamming codes
//! `[2^r, 2^r - 1 - r, 4]`, `r = 2..=6`, with words in a `u64`.
//!
//! Status: planned. Row `HAMMING-CODES` writes this module and its test file
//! `tests/hamming.rs`, and sets `status: implemented` in `spec/hamming.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub fn hamming_encode(r: u32, message: u64) -> Result<u64, Error>
//! pub fn hamming_syndrome(r: u32, word: u64) -> Result<u32, Error>
//! pub fn hamming_decode(r: u32, word: u64) -> Result<BinaryDecoded, Error>
//! pub fn extended_hamming_encode(r: u32, message: u64) -> Result<u64, Error>
//! pub fn extended_hamming_decode(r: u32, word: u64) -> Result<BinaryDecoded, Error>
//! ```
//!
//! Layout: `n = 2^r - 1`, `k = n - r`. Bit `i - 1` of a word is the coordinate at position `i`
//! (`i = 1..=n`). The parity bits are at the positions `1, 2, 4, ..., 2^(r-1)`; the message
//! bits fill the other positions in ascending order (message bit `j` goes to the `j`-th
//! position that is not a power of two). The syndrome is the XOR of the positions `i` of the
//! set bits; a codeword has syndrome 0, and the parity bit at position `2^b` is chosen so. The
//! extended code adds the overall parity bit (the XOR of the other `n` bits) at bit `n`
//! (position `2^r`), so every extended codeword has even weight.
//!
//! Decoding: `hamming_decode` flips the bit at position `s` when the syndrome `s` is not 0
//! (`errors` 1), else keeps the word (`errors` 0); it never fails. `extended_hamming_decode`
//! takes `s` of bits `0..n` and the parity `q` of all `n + 1` bits: `s = 0, q = 0`: no error;
//! `q = 1, s != 0`: flip position `s`; `q = 1, s = 0`: flip bit `n`; `q = 0, s != 0`:
//! `Error::DecodingFailure` (two errors found). The result `message` is the message of the
//! chosen codeword, `errors` the number of flipped bits.
//!
//! Inputs, checked first in the order of the arguments: `r` in `2..=6` (else `InvalidInput`
//! `"r"`); `message` below `2^k` (`"message"`); `word` below `2^n` (extended: below `2^(n+1)`;
//! no check when that is `2^64`) (`"word"`).
