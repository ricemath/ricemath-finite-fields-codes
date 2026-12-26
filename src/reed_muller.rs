//! Binary Reed-Muller codes `RM(r, m)`, `0 <= r <= m <= 6`: length `2^m`, dimension
//! `sum_{i<=r} C(m, i)`, minimum distance `2^(m-r)`, with words in a `u64`, and Reed's
//! majority-logic decoder and first-order maximum-likelihood hard and soft decoders.
//!
//! The tests are in `tests/reed_muller.rs`.
//!
//! Functions (the spec file holds the routes):
//!
//! ```text
//! pub fn rm_dimension(r: u32, m: u32) -> Result<u32, Error>
//! pub fn rm_generator(r: u32, m: u32, rows: &mut [u64]) -> Result<usize, Error>
//! pub fn rm_encode(r: u32, m: u32, message: u64) -> Result<u64, Error>
//! pub fn rm_decode(r: u32, m: u32, word: u64) -> Result<BinaryDecoded, Error>
//! pub fn rm1_decode_ml(m: u32, word: u64) -> Result<BinaryDecoded, Error>
//! pub fn rm1_decode_soft(m: u32, soft: &[i32]) -> Result<BinaryDecoded, Error>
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

use crate::error::{Error, check_room, invalid};
use crate::types::BinaryDecoded;

/// Checks `m` in `1..=6`, then `r` in `0..=m`.
fn check_rm(r: u32, m: u32) -> Result<(), Error> {
    if !(1..=6).contains(&m) {
        return Err(invalid("m", "must be in 1..=6"));
    }
    if r > m {
        return Err(invalid("r", "must be at most m"));
    }
    Ok(())
}

/// The monomial masks of `RM(r, m)` in the module order; returns the count.
fn monomials(r: u32, m: u32, masks: &mut [u8; 64]) -> usize {
    let mut n = 0usize;
    for s in 0..=r {
        for rev in (0..(1u32 << m)).rev() {
            if rev.count_ones() != s {
                continue;
            }
            let mask = rev.reverse_bits() >> (32 - m);
            if let (Some(slot), Ok(v)) = (masks.get_mut(n), u8::try_from(mask)) {
                *slot = v;
                n += 1;
            }
        }
    }
    n
}

/// The row of the monomial `mask`: bit `j` is set when `j` contains `mask`.
fn row_of(mask: u32, m: u32) -> u64 {
    let mut row = 0u64;
    for j in 0..(1u32 << m) {
        if j & mask == mask {
            row |= 1u64 << j;
        }
    }
    row
}

/// Counts the message bits that fit in a chosen Reed-Muller code. Use it to size messages or
/// generator buffers before encoding.
///
/// Dimension `k = sum_{i<=r} C(m, i)` of `RM(r, m)`.
///
/// # Usage
///
/// Gives the number of message bits and generator rows of `RM(r, m)`; use it to size the `rows`
/// of [`rm_generator`] and to bound a message. For the rows themselves use [`rm_generator`].
/// Inputs are counts: `m` (variables) in `1..=6`, order `r` in `0..=m`.
/// Common mistakes: passing the length `2^m` as `m`, or swapping `r` and `m`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `m`: `m` is not in `1..=6`.
/// - [`Error::InvalidInput`] `r`: `r > m`.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::rm_dimension;
/// // RM(1, 4): length 16, dimension 1 + 4.
/// assert_eq!(rm_dimension(1, 4)?, 5);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// - [`rm_generator`]: the rows counted here.
/// - [`rm_encode`]: encodes a message of this many bits.
/// - [`bch_dimension`](crate::bch_dimension): the dimension of a binary BCH code.
///
/// Reading aid: [Reed-Muller codes](https://en.wikipedia.org/wiki/Reed%E2%80%93Muller_code).
///
/// # References
/// - Method: `docs/methods/reed_muller.md#rm_dimension`.
pub fn rm_dimension(r: u32, m: u32) -> Result<u32, Error> {
    check_rm(r, m)?;
    let mut masks = [0u8; 64];
    let k = monomials(r, m, &mut masks);
    u32::try_from(k).map_err(|_| Error::Overflow { reason: "k" })
}

