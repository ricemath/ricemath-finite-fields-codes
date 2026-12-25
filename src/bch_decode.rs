//! The bounded-distance decoder of the binary BCH codes of the module `bch`: Berlekamp-Massey
//! over GF(2^m) and Chien search.
//!
//! The specification is in `spec/bch_decode.yaml` and the tests are in `tests/bch_decode.rs`.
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

use crate::bch::{bch_syndromes, check_code, gf_mul};
use crate::error::{Error, invalid};
use crate::types::BinaryDecoded;

// For nonzero a, a^(n-1) is its inverse in the group of order n.
fn inverse(a: u32, n: u32, prim: u32, m: u32) -> u32 {
    (1..n).fold(1, |power, _| gf_mul(power, a, prim, m))
}

fn locator(syndromes: &[u32], n: u32, prim: u32, m: u32) -> Result<([u32; 65], usize), Error> {
    let mut lambda = [0; 65];
    let mut previous = [0; 65];
    if let (Some(a), Some(b)) = (lambda.first_mut(), previous.first_mut()) {
        *a = 1;
        *b = 1;
    }
    let (mut length, mut shift, mut last) = (0, 1, 1);
    for (i, &s) in syndromes.iter().enumerate() {
        let mut discrepancy = s;
        for (j, &c) in lambda.iter().enumerate().take(length + 1).skip(1) {
            let earlier = syndromes.get(i - j).copied().unwrap_or(0);
            discrepancy ^= gf_mul(c, earlier, prim, m);
        }
        if discrepancy == 0 {
            shift += 1;
            continue;
        }
        let old = lambda;
        let scale = gf_mul(discrepancy, inverse(last, n, prim, m), prim, m);
        for (c, &b) in lambda.iter_mut().skip(shift).zip(previous.iter()) {
            *c ^= gf_mul(scale, b, prim, m);
        }
        if 2 * length <= i {
            length = i + 1 - length;
            previous = old;
            last = discrepancy;
            shift = 1;
        } else {
            shift += 1;
        }
    }
    if length > syndromes.len() / 2 || lambda.iter().rposition(|&c| c != 0) != Some(length) {
        return Err(Error::DecodingFailure);
    }
    Ok((lambda, length))
}

/// Repairs bit errors within the chosen BCH code’s correction limit and recovers the message.
/// Use it with the same parameters as the encoder.
///
/// Returns the BCH codeword within distance `t`, its systematic message and the
/// number of corrected bits. Bit `i` is the coefficient of `x^i`.
///
/// # Usage
/// Use it to correct bit errors in a word of [`bch_encode`](crate::bch_encode); to only check a
/// word, use [`bch_syndromes`]. `m` is in `2..=6`, `n = 2^m - 1` bits,
/// `prim` is a primitive polynomial mask of degree `m` (leading term included), `t >= 1` bit errors
/// with generator degree below `n`, and `word < 2^n`.
/// Common mistakes: using other `m`, `prim` or `t` than the encoder, and trusting a result when
/// more than `t` bits may be wrong: it can be a different codeword.
///
/// # Errors
/// `InvalidInput` for the first invalid argument in signature order (`m`, `prim`, `t`, or
/// `word >= 2^n`), `DecodingFailure` if no codeword is within distance `t`, or `Overflow` if a
/// size cannot be represented.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::bch_decode;
/// // The codeword 465 (message 1) with bits 2 and 9 flipped.
/// let decoded = bch_decode(4, 19, 2, 465 ^ (1 << 2) ^ (1 << 9))?;
/// assert_eq!((decoded.codeword, decoded.message, decoded.errors), (465, 1, 2));
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
/// - [`bch_encode`](crate::bch_encode): the inverse, message to codeword.
/// - [`bch_syndromes`]: detection only, no correction.
/// - [`hamming_decode`](crate::hamming_decode): decoder of the single-error Hamming codes.
/// - [`rs_decode`](crate::rs_decode()): corrects symbol errors of a Reed-Solomon code.
///
/// Reading aid: [BCH decoding](https://en.wikipedia.org/wiki/BCH_code).
///
/// # References
/// - Method: `docs/methods/bch_decode.md#bch_decode`.
/// - algorithm: `Massey 1969`, locator missing, not read.
/// - see-also: `Bose and Ray-Chaudhuri 1960`, locator missing, not read.
pub fn bch_decode(m: u32, prim: u32, t: u32, word: u64) -> Result<BinaryDecoded, Error> {
    let (n, generator) = check_code(m, prim, t)?;
    if word >= 1_u64 << n {
        return Err(invalid("word", "must be below 2^n"));
    }
    let count = usize::try_from(2 * t).map_err(|_| Error::Overflow { reason: "2t" })?;
    let mut syndromes = [0; 64];
    bch_syndromes(m, prim, t, word, &mut syndromes)?;
    let mut codeword = word;
    let mut errors = 0;
    if syndromes.iter().any(|&s| s != 0) {
        let sequence = syndromes
            .get(..count)
            .ok_or(Error::Overflow { reason: "2t" })?;
        let (lambda, length) = locator(sequence, n, prim, m)?;
        let step = inverse(2, n, prim, m);
        let mut point = 1;
        for i in 0..n {
            let value = lambda
                .iter()
                .take(length + 1)
                .rev()
                .fold(0, |v, &c| gf_mul(v, point, prim, m) ^ c);
            if value == 0 {
                codeword ^= 1_u64 << i;
                errors += 1;
            }
            point = gf_mul(point, step, prim, m);
        }
        if usize::try_from(errors).ok() != Some(length) {
            return Err(Error::DecodingFailure);
        }
        bch_syndromes(m, prim, t, codeword, &mut syndromes)?;
        if syndromes.iter().any(|&s| s != 0) {
            return Err(Error::DecodingFailure);
        }
    }
    Ok(BinaryDecoded {
        codeword,
        message: codeword >> generator.ilog2(),
        errors,
    })
}
