//! Reed-Solomon codes over the prime field GF(p): length `n` with `n | p - 1` and
//! `2 <= n <= 64`, dimension `k`, minimum distance `n - k + 1`; the generator polynomial, the
//! systematic encoder and the syndromes.
//!
//! Status: planned. Row `REED-SOLOMON-ENCODE-AND-SYNDROMES` writes this module and its test file
//! `tests/reed_solomon.rs`, and sets `status: implemented` in `spec/reed_solomon.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub fn rs_generator(field: Fp, n: usize, k: usize, alpha: u32, out: &mut [u32]) -> Result<usize, Error>
//! pub fn rs_encode(field: Fp, n: usize, k: usize, alpha: u32, message: &[u32], out: &mut [u32]) -> Result<(), Error>
//! pub fn rs_syndromes(field: Fp, n: usize, k: usize, alpha: u32, word: &[u32], out: &mut [u32]) -> Result<(), Error>
//! ```
//!
//! Definitions (narrow sense, first root `alpha^1`): `g(x) = prod_{i=1..=n-k} (x - alpha^i)`,
//! built by multiplying the linear factors in ascending `i` (`rs_generator` writes the
//! `n - k + 1` coefficients, lowest first, and returns `n - k + 1`). A word is `n` symbols
//! `c_0..c_(n-1)`, the coefficients of `c(x)`. Systematic encoder: `c(x) = m(x) x^(n-k) -
//! (m(x) x^(n-k) mod g(x))`: the parity symbols are `c_0..c_(n-k-1)`, the message is
//! `c_(n-k)..c_(n-1)` (`out` gets `n` symbols, zeros included). Syndromes:
//! `S_j = c(alpha^j)`, `j = 1..=n-k`, in `out[j-1]`; a codeword has all syndromes 0. Each
//! output sets the entries after its result to zero.
//!
//! Inputs, checked first in the order of the arguments: `n` in `2..=MAX_DEGREE` (else
//! `InvalidInput` `"n"`); `k` in `1..n` (`"k"`); `alpha` not 0 mod p and of multiplicative
//! order exactly `n` (`Fp::order`; else `"alpha"`); `message` exactly `k` symbols below `p`
//! (`"message"`); `word` exactly `n` symbols below `p` (`"word"`); `out` at least `n - k + 1`
//! (generator), `n` (encoder) or `n - k` (syndromes) entries (`BufferTooSmall` `"out"`).
//!
//! Use `crate::poly::{Buf, mul_buf, div_rem_buf, sub_buf, eval_buf}`. Write a crate-internal
//! `pub(crate) fn check_code(field: Fp, n: usize, k: usize, alpha: u32) -> Result<(), Error>`
//! for the checks of `n`, `k` and `alpha`: the decoder (module `rs_decode`) calls it.