/// Builds the binary rows whose combinations make the Reed-Muller codewords. Use it to inspect
/// the code or calculate its weight distribution.
///
/// Writes the `k` generator rows of `RM(r, m)` to `rows[..k]` (zeros after); returns `k`.
///
/// # Usage
///
/// Use it for the generator matrix itself; to encode a message, [`rm_encode`] needs no buffer.
/// `m` in `1..=6`, `r` in `0..=m`; `rows` holds at least `k` words ([`rm_dimension`]).
/// Bit `j` of a row is coordinate `j`; rows are ordered by monomial degree.
/// Common mistakes: sizing `rows` by the length `2^m`, or reading bit 0 as the last coordinate.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `m`: `m` is not in `1..=6`; then `r`: `r > m`.
/// - [`Error::BufferTooSmall`] `rows`: `rows` has fewer than `k` entries.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::rm_generator;
/// let mut rows = [0u64; 4];
/// assert_eq!(rm_generator(1, 2, &mut rows)?, 3);
/// assert_eq!(rows, [0b1111, 0b1010, 0b1100, 0]);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// - [`rm_dimension`]: the number of rows `k`.
/// - [`rm_encode`]: the XOR of the rows chosen by a message.
/// - [`bch_generator`](crate::bch_generator): the generator polynomial of a binary BCH code.
///
/// Reading aid: [Reed-Muller codes](https://en.wikipedia.org/wiki/Reed%E2%80%93Muller_code).
///
/// # References
/// - Method: `docs/methods/reed_muller.md#rm_generator`.
pub fn rm_generator(r: u32, m: u32, rows: &mut [u64]) -> Result<usize, Error> {
    check_rm(r, m)?;
    let mut masks = [0u8; 64];
    let k = monomials(r, m, &mut masks);
    check_room("rows", rows, k)?;
    for (i, slot) in rows.iter_mut().enumerate() {
        *slot = match masks.get(i) {
            Some(&mask) if i < k => row_of(u32::from(mask), m),
            _ => 0,
        };
    }
    Ok(k)
}

/// Turns a binary message into a Reed-Muller codeword by combining generator rows. Use it to
/// protect data with the chosen code parameters.
///
/// Encodes `message` (bit `t` multiplies row `t`) into a codeword of `RM(r, m)`.
///
/// # Usage
///
/// Turns `k` message bits into a codeword of `2^m` bits (not systematic); [`rm_decode`] undoes it.
/// `m` in `1..=6`, `r` in `0..=m`; `message` below `2^k` ([`rm_dimension`]; any `u64` if `k = 64`).
/// Common mistakes: a message with bit `k` or higher set, or expecting the message bits to
/// appear unchanged in the codeword.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `m`: `m` is not in `1..=6`; then `r`: `r > m`.
/// - [`Error::InvalidInput`] `message`: `message >= 2^k`, when `k < 64`.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::rm_encode;
/// // Rows 0 and 1 of RM(1, 2): 0b1111 ^ 0b1010.
/// assert_eq!(rm_encode(1, 2, 0b011)?, 0b0101);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// - [`rm_decode`]: the inverse, with error correction.
/// - [`rm_generator`]: the rows that are combined.
/// - [`hamming_encode`](crate::hamming_encode): another binary code, correcting one error.
///
/// Reading aid: [Reed-Muller codes](https://en.wikipedia.org/wiki/Reed%E2%80%93Muller_code).
///
/// # References
/// - Method: `docs/methods/reed_muller.md#rm_encode`.
pub fn rm_encode(r: u32, m: u32, message: u64) -> Result<u64, Error> {
    check_rm(r, m)?;
    let mut masks = [0u8; 64];
    let k = monomials(r, m, &mut masks);
    if k < 64 && message >> k != 0 {
        return Err(invalid("message", "must be below 2^k"));
    }
    let mut word = 0u64;
    for (t, mask) in masks.iter().take(k).enumerate() {
        if (message >> t) & 1 == 1 {
            word ^= row_of(u32::from(*mask), m);
        }
    }
    Ok(word)
}

