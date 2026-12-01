//! Binary primitive narrow-sense BCH codes of length `n = 2^m - 1`, `m = 2..=6`, designed
//! distance `2t + 1`: the generator polynomial, the dimension, the systematic encoder and the
//! syndromes. Words and binary polynomials are bit masks in a `u64` (bit `i`: coordinate `i`,
//! or the coefficient of `x^i`).
//!
//! Status: planned. Row `BINARY-BCH-GENERATOR-AND-ENCODE` writes this module and its test file
//! `tests/bch.rs`, and sets `status: implemented` in `spec/bch.yaml`. Nothing else is in this
//! file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub fn bch_generator(m: u32, prim: u32, t: u32) -> Result<u64, Error>
//! pub fn bch_dimension(m: u32, prim: u32, t: u32) -> Result<u32, Error>
//! pub fn bch_encode(m: u32, prim: u32, t: u32, message: u64) -> Result<u64, Error>
//! pub fn bch_syndromes(m: u32, prim: u32, t: u32, word: u64, out: &mut [u32]) -> Result<(), Error>
//! ```
//!
//! GF(2^m) is `GF(2)[x] / (prim)`; an element is an `m`-bit mask in the basis `1, x, ...,
//! x^(m-1)`, and `alpha = x` (mask 2). Multiply by shift-and-add with reduction by `prim`.
//!
//! ```text
//! generator: g = the product of the distinct minimal polynomials of alpha^i, i = 1..=2t.
//!     The minimal polynomial of alpha^e is prod_{j in C(e)} (x - alpha^j) over the cyclotomic
//!     coset C(e) = {e, 2e, 4e, ... mod n}; multiply the factors in GF(2^m) (its coefficients
//!     are 0 or 1), then multiply the minimal polynomials carry-less. Skip an i whose coset was
//!     already used (e = i mod n).
//! dimension: k = n - deg g.
//! encoder: s = message << (n - k); c = s ^ (s mod g) (carry-less remainder): the parity is
//!     bits 0..n-k-1, the message bits n-k..n-1.
//! syndromes: S_j = word(alpha^j), j = 1..=2t, in out[j-1] as m-bit masks; out[2t..] zero.
//! ```
//!
//! Inputs, checked first in the order of the arguments: `m` in `2..=6` (else `InvalidInput`
//! `"m"`); `prim` with bit `m` as its highest set bit and `x` of order exactly `n` modulo
//! `prim` (that is, `prim` primitive; else `"prim"`); `t >= 1` and `deg g < n` (else `"t"`);
//! `message` below `2^k` (`"message"`); `word` below `2^n` (`"word"`); `out` at least `2t`
//! entries (`BufferTooSmall` `"out"`). Write the crate-internal helpers
//! `pub(crate) fn gf_mul(a: u32, b: u32, prim: u32, m: u32) -> u32` and
//! `pub(crate) fn check_code(m: u32, prim: u32, t: u32) -> Result<(u32, u64), Error>` (returns
//! `n` and `g`): the decoder (module `bch_decode`) calls them.
