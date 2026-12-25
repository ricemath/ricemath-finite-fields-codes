//! Binary primitive narrow-sense BCH codes of length `n = 2^m - 1`, `m = 2..=6`, designed
//! distance `2t + 1`: the generator polynomial, the dimension, the systematic encoder and the
//! syndromes. Words and binary polynomials are bit masks in a `u64` (bit `i`: coordinate `i`,
//! or the coefficient of `x^i`).
//!
//! The specification is in `spec/bch.yaml` and the tests are in `tests/bch.rs`.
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

/// Builds the polynomial that defines the supported binary BCH code. Use it to inspect the
/// code’s checks or prepare polynomial calculations.
///
/// Returns the binary generator mask, the product of distinct minimal polynomials
/// of alpha^1 through alpha^(2t).
///
/// # Usage
/// Use it for the polynomial itself (bit `i` is `x^i`); to encode, call [`bch_encode`].
/// `m` is in `2..=6` and gives length `n = 2^m - 1` bits; `t >= 1` is the number of correctable
/// bit errors, with generator degree below `n`. `prim` is a bit mask of a primitive polynomial of
/// degree `m`, leading term included: `19` is `x^4 + x + 1`.
/// Common mistakes: leaving out the leading term, or passing an irreducible polynomial that is not
/// primitive (`31` for `m = 4`).
///
/// # Errors
/// `InvalidInput` for the first invalid argument in signature order: `m` outside `2..=6`, `prim`
/// not primitive of degree `m`, or `t` zero or giving a generator degree of `n` or more.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::bch_generator;
/// // x^8 + x^7 + x^6 + x^4 + 1 for the (15, 7) code with t = 2.
/// assert_eq!(bch_generator(4, 19, 2)?, 465);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
/// - [`bch_dimension`]: only the number of message bits of the same code.
/// - [`bch_encode`]: multiplies a message into a codeword with this generator.
/// - [`rs_generator`](crate::rs_generator): the generator of a Reed-Solomon code over GF(p).
///
/// Reading aid: [BCH codes](https://en.wikipedia.org/wiki/BCH_code).
///
/// # References
/// - Method: `docs/methods/bch.md#bch_generator`.
/// - formula: `MacWilliams and Sloane 1977`, locator missing, not read.
/// - see-also: `Lidl and Niederreiter 1997`, locator missing, not read.
pub fn bch_generator(m: u32, prim: u32, t: u32) -> Result<u64, Error> {
    check_code(m, prim, t).map(|(_, g)| g)
}

/// Counts the message bits that fit in the chosen BCH codeword. Use it to size messages before
/// encoding them.
///
/// Returns k = n - deg(g).
///
/// # Usage
/// Use it to size messages: [`bch_encode`] accepts values below `2^k`.
/// `m` is in `2..=6` and gives length `n = 2^m - 1` bits; `t >= 1` is the number of correctable
/// bit errors, with generator degree below `n`. `prim` is a bit mask of a primitive polynomial of
/// degree `m`, leading term included: `19` is `x^4 + x + 1`.
/// Common mistakes: leaving out the leading term, or passing an irreducible polynomial that is not
/// primitive (`31` for `m = 4`).
///
/// # Errors
/// `InvalidInput` for the first invalid argument in signature order: `m` outside `2..=6`, `prim`
/// not primitive of degree `m`, or `t` zero or giving a generator degree of `n` or more.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::bch_dimension;
/// assert_eq!(bch_dimension(4, 19, 2)?, 7);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
/// - [`bch_generator`]: the generator polynomial, whose degree is `n - k`.
/// - [`bch_encode`]: encodes a `k`-bit message.
/// - [`rm_dimension`](crate::rm_dimension): the dimension of a Reed-Muller code.
///
/// Reading aid: [BCH codes](https://en.wikipedia.org/wiki/BCH_code).
///
/// # References
/// - Method: `docs/methods/bch.md#bch_dimension`.
pub fn bch_dimension(m: u32, prim: u32, t: u32) -> Result<u32, Error> {
    let (n, g) = check_code(m, prim, t)?;
    Ok(n - g.ilog2())
}