/// Recovers a Reed-Muller message by taking majority votes to repair bit errors. Use it within
/// the chosen code’s documented correction limit.
///
/// Reed's majority-logic decoder of `RM(r, m)`; corrects up to `2^(m-r-1) - 1` errors.
///
/// # Usage
///
/// Recovers codeword and message from a received word by majority votes; for a clean message to
/// codeword step use [`rm_encode`]. `m` in `1..=6`, `r` in `0..=m`; `word` below `2^(2^m)`.
/// Corrects every pattern of at most `2^(m-r-1) - 1` bit errors (none if `r >= m - 1`).
/// Common mistake: trusting a result beyond that radius; it can be a wrong codeword, so check
/// the `errors` field of the result.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `m`: `m` is not in `1..=6`; then `r`: `r > m`.
/// - [`Error::InvalidInput`] `word`: `word >= 2^(2^m)`, when `m < 6`.
/// - [`Error::DecodingFailure`]: a majority vote is tied.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{rm_decode, rm_encode};
/// // One flipped bit in a word of RM(1, 3).
/// let sent = rm_encode(1, 3, 0b1011)?;
/// let got = rm_decode(1, 3, sent ^ (1 << 5))?;
/// assert_eq!((got.codeword, got.message, got.errors), (sent, 0b1011, 1));
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// - [`rm_encode`]: the inverse map, from message to codeword.
/// - [`extended_hamming_decode`](crate::extended_hamming_decode): decoder of another binary code.
/// - [`bch_decode`](crate::bch_decode()): decoder of binary BCH codes.
///
/// Reading aid: [Reed-Muller codes](https://en.wikipedia.org/wiki/Reed%E2%80%93Muller_code).
///
/// # References
/// - Method: `docs/methods/reed_muller.md#rm_decode`.
/// - algorithm: `MacWilliams and Sloane 1977`, locator missing, not read.
pub fn rm_decode(r: u32, m: u32, word: u64) -> Result<BinaryDecoded, Error> {
    check_rm(r, m)?;
    if m < 6 && word >> (1u32 << m) != 0 {
        return Err(invalid("word", "must be below 2^(2^m)"));
    }
    let mut masks = [0u8; 64];
    let k = monomials(r, m, &mut masks);
    let mut w = word;
    let mut message = 0u64;
    let mut end = k;
    for s in (0..=r).rev() {
        let mut start = end;
        while start > 0 && masks.get(start - 1).is_some_and(|x| x.count_ones() == s) {
            start -= 1;
        }
        let mut adjust = 0u64;
        for t in start..end {
            let mask = u32::from(masks.get(t).copied().unwrap_or(0));
            let total = 1u32 << (m - s);
            let mut ones = 0u32;
            for base in 0..(1u32 << m) {
                if base & mask != 0 {
                    continue;
                }
                let mut vote = 0u64;
                let mut sub = mask;
                loop {
                    vote ^= (w >> (base | sub)) & 1;
                    if sub == 0 {
                        break;
                    }
                    sub = (sub - 1) & mask;
                }
                ones += u32::try_from(vote).unwrap_or(0);
            }
            if ones * 2 == total {
                return Err(Error::DecodingFailure);
            }
            if ones * 2 > total {
                message |= 1u64 << t;
                adjust ^= row_of(mask, m);
            }
        }
        w ^= adjust;
        end = start;
    }
    let codeword = rm_encode(r, m, message)?;
    Ok(BinaryDecoded {
        codeword,
        message,
        errors: (codeword ^ word).count_ones(),
    })
}

/// Finds the first-order Reed-Muller codeword closest to a received binary word. Use it when
/// every received bit is a definite zero or one.
///
/// Nearest-codeword hard decoder of `RM(1, m)` by a fast Hadamard transform.
///
/// # Usage
///
/// `m` is in `1..=6`; coordinate `j` is bit `j` of `word`. Returns the codeword
/// with least Hamming distance, choosing the smallest codeword integer on a tie.
/// Message bits follow [`rm_encode`]; `errors` is the Hamming distance.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `m` outside `1..=6`, then for `word` with bits
/// above the length `2^m` (every `u64` is valid for `m = 6`).
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::reed_muller::{rm_encode, rm1_decode_ml};
/// let sent = rm_encode(1, 3, 11)?;
/// assert_eq!(rm1_decode_ml(3, sent ^ 1)?.codeword, sent);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// [`rm1_decode_soft`] accepts signed reliability values; [`rm_decode`] uses majority votes.
///
/// Reading aid: [Fast Walsh-Hadamard transform](https://en.wikipedia.org/wiki/Fast_Walsh%E2%80%93Hadamard_transform).
///
/// # References
/// - Method: `docs/methods/reed_muller.md#rm1_decode_ml`.
/// - algorithm: `MacWilliams and Sloane 1977`, locator missing, not read.
pub fn rm1_decode_ml(m: u32, word: u64) -> Result<BinaryDecoded, Error> {
    check_rm(1, m)?;
    if m < 6 && word >> (1u32 << m) != 0 {
        return Err(invalid("word", "must be below 2^(2^m)"));
    }
    let mut scores = [0i64; 64];
    for (j, score) in scores.iter_mut().take(1usize << m).enumerate() {
        *score = if word & (1u64 << j) == 0 { 1 } else { -1 };
    }
    decode_transform(m, word, &mut scores)
}

