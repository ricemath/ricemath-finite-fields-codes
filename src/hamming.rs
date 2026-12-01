//! Binary Hamming codes `[2^r - 1, 2^r - 1 - r, 3]` and the extended Hamming codes
//! `[2^r, 2^r - 1 - r, 4]`, `r = 2..=6`, with words in a `u64`.
//!
//! Status: implemented. Row `HAMMING-CODES` writes this module and its test file
//! `tests/hamming.rs`, and sets `status: implemented` in `spec/hamming.yaml`.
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

/// Encode a message as a binary Hamming codeword, with parity at power of two positions.
///
/// `r` must be 2 through 6 and `message` must be less than `2^(2^r - 1 - r)`.
///
/// # Errors
/// Returns `InvalidInput` for `r` or `message` outside its stated range.
///
/// # Example
/// ```
/// assert_eq!(ricemath_finite_fields_codes::hamming::hamming_encode(2, 1), Ok(7));
/// ```
pub fn hamming_encode(r: u32, message: u64) -> Result<u64, Error> {
    valid_r(r)?;
    let (_, k, _) = dimensions(r);
    if message > message_mask(k) {
        return Err(invalid("message", "out of range"));
    }
    Ok(encode(r, message))
}

/// Return the XOR of the positions of the set bits in a Hamming word.
///
/// `r` must be 2 through 6 and `word` must fit the `2^r - 1` coordinates.
///
/// # Errors
/// Returns `InvalidInput` for `r` or `word` outside its stated range.
///
/// # Example
/// ```
/// assert_eq!(ricemath_finite_fields_codes::hamming::hamming_syndrome(2, 7), Ok(0));
/// ```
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

/// Correct one error in a binary Hamming word and recover its message.
///
/// `r` must be 2 through 6 and `word` must fit the `2^r - 1` coordinates.
///
/// # Errors
/// Returns `InvalidInput` for `r` or `word` outside its stated range.
///
/// # Example
/// ```
/// let d = ricemath_finite_fields_codes::hamming::hamming_decode(2, 6).unwrap();
/// assert_eq!((d.codeword, d.message, d.errors), (7, 1, 1));
/// ```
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

/// Encode a message as an extended Hamming codeword with even overall parity.
///
/// `r` must be 2 through 6 and `message` must be less than `2^(2^r - 1 - r)`.
///
/// # Errors
/// Returns `InvalidInput` for `r` or `message` outside its stated range.
///
/// # Example
/// ```
/// assert_eq!(ricemath_finite_fields_codes::hamming::extended_hamming_encode(2, 1), Ok(15));
/// ```
pub fn extended_hamming_encode(r: u32, message: u64) -> Result<u64, Error> {
    valid_r(r)?;
    let (_, k, _) = dimensions(r);
    if message > message_mask(k) {
        return Err(invalid("message", "out of range"));
    }
    let word = encode(r, message);
    Ok(word | (u64::from(word.count_ones() % 2) << ((1_u32 << r) - 1)))
}

/// Correct one error or detect two errors in an extended Hamming word.
///
/// `r` must be 2 through 6 and `word` must fit `2^r` coordinates.
///
/// # Errors
/// Returns `InvalidInput` for `r` or `word` outside its stated range, or `DecodingFailure` for two errors.
///
/// # Example
/// ```
/// let d = ricemath_finite_fields_codes::hamming::extended_hamming_decode(2, 14).unwrap();
/// assert_eq!((d.codeword, d.message, d.errors), (15, 1, 1));
/// ```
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
