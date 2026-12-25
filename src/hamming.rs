//! Binary Hamming codes `[2^r - 1, 2^r - 1 - r, 3]` and the extended Hamming codes
//! `[2^r, 2^r - 1 - r, 4]`, `r = 2..=6`, with words in a `u64`.
//!
//! The specification is in `spec/hamming.yaml` and the tests are in `tests/hamming.rs`.
//!
//! Functions:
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

use crate::error::{Error, invalid};
use crate::types::BinaryDecoded;

fn dimensions(r: u32) -> (u32, u32, u32) {
    let n = (1_u32 << r) - 1;
    let k = n - r;
    (n, k, 1_u32 << r)
}

fn valid_r(r: u32) -> Result<(), Error> {
    if (2..=6).contains(&r) {
        Ok(())
    } else {
        Err(invalid("r", "must be in 2..=6"))
    }
}

fn message_mask(k: u32) -> u64 {
    (1_u64 << k) - 1
}

fn word_mask(bits: u32) -> u64 {
    if bits == 64 {
        u64::MAX
    } else {
        (1_u64 << bits) - 1
    }
}

fn encode(r: u32, message: u64) -> u64 {
    let (n, _, _) = dimensions(r);
    let mut word = 0_u64;
    let mut source = 0_u32;
    for position in 1..=n {
        if !position.is_power_of_two() {
            if ((message >> source) & 1) != 0 {
                word |= 1_u64 << (position - 1);
            }
            source += 1;
        }
    }
    let mut parity_position = 1_u32;
    while parity_position <= n {
        let mut parity = 0_u32;
        for position in 1..=n {
            if (position & parity_position) != 0 && (word & (1_u64 << (position - 1))) != 0 {
                parity ^= 1;
            }
        }
        if parity != 0 {
            word |= 1_u64 << (parity_position - 1);
        }
        parity_position <<= 1;
    }
    word
}

fn extract_message(r: u32, word: u64) -> u64 {
    let (n, _, _) = dimensions(r);
    let mut message = 0_u64;
    let mut target = 0_u32;
    for position in 1..=n {
        if !position.is_power_of_two() {
            if (word & (1_u64 << (position - 1))) != 0 {
                message |= 1_u64 << target;
            }
            target += 1;
        }
    }
    message
}

/// Adds check bits to a binary message so one wrong bit can be repaired. Use it to create a
/// Hamming codeword before transmission or storage.
///
/// Encode a message as a binary Hamming codeword, with parity at power of two positions.
///
/// # Usage
/// Use it to correct one bit error; to also detect two, use [`extended_hamming_encode`].
/// `r` (parity bits) is in `2..=6`; `message` is below `2^k` bits, `k = 2^r - 1 - r`.
/// Bit `i - 1` of the word is position `i`: the message bits are not the low bits of the result.
///
/// # Errors
/// [`Error::InvalidInput`] `r` for `r` outside `2..=6`; `message` for `message >= 2^k`.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::hamming_encode;
/// assert_eq!(hamming_encode(3, 0b1011), Ok(85));
/// ```
///
/// # See also
/// - [`hamming_decode`]: the inverse, with correction.
/// - [`extended_hamming_encode`]: adds an overall parity bit.
///
/// Reading aid: [Hamming codes](https://en.wikipedia.org/wiki/Hamming_code).
///
/// # References
/// - Method: `docs/methods/hamming.md#hamming_encode`.
/// - algorithm: `Hamming 1950`, locator missing, not read.
pub fn hamming_encode(r: u32, message: u64) -> Result<u64, Error> {
    valid_r(r)?;
    let (_, k, _) = dimensions(r);
    if message > message_mask(k) {
        return Err(invalid("message", "out of range"));
    }
    Ok(encode(r, message))
}

/// Calculates the check value that locates a single wrong bit in a Hamming word. Use it to
/// inspect a received word before correction.
///
/// Return the XOR of the positions of the set bits in a Hamming word.
///
/// # Usage
/// Use it to check a word without changing it; to correct and extract, use [`hamming_decode`].
/// `r` is in `2..=6`; `word` is below `2^n` bits, `n = 2^r - 1`. A result of 0 means a codeword;
/// otherwise it is a 1-based position, so one error is at bit `s - 1`, not bit `s`.
/// Do not pass an extended word: its parity bit at bit `n` is out of range.
///
/// # Errors
/// [`Error::InvalidInput`] `r` for `r` outside `2..=6`; `word` for `word >= 2^n`.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::hamming_syndrome;
/// // The codeword 85 with the bit at position 5 flipped.
/// assert_eq!(hamming_syndrome(3, 69), Ok(5));
/// ```
///
/// # See also
/// - [`hamming_decode`]: acts on the syndrome and returns the message.
/// - [`rs_syndromes`](crate::rs_syndromes): the Reed-Solomon counterpart.
///
/// Reading aid: [Hamming codes](https://en.wikipedia.org/wiki/Hamming_code).
///
/// # References
/// - Method: `docs/methods/hamming.md#hamming_syndrome`.
pub fn hamming_syndrome(r: u32, word: u64) -> Result<u32, Error> {
    valid_r(r)?;
    let (n, _, _) = dimensions(r);
    if word & !word_mask(n) != 0 {
        return Err(invalid("word", "out of range"));
    }
    let mut syndrome = 0_u32;
    for position in 1..=n {
        if (word & (1_u64 << (position - 1))) != 0 {
            syndrome ^= position;
        }
    }
    Ok(syndrome)
}

