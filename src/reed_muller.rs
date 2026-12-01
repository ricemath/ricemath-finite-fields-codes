//! Binary Reed-Muller codes `RM(r, m)`, `0 <= r <= m <= 6`: length `2^m`, dimension
//! `sum_{i<=r} C(m, i)`, minimum distance `2^(m-r)`, with words in a `u64`, and Reed's
//! majority-logic decoder.
//!
//! Status: planned. Row `REED-MULLER-CODES` writes this module and its test file
//! `tests/reed_muller.rs`, and sets `status: implemented` in `spec/reed_muller.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub fn rm_dimension(r: u32, m: u32) -> Result<u32, Error>
//! pub fn rm_generator(r: u32, m: u32, rows: &mut [u64]) -> Result<usize, Error>
//! pub fn rm_encode(r: u32, m: u32, message: u64) -> Result<u64, Error>
//! pub fn rm_decode(r: u32, m: u32, word: u64) -> Result<BinaryDecoded, Error>
//! ```
//!
//! Layout: coordinate `j` (bit `j` of a word, `j = 0..2^m`) is the point `v` with `v_i` = bit
//! `i` of `j`. A monomial is a set `S` of variables; its row has bit `j` set when `v_i = 1`
//! for every `i` in `S` (the empty set: all ones). Monomial order: by degree `|S|` ascending,
//! and within a degree in the lexicographic order of the ascending index lists (for `m = 3`:
//! `{}, {0}, {1}, {2}, {0,1}, {0,2}, {1,2}, {0,1,2}`). `rm_generator` writes the `k` rows in
//! this order to `rows[..k]` (zeros after) and returns `k`; message bit `t` multiplies row `t`;
//! a codeword is the XOR of the rows of the set message bits.
//!
//! `rm_decode` (Reed): `w` = word. For `s = r` down to 0: for each monomial `S` of degree `s`
//! (in order), for each of the `2^(m-s)` values `b` of the variables not in `S`, the vote is the
//! XOR of `w` over the `2^s` points that agree with `b` outside `S`; the coefficient of `S` is
//! 1 when more than half of the votes are 1, 0 when fewer; a tie gives
//! `Error::DecodingFailure`. After all monomials of degree `s`, XOR their rows with
//! coefficient 1 into `w`. The message has bit `t` = the coefficient of monomial `t`;
//! `codeword = rm_encode(message)`, `errors` = the weight of `codeword ^ word`. It corrects
//! every pattern of at most `2^(m-r-1) - 1` errors.
//!
//! Inputs, checked first: `m` in `1..=6` (else `InvalidInput` `"m"`), then `r` in `0..=m`
//! (`"r"`); `rows` at least `k` entries (`BufferTooSmall` `"rows"`); `message` below `2^k`
//! (`"message"`; no check for `k = 64`); `word` below `2^(2^m)` (`"word"`; no check for `m = 6`).