/// Finds the first-order Reed-Muller codeword with the best score against signed bit
/// reliabilities. Use it when some received bits are more reliable than others.
///
/// Maximum-score soft decoder of `RM(1, m)` by a fast Hadamard transform.
///
/// # Usage
///
/// Supply `2^m` signed reliabilities, each of magnitude at most `2^20`.
/// Positive values favour bit zero. Maximizes `sum soft[j] * (-1)^codeword[j]`,
/// choosing the smallest codeword integer on a tie. Message bits follow [`rm_encode`].
/// `errors` counts differences from the hard word whose bits are set for negative values.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `m` outside `1..=6`, then for `soft` with an
/// incorrect length or an entry outside `-2^20..=2^20`.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::reed_muller::rm1_decode_soft;
/// assert_eq!(rm1_decode_soft(1, &[1, -1])?.codeword, 2);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// [`rm1_decode_ml`] accepts a hard word; [`rm_encode`] defines the message layout.
///
/// Reading aid: [Fast Walsh-Hadamard transform](https://en.wikipedia.org/wiki/Fast_Walsh%E2%80%93Hadamard_transform).
///
/// # References
/// - Method: `docs/methods/reed_muller.md#rm1_decode_soft`.
/// - algorithm: `MacWilliams and Sloane 1977`, locator missing, not read.
pub fn rm1_decode_soft(m: u32, soft: &[i32]) -> Result<BinaryDecoded, Error> {
    check_rm(1, m)?;
    if soft.len() != 1usize << m || soft.iter().any(|&x| !(-(1 << 20)..=1 << 20).contains(&x)) {
        return Err(invalid(
            "soft",
            "must have length 2^m and magnitude at most 2^20",
        ));
    }
    let mut scores = [0i64; 64];
    let mut word = 0;
    for (j, (&value, score)) in soft.iter().zip(scores.iter_mut()).enumerate() {
        *score = i64::from(value);
        if value < 0 {
            word |= 1u64 << j;
        }
    }
    decode_transform(m, word, &mut scores)
}

/// Transform and select the affine function with maximum correlation, then least word.
fn decode_transform(m: u32, word: u64, scores: &mut [i64; 64]) -> Result<BinaryDecoded, Error> {
    let overflow = Error::Overflow {
        reason: "Hadamard score",
    };
    let n = 1usize << m;
    for pass in 0..m {
        let half = 1usize << pass;
        for chunk in scores.chunks_exact_mut(2 * half).take(n / (2 * half)) {
            let (left, right) = chunk.split_at_mut(half);
            for (a, b) in left.iter_mut().zip(right) {
                let (x, y) = (*a, *b);
                *a = x.checked_add(y).ok_or(overflow)?;
                *b = x.checked_sub(y).ok_or(overflow)?;
            }
        }
    }
    let basis = core::array::from_fn::<_, 6, _>(|i| row_of(1u32 << i, m));
    let mask = if m == 6 { u64::MAX } else { (1u64 << n) - 1 };
    let mut best = BinaryDecoded {
        codeword: u64::MAX,
        message: 0,
        errors: 0,
    };
    let mut best_score = i64::MIN;
    for (u, &score) in scores.iter().take(n).enumerate() {
        let linear =
            basis.iter().enumerate().fold(
                0,
                |c, (i, &row)| {
                    if u & (1usize << i) == 0 { c } else { c ^ row }
                },
            );
        for constant in 0..=1 {
            let candidate = if constant == 0 { linear } else { linear ^ mask };
            let value = if constant == 0 {
                score
            } else {
                score.checked_neg().ok_or(overflow)?
            };
            if value > best_score || (value == best_score && candidate < best.codeword) {
                best_score = value;
                best.codeword = candidate;
                best.message = (u64::try_from(u).map_err(|_| overflow)? << 1) | constant;
            }
        }
    }
    best.errors = (best.codeword ^ word).count_ones();
    Ok(best)
}