/// Repairs a single wrong bit in a Hamming word and recovers its message. Use it when the
/// received word has at most one bit error.
///
/// Correct one error in a binary Hamming word and recover its message.
///
/// # Usage
/// Use it for words of [`hamming_encode`]; for extended words use [`extended_hamming_decode`].
/// `r` is in `2..=6`; `word` is below `2^n` bits, `n = 2^r - 1`. It never reports a decoding
/// failure: two or more bit errors can give a wrong message with no error.
///
/// # Errors
/// [`Error::InvalidInput`] `r` for `r` outside `2..=6`; `word` for `word >= 2^n`.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::hamming_decode;
/// let d = hamming_decode(3, 69).unwrap();
/// assert_eq!((d.codeword, d.message, d.errors), (85, 0b1011, 1));
/// ```
///
/// # See also
/// - [`hamming_encode`]: the inverse direction.
/// - [`hamming_syndrome`]: only locates the error.
/// - [`extended_hamming_decode`]: also detects two errors.
///
/// Reading aid: [Hamming codes](https://en.wikipedia.org/wiki/Hamming_code).
///
/// # References
/// - Method: `docs/methods/hamming.md#hamming_decode`.
/// - algorithm: `Hamming 1950`, locator missing, not read.
pub fn hamming_decode(r: u32, word: u64) -> Result<BinaryDecoded, Error> {
    let syndrome = hamming_syndrome(r, word)?;
    let corrected = if syndrome == 0 {
        word
    } else {
        word ^ (1_u64 << (syndrome - 1))
    };
    Ok(BinaryDecoded {
        codeword: corrected,
        message: extract_message(r, corrected),
        errors: u32::from(syndrome != 0),
    })
}

/// Adds Hamming check bits and an overall parity bit to a binary message. Use it when you also
/// need to detect two wrong bits.
///
/// Encode a message as an extended Hamming codeword with even overall parity.
///
/// # Usage
/// Use it to correct one error and detect two; if one-error correction is enough,
/// [`hamming_encode`] saves a bit. `r` is in `2..=6`; `message` is below `2^k` bits,
/// `k = 2^r - 1 - r`. The word has `2^r` bits, not `2^r - 1` (all 64 bits for `r = 6`).
///
/// # Errors
/// [`Error::InvalidInput`] `r` for `r` outside `2..=6`; `message` for `message >= 2^k`.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::extended_hamming_encode;
/// assert_eq!(extended_hamming_encode(3, 1), Ok(135));
/// ```
///
/// # See also
/// - [`extended_hamming_decode`]: the inverse, with correction.
/// - [`hamming_encode`]: without the overall parity bit.
///
/// Reading aid: [Hamming codes](https://en.wikipedia.org/wiki/Hamming_code).
///
/// # References
/// - Method: `docs/methods/hamming.md#extended_hamming_encode`.
/// - see-also: `Hamming 1950`, locator missing, not read.
/// - algorithm: `MacWilliams and Sloane 1977`, locator missing, not read.
pub fn extended_hamming_encode(r: u32, message: u64) -> Result<u64, Error> {
    valid_r(r)?;
    let (_, k, _) = dimensions(r);
    if message > message_mask(k) {
        return Err(invalid("message", "out of range"));
    }
    let word = encode(r, message);
    Ok(word | (u64::from(word.count_ones() % 2) << ((1_u32 << r) - 1)))
}

/// Repairs one wrong bit or reports two wrong bits in an extended Hamming word. Use it to
/// recover messages within that error guarantee.
///
/// Correct one error or detect two errors in an extended Hamming word.
///
/// # Usage
/// Use it for words of [`extended_hamming_encode`]; for plain words use [`hamming_decode`].
/// `r` is in `2..=6`; `word` is below `2^(2^r)` (any `u64` for `r = 6`). Three or more errors
/// are outside the guarantee of the distance 4 code and can give a wrong message.
///
/// # Errors
/// [`Error::InvalidInput`] `r` for `r` outside `2..=6`; `word` for a bit at `2^r` or above.
/// [`Error::DecodingFailure`] when the parity is even and the syndrome is not 0 (two errors).
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::{Error, extended_hamming_decode};
/// let d = extended_hamming_decode(3, 131).unwrap();
/// assert_eq!((d.codeword, d.message, d.errors), (135, 1, 1));
/// assert_eq!(extended_hamming_decode(3, 132), Err(Error::DecodingFailure));
/// ```
///
/// # See also
/// - [`extended_hamming_encode`]: the inverse direction.
/// - [`hamming_decode`]: shorter words, no detection of two errors.
///
/// Reading aid: [Hamming codes](https://en.wikipedia.org/wiki/Hamming_code).
///
/// # References
/// - Method: `docs/methods/hamming.md#extended_hamming_decode`.
/// - algorithm: `MacWilliams and Sloane 1977`, locator missing, not read.
pub fn extended_hamming_decode(r: u32, word: u64) -> Result<BinaryDecoded, Error> {
    valid_r(r)?;
    let (n, _, total) = dimensions(r);
    if word & !word_mask(total) != 0 {
        return Err(invalid("word", "out of range"));
    }
    let low = word & word_mask(n);
    let mut syndrome = 0_u32;
    for position in 1..=n {
        if (low & (1_u64 << (position - 1))) != 0 {
            syndrome ^= position;
        }
    }
    let odd = word.count_ones() % 2 != 0;
    if !odd && syndrome != 0 {
        return Err(Error::DecodingFailure);
    }
    let corrected = if odd {
        if syndrome == 0 {
            word ^ (1_u64 << n)
        } else {
            word ^ (1_u64 << (syndrome - 1))
        }
    } else {
        word
    };
    Ok(BinaryDecoded {
        codeword: corrected,
        message: extract_message(r, corrected),
        errors: u32::from(odd),
    })
}