/// Adds check bits to a binary message using the chosen BCH code. Use it to protect a message
/// before transmission or storage.
///
/// Encodes message systematically: the low n-k bits hold parity.
///
/// # Usage
/// Use it to make a codeword; the message is in bits `n - k..n`. Need `message < 2^k`.
/// `m` is in `2..=6` and gives length `n = 2^m - 1` bits; `t >= 1` is the number of correctable
/// bit errors, with generator degree below `n`. `prim` is a bit mask of a primitive polynomial of
/// degree `m`, leading term included: `19` is `x^4 + x + 1`.
/// Common mistakes: leaving out the leading term, or passing an irreducible polynomial that is not
/// primitive (`31` for `m = 4`).
///
/// # Errors
/// `InvalidInput` for the first invalid argument in signature order: `m` outside `2..=6`, `prim`
/// not primitive of degree `m`, `t` zero or giving a generator degree of `n` or more, or
/// `message >= 2^k`.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::{bch_dimension, bch_encode};
/// let codeword = bch_encode(4, 19, 2, 5)?;
/// let k = bch_dimension(4, 19, 2)?;
/// assert_eq!(codeword >> (15 - k), 5);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
/// - [`bch_decode`](fn@crate::bch_decode): the inverse, with up to `t` bit errors corrected.
/// - [`bch_syndromes`]: checks a word; all zero for a codeword.
/// - [`bch_dimension`]: the message size `k`.
/// - [`hamming_encode`](crate::hamming_encode): a single-error-correcting binary code.
///
/// Reading aid: [BCH codes](https://en.wikipedia.org/wiki/BCH_code).
///
/// # References
/// - Method: `docs/methods/bch.md#bch_encode`.
/// - see-also: `MacWilliams and Sloane 1977`, locator missing, not read.
pub fn bch_encode(m: u32, prim: u32, t: u32, message: u64) -> Result<u64, Error> {
    let (n, g) = check_code(m, prim, t)?;
    let degree = g.ilog2();
    if message >= 1_u64 << (n - degree) {
        return Err(invalid("message", "must be below 2^k"));
    }
    let shifted = message << degree;
    Ok(shifted ^ binary_rem(shifted, g))
}

/// Calculates the check values of a received BCH word. Use it to inspect whether the word
/// satisfies the chosen code’s polynomial checks.
///
/// Writes word(alpha^j) for j = 1..=2t and zeros the rest of out.
///
/// # Usage
/// Use it to check a word (`word < 2^n`, `out.len() >= 2t`); to correct it, use
/// [`bch_decode`](fn@crate::bch_decode). Outputs are `m`-bit elements in the basis of `prim`.
/// `m` is in `2..=6` and gives length `n = 2^m - 1` bits; `t >= 1` is the number of correctable
/// bit errors, with generator degree below `n`. `prim` is a bit mask of a primitive polynomial of
/// degree `m`, leading term included: `19` is `x^4 + x + 1`.
/// Common mistakes: leaving out the leading term, or passing an irreducible polynomial that is not
/// primitive (`31` for `m = 4`).
///
/// # Errors
/// `InvalidInput` for the first invalid argument in signature order (`m` outside `2..=6`, `prim`
/// not primitive of degree `m`, `t` zero or too large, or `word >= 2^n`), then `BufferTooSmall`
/// when `out` has fewer than `2t` entries.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::bch_syndromes;
/// let mut out = [9; 4];
/// bch_syndromes(4, 19, 2, 465, &mut out)?;
/// assert_eq!(out, [0; 4]); // 465 is a codeword.
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
/// - [`bch_decode`](fn@crate::bch_decode): finds and flips the wrong bits from these values.
/// - [`bch_encode`]: makes words whose syndromes are zero.
/// - [`hamming_syndrome`](crate::hamming_syndrome): the syndrome of a Hamming code word.
/// - [`rs_syndromes`](crate::rs_syndromes): the syndromes of a Reed-Solomon word over GF(p).
///
/// Reading aid: [BCH codes](https://en.wikipedia.org/wiki/BCH_code).
///
/// # References
/// - Method: `docs/methods/bch.md#bch_syndromes`.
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

