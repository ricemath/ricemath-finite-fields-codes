//! Binary primitive narrow-sense BCH codes of length `n = 2^m - 1`, `m = 2..=6`, designed
//! distance `2t + 1`: the generator polynomial, the dimension, the systematic encoder and the
//! syndromes. Words and binary polynomials are bit masks in a `u64` (bit `i`: coordinate `i`,
//! or the coefficient of `x^i`).
//!
//! Status: implemented. Row `BINARY-BCH-GENERATOR-AND-ENCODE` writes this module and its test file
//! `tests/bch.rs`, and sets `status: implemented` in `spec/bch.yaml`.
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

use crate::error::{Error, check_room, invalid};

/// Multiplies two m-bit elements modulo the validated primitive polynomial.
pub(crate) fn gf_mul(mut a: u32, mut b: u32, prim: u32, m: u32) -> u32 {
    let mut result = 0;
    while b != 0 {
        if b & 1 != 0 {
            result ^= a;
        }
        b >>= 1;
        a <<= 1;
        if a & (1 << m) != 0 {
            a ^= prim;
        }
    }
    result
}

fn carryless_mul(mut a: u64, mut b: u64) -> u64 {
    let mut result = 0;
    while b != 0 {
        if b & 1 != 0 {
            result ^= a;
        }
        a <<= 1;
        b >>= 1;
    }
    result
}

fn generator(n: u32, prim: u32, m: u32, t: u32) -> u64 {
    let mut used = 0_u64;
    let mut g = 1;
    for e in 1..=2 * t {
        if used & (1_u64 << e) != 0 {
            continue;
        }
        let mut beta = 1;
        for _ in 0..e {
            beta = gf_mul(beta, 2, prim, m);
        }
        let mut coefficients = [0_u32; 7];
        if let Some(first) = coefficients.first_mut() {
            *first = 1;
        }
        let mut degree = 0;
        let mut j = e;
        loop {
            used |= 1_u64 << j;
            let mut previous = 0;
            for c in coefficients.iter_mut().take(degree + 2) {
                let old = *c;
                *c = gf_mul(old, beta, prim, m) ^ previous;
                previous = old;
            }
            degree += 1;
            j = (2 * j) % n;
            beta = gf_mul(beta, beta, prim, m);
            if j == e {
                break;
            }
        }
        let minimal = coefficients
            .iter()
            .enumerate()
            .fold(0, |bits, (i, &c)| bits | (u64::from(c) << i));
        g = carryless_mul(g, minimal);
    }
    g
}

/// Checks m, prim and t in order, returning the length and generator mask.
pub(crate) fn check_code(m: u32, prim: u32, t: u32) -> Result<(u32, u64), Error> {
    if !(2..=6).contains(&m) {
        return Err(invalid("m", "must be in 2..=6"));
    }
    let n = (1 << m) - 1;
    if prim >> m != 1 {
        return Err(invalid("prim", "must have degree m"));
    }
    let mut power = 1;
    for order in 1..=n {
        power = gf_mul(power, 2, prim, m);
        if (power == 1 && order != n) || (order == n && power != 1) {
            return Err(invalid("prim", "x must have order 2^m - 1"));
        }
    }
    // Including exponent n includes every coset and gives degree n. Bound t first
    // so even the largest u32 input cannot overflow the exponent range.
    if t == 0 || t > (n - 1) / 2 {
        return Err(invalid(
            "t",
            "must be positive with generator degree below n",
        ));
    }
    let g = generator(n, prim, m, t);
    if g.ilog2() >= n {
        return Err(invalid("t", "generator degree must be below n"));
    }
    Ok((n, g))
}

/// Returns the binary generator mask, the product of distinct minimal polynomials
/// of alpha^1 through alpha^(2t). Requires m in 2..=6, primitive prim of degree m,
/// and positive t with generator degree below n = 2^m - 1.
///
/// # Errors
/// Returns `InvalidInput` for the first invalid argument, in signature order.
///
/// # Example
/// ```
/// use ricemath_finite_fields_codes::bch::bch_generator;
/// assert_eq!(bch_generator(4, 19, 2)?, 465);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
pub fn bch_generator(m: u32, prim: u32, t: u32) -> Result<u64, Error> {
    check_code(m, prim, t).map(|(_, g)| g)
}

/// Returns k = n - deg(g). Requires m in 2..=6, primitive prim of degree m,
/// and positive t whose generator has degree below n = 2^m - 1.
///
/// # Errors
/// Returns `InvalidInput` for the first invalid argument, in signature order.
///
/// # Example
/// ```
/// use ricemath_finite_fields_codes::bch::bch_dimension;
/// assert_eq!(bch_dimension(4, 19, 2)?, 7);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
pub fn bch_dimension(m: u32, prim: u32, t: u32) -> Result<u32, Error> {
    let (n, g) = check_code(m, prim, t)?;
    Ok(n - g.ilog2())
}

/// Encodes message systematically: the low n-k bits hold parity. Requires m in
/// 2..=6, primitive prim of degree m, positive t with deg(g) < n, and message < 2^k.
///
/// # Errors
/// Returns `InvalidInput` for the first invalid argument, in signature order.
///
/// # Example
/// ```
/// use ricemath_finite_fields_codes::bch::bch_encode;
/// assert_eq!(bch_encode(4, 19, 2, 1)?, 465);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
pub fn bch_encode(m: u32, prim: u32, t: u32, message: u64) -> Result<u64, Error> {
    let (n, g) = check_code(m, prim, t)?;
    let degree = g.ilog2();
    if message >= 1_u64 << (n - degree) {
        return Err(invalid("message", "must be below 2^k"));
    }
    let shifted = message << degree;
    let mut rem = shifted;
    while rem != 0 && rem.leading_zeros() <= g.leading_zeros() {
        rem ^= g << (g.leading_zeros() - rem.leading_zeros());
    }
    Ok(shifted ^ rem)
}

/// Writes word(alpha^j) for j = 1..=2t and zeros the rest of out. Requires m in
/// 2..=6, primitive prim of degree m, positive t with deg(g) < n, word < 2^n,
/// and at least 2t output entries. Elements use the polynomial basis modulo prim.
///
/// # Errors
/// Returns `InvalidInput` in argument order, then `BufferTooSmall` for short out.
///
/// # Example
/// ```
/// use ricemath_finite_fields_codes::bch::bch_syndromes;
/// let mut out = [9; 4];
/// bch_syndromes(4, 19, 2, 1, &mut out)?;
/// assert_eq!(out, [1; 4]);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
pub fn bch_syndromes(m: u32, prim: u32, t: u32, word: u64, out: &mut [u32]) -> Result<(), Error> {
    let (n, _) = check_code(m, prim, t)?;
    if word >= 1_u64 << n {
        return Err(invalid("word", "must be below 2^n"));
    }
    let count = usize::try_from(2 * t).map_err(|_| Error::Overflow { reason: "2t" })?;
    check_room("out", out, count)?;
    out.fill(0);
    let mut beta = 1;
    for s in out.iter_mut().take(count) {
        beta = gf_mul(beta, 2, prim, m);
        for i in (0..n).rev() {
            *s = gf_mul(*s, beta, prim, m) ^ u32::from(word & (1_u64 << i) != 0);
        }
    }
    Ok(())
}
