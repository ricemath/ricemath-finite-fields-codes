//! The bounded-distance decoder of the binary BCH codes of the module `bch`: Berlekamp-Massey
//! over GF(2^m) and Chien search.
//!
//! Status: planned. Row `BINARY-BCH-DECODE` writes this module and its test file
//! `tests/bch_decode.rs`, and sets `status: implemented` in `spec/bch_decode.yaml`. It needs
//! the module `bch` (its row is a dependency). Nothing else is in this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub fn bch_decode(m: u32, prim: u32, t: u32, word: u64) -> Result<BinaryDecoded, Error>
//! ```
//!
//! Result: the codeword within Hamming distance `t` of `word` (unique when it exists), its
//! message (bits `n - k..n` of the codeword, shifted down: `codeword >> (n - k)`) and the
//! number of flipped bits. When no codeword is that close: `Error::DecodingFailure`. The
//! inputs and their checks are those of `bch_syndromes` (`crate::bch::check_code`, then `word`).
//!
//! Method (GF(2^m) arithmetic by `crate::bch::gf_mul`; an inverse by search or by `a^(n-1)`):
//!
//! ```text
//! S_j = bch_syndromes(word), j = 1..=2t. All zero: return the word, its message, 0.
//! Berlekamp-Massey over GF(2^m) on S_1..S_2t (as in the module doc of rs_decode, with XOR
//!     for + and -): Lambda, L. Fail when L > t or deg Lambda != L.
//! Chien search: the positions i in 0..n with Lambda(alpha^(n-i)) = 0; fail when their
//!     number is not L. Flip those bits.
//! Check: the syndromes of the result are all zero (else fail).
//! ```