fn binary_rem(mut a: u64, b: u64) -> u64 {
    while a != 0 && a.leading_zeros() <= b.leading_zeros() {
        a ^= b << (b.leading_zeros() - a.leading_zeros());
    }
    a
}
/// Builds the two generator polynomials of the supported binary quadratic-residue codes. Use
/// either result to construct codewords with the cyclic encoder.
///
/// Returns the two binary quadratic-residue generators, smaller mask first.
///
/// # Usage
/// Bit `i` is the coefficient of `x^i`. Both generators have degree `(n - 1) / 2`.
/// Use either generator with [`cyclic_encode`]; `n = 23` gives the binary Golay codes.
///
/// # Errors
/// Returns `InvalidInput` named `n` unless `n` is prime, in `7..=63`, and congruent
/// to 1 or 7 modulo 8. Returns `NoValue` if the idempotents do not give two generators.
///
/// # Examples
/// ```
/// let (a, b) = ricemath_finite_fields_codes::bch::qr_generators(23)?;
/// assert!(a < b && a.ilog2() == 11 && b.ilog2() == 11);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
/// [`cyclic_encode`] encodes with either returned generator.
///
/// Reading aid: [Quadratic-residue codes](https://en.wikipedia.org/wiki/Quadratic_residue_code).
///
/// # References
/// - Method: `docs/methods/bch.md#qr_generators`.
/// - formula: `MacWilliams and Sloane 1977`, locator missing, not read.
pub fn qr_generators(n: u32) -> Result<(u64, u64), Error> {
    if !(7..=63).contains(&n) || !matches!(n % 8, 1 | 7) || !crate::field::is_prime(n) {
        return Err(invalid(
            "n",
            "must be prime in 7..=63 and congruent to 1 or 7 modulo 8",
        ));
    }
    let modulus = (1_u64 << n) | 1;
    let mut squares = 0_u64;
    for r in 1..n {
        squares |= 1_u64 << (r * r % n);
    }
    let nonsquares = ((1_u64 << n) - 2) ^ squares;
    let mut first = 0;
    let mut second = 0;
    let mut count = 0;
    for e in [squares, squares ^ 1, nonsquares, nonsquares ^ 1] {
        let (mut a, mut b) = (modulus, e);
        while b != 0 {
            (a, b) = (b, binary_rem(a, b));
        }
        if a.ilog2() == (n - 1) / 2 {
            first = second;
            second = a;
            count += 1;
        }
    }
    if count != 2 {
        return Err(Error::NoValue {
            reason: "expected two QR generators",
        });
    }
    Ok((first.min(second), first.max(second)))
}
/// Adds check bits to a binary message using a supplied cyclic-code generator. Use it to encode
/// with a supported generator such as a quadratic-residue polynomial.
///
/// Encodes a binary cyclic code systematically, with parity in the low bits.
///
/// # Usage
/// Pass a generator mask `g` dividing `x^n + 1`. For `d = deg g`, the code has
/// `k = n - d` message bits; the result is `(message << d) ^ ((message << d) mod g)`.
///
/// # Errors
/// Returns `InvalidInput` in argument order: `n` outside `2..=63`; `g` not of
/// degree `1..n` or not dividing `x^n + 1`; `message` not below `2^k`.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::bch::{cyclic_encode, qr_generators};
/// let (g, _) = qr_generators(23)?;
/// assert_eq!(cyclic_encode(23, g, 5)? >> g.ilog2(), 5);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
/// [`qr_generators`] and [`bch_generator`] construct suitable generator masks.
///
/// Reading aid: [Cyclic codes](https://en.wikipedia.org/wiki/Cyclic_code).
///
/// # References
/// - Method: `docs/methods/bch.md#cyclic_encode`.
pub fn cyclic_encode(n: u32, g: u64, message: u64) -> Result<u64, Error> {
    if !(2..=63).contains(&n) {
        return Err(invalid("n", "must be in 2..=63"));
    }
    if g < 2 || g.ilog2() >= n || binary_rem((1_u64 << n) | 1, g) != 0 {
        return Err(invalid("g", "must have degree in 1..n and divide x^n + 1"));
    }
    let degree = g.ilog2();
    if message >= 1_u64 << (n - degree) {
        return Err(invalid("message", "must be below 2^k"));
    }
    let shifted = message << degree;
    Ok(shifted ^ binary_rem(shifted, g))
}
