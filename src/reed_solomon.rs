//! Reed-Solomon codes over the prime field GF(p): length `n` with `n | p - 1` and
//! `2 <= n <= 64`, dimension `k`, minimum distance `n - k + 1`; the generator polynomial, the
//! systematic encoder and the syndromes.
//!
//! Status: implemented. Row `REED-SOLOMON-ENCODE-AND-SYNDROMES` wrote this module and its test
//! file `tests/reed_solomon.rs`, and set `status: implemented` in `spec/reed_solomon.yaml`.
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

use crate::error::{Error, check_room, invalid};
use crate::field::Fp;
use crate::poly::{Buf, div_rem_buf, eval_buf, mul_buf, sub_buf};
use crate::types::MAX_DEGREE;

/// Checks `n`, `k` and `alpha` of a code.
pub(crate) fn check_code(field: Fp, n: usize, k: usize, alpha: u32) -> Result<(), Error> {
    if !(2..=MAX_DEGREE).contains(&n) {
        return Err(invalid("n", "must be in 2..=64"));
    }
    if !(1..n).contains(&k) {
        return Err(invalid("k", "must be in 1..n"));
    }
    if alpha % field.modulus() == 0 {
        return Err(invalid("alpha", "must not be 0 mod p"));
    }
    let n64 = u64::try_from(n).map_err(|_| invalid("n", "too large"))?;
    if field.order(alpha)? != n64 {
        return Err(invalid("alpha", "must have multiplicative order exactly n"));
    }
    Ok(())
}

/// `alpha^e` reduced.
fn power(field: Fp, alpha: u32, e: usize) -> Result<u32, Error> {
    let e = u64::try_from(e).map_err(|_| Error::Overflow { reason: "exponent" })?;
    Ok(field.pow(alpha, e))
}

/// The generator polynomial as a stack polynomial (the inputs are checked).
fn generator_buf(field: Fp, n: usize, k: usize, alpha: u32) -> Result<Buf, Error> {
    let mut g = Buf::constant(1);
    for i in 1..=(n - k) {
        let root = power(field, alpha, i)?;
        let mut f = Buf::ZERO;
        f.set(0, field.neg(root));
        f.set(1, 1);
        g = mul_buf(field, &g, &f)?;
    }
    Ok(g)
}

/// The generator polynomial `g(x) = prod_{i=1..=n-k} (x - alpha^i)` of the Reed-Solomon code of
/// length `n`, dimension `k`, over GF(p), with `alpha` of order exactly `n`. Writes the `n - k + 1`
/// coefficients, lowest first, to `out`, sets the rest of `out` to zero and returns `n - k + 1`.
///
/// Inputs: `n` in `2..=64`, `k` in `1..n`, `alpha` of order exactly `n`, `out` of at least
/// `n - k + 1` entries.
///
/// # Errors
///
/// [`Error::InvalidInput`] `n`, `k` or `alpha`; [`Error::BufferTooSmall`] `out`.
///
/// # Example
///
/// ```
/// use ricemath_finite_fields_codes::Fp;
/// let f = Fp::new(7).unwrap();
/// let mut out = [0_u32; 5];
/// let len = ricemath_finite_fields_codes::reed_solomon::rs_generator(f, 6, 2, 3, &mut out).unwrap();
/// assert_eq!((len, out), (5, [4, 2, 3, 6, 1]));
/// ```
pub fn rs_generator(
    field: Fp,
    n: usize,
    k: usize,
    alpha: u32,
    out: &mut [u32],
) -> Result<usize, Error> {
    check_code(field, n, k, alpha)?;
    check_room("out", out, n - k + 1)?;
    generator_buf(field, n, k, alpha)?.write_to("out", out)
}

/// Systematic encoder: `c(x) = m(x) x^(n-k) - (m(x) x^(n-k) mod g(x))`. The parity symbols are
/// `out[..n-k]`, the message is `out[n-k..n]`; the rest of `out` is set to zero.
///
/// Inputs: as [`rs_generator`], `message` of exactly `k` symbols below `p`, `out` of at least
/// `n` entries.
///
/// # Errors
///
/// [`Error::InvalidInput`] `n`, `k`, `alpha` or `message`; [`Error::BufferTooSmall`] `out`.
///
/// # Example
///
/// ```
/// use ricemath_finite_fields_codes::Fp;
/// let f = Fp::new(7).unwrap();
/// let mut out = [0_u32; 6];
/// ricemath_finite_fields_codes::reed_solomon::rs_encode(f, 6, 2, 3, &[1, 4], &mut out).unwrap();
/// assert_eq!(out, [6, 5, 2, 0, 1, 4]);
/// ```
pub fn rs_encode(
    field: Fp,
    n: usize,
    k: usize,
    alpha: u32,
    message: &[u32],
    out: &mut [u32],
) -> Result<(), Error> {
    check_code(field, n, k, alpha)?;
    check_symbols("message", field, message, k)?;
    check_room("out", out, n)?;
    let g = generator_buf(field, n, k, alpha)?;
    let mut shifted = Buf::ZERO;
    for (i, &m) in message.iter().enumerate() {
        shifted.set(i + (n - k), m);
    }
    let (_, rem) = div_rem_buf(field, &shifted, &g).ok_or_else(|| invalid("alpha", "bad"))?;
    let c = sub_buf(field, &shifted, &rem);
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = if i < n { c.coeff(i) } else { 0 };
    }
    Ok(())
}

/// Syndromes `S_j = w(alpha^j)`, `j = 1..=n-k`, in `out[j-1]`; the rest of `out` is set to zero.
/// A codeword has all syndromes 0.
///
/// Inputs: as [`rs_generator`], `word` of exactly `n` symbols below `p`, `out` of at least
/// `n - k` entries.
///
/// # Errors
///
/// [`Error::InvalidInput`] `n`, `k`, `alpha` or `word`; [`Error::BufferTooSmall`] `out`.
///
/// # Example
///
/// ```
/// use ricemath_finite_fields_codes::Fp;
/// let f = Fp::new(7).unwrap();
/// let mut out = [9_u32; 4];
/// ricemath_finite_fields_codes::reed_solomon::rs_syndromes(f, 6, 2, 3, &[6, 5, 2, 0, 1, 4], &mut out).unwrap();
/// assert_eq!(out, [0, 0, 0, 0]);
/// ```
pub fn rs_syndromes(
    field: Fp,
    n: usize,
    k: usize,
    alpha: u32,
    word: &[u32],
    out: &mut [u32],
) -> Result<(), Error> {
    check_code(field, n, k, alpha)?;
    check_symbols("word", field, word, n)?;
    check_room("out", out, n - k)?;
    let w = Buf::from_slice(word);
    for slot in out.iter_mut() {
        *slot = 0;
    }
    for (j, slot) in (1..=(n - k)).zip(out.iter_mut()) {
        *slot = eval_buf(field, &w, power(field, alpha, j)?);
    }
    Ok(())
}

/// Checks that `s` has exactly `len` symbols, each below `p`.
fn check_symbols(name: &'static str, field: Fp, s: &[u32], len: usize) -> Result<(), Error> {
    if s.len() != len {
        return Err(invalid(name, "wrong number of symbols"));
    }
    if s.iter().any(|&c| c >= field.modulus()) {
        return Err(invalid(name, "symbol not below p"));
    }
    Ok(())
}
