//! Bounds on the size `A_q(n, d)` of a code of length `n` and minimum distance `d` over an
//! alphabet of `q` symbols, the Hamming-sphere volume, and the Griesmer bound on the length of
//! a linear code.
//!
//! The specification is in `spec/bounds.yaml` and the tests are in `tests/bounds.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub fn sphere_volume(q: u32, n: u32, r: u32) -> Result<u128, Error>
//! pub fn singleton_bound(q: u32, n: u32, d: u32) -> Result<u128, Error>
//! pub fn hamming_bound(q: u32, n: u32, d: u32) -> Result<u128, Error>
//! pub fn gilbert_varshamov_bound(q: u32, n: u32, d: u32) -> Result<u128, Error>
//! pub fn plotkin_bound(n: u32, d: u32) -> Result<u128, Error>
//! pub fn griesmer_length(q: u32, k: u32, d: u64) -> Result<u64, Error>
//! ```
//!
//! Values (exact integers; `Error::Overflow` when a value does not fit the return type):
//!
//! ```text
//! sphere_volume            V_q(n, r) = sum_{i=0..=r} C(n, i) (q - 1)^i   (C(n, i) in u128)
//! singleton_bound          q^(n - d + 1)                                  (upper bound)
//! hamming_bound            floor(q^n / V_q(n, floor((d - 1) / 2)))         (upper bound)
//! gilbert_varshamov_bound  ceil(q^n / V_q(n, d - 1))                       (lower bound: a code
//!                          of this size exists)
//! plotkin_bound (q = 2)    d even, 2d > n: 2 floor(d / (2d - n)); d even, n = 2d: 4d;
//!                          d odd, 2d + 1 > n: 2 floor((d + 1) / (2d + 1 - n)); d odd,
//!                          n = 2d + 1: 4d + 4; else Error::NoValue (the bound needs n <= 2d
//!                          or n <= 2d + 1)
//! griesmer_length          sum_{i=0..k-1} ceil(d / q^i): the least length of a linear
//!                          [n, k, d] code over GF(q) allowed by the bound (a term is 1 once
//!                          q^i >= d; form q^i in u128 with saturation, so no q^i overflows)
//! ```
//!
//! `hamming_bound` and `gilbert_varshamov_bound` give `Overflow` when `q^n` is above
//! `u128::MAX` (checked first, after the inputs); `sphere_volume` when a term or the sum is.
//!
//! Inputs, checked first in the order of the arguments: `q >= 2` (else `InvalidInput` `"q"`);
//! `n >= 1` (`"n"`; not checked by `sphere_volume`, where `n = 0` is valid); `d` in `1..=n`
//! (`"d"`); `r <= n` (`"r"`); `k >= 1` (`"k"`); for `griesmer_length` `d >= 1` (`"d"`).
//! `plotkin_bound` checks `n` and `d` only.

use crate::error::{Error, invalid};

fn invalid_q(q: u32) -> Result<(), Error> {
    if q < 2 {
        Err(invalid("q", "must be at least 2"))
    } else {
        Ok(())
    }
}

fn invalid_n(n: u32) -> Result<(), Error> {
    if n == 0 {
        Err(invalid("n", "must be at least 1"))
    } else {
        Ok(())
    }
}

fn invalid_d(n: u32, d: u32) -> Result<(), Error> {
    if d == 0 || d > n {
        Err(invalid("d", "must be in 1..=n"))
    } else {
        Ok(())
    }
}

fn pow_checked(base: u128, exp: u32, reason: &'static str) -> Result<u128, Error> {
    let mut value = 1_u128;
    for _ in 0..exp {
        value = value.checked_mul(base).ok_or(Error::Overflow { reason })?;
    }
    Ok(value)
}

fn sphere_valid(q: u32, n: u32, r: u32) -> Result<u128, Error> {
    let mut choose = 1_u128;
    let mut q_term = 1_u128;
    let mut sum = 1_u128;
    for i in 1..=r {
        let numerator = u128::from(n - i + 1);
        let mut a = choose;
        let mut divisor = u128::from(i);
        while divisor != 0 {
            let rem = a % divisor;
            a = divisor;
            divisor = rem;
        }
        let common = a;
        choose = (choose / common)
            .checked_mul(numerator / (u128::from(i) / common))
            .ok_or(Error::Overflow {
                reason: "sphere volume",
            })?;
        q_term = q_term
            .checked_mul(u128::from(q - 1))
            .ok_or(Error::Overflow {
                reason: "sphere volume",
            })?;
        let term = choose.checked_mul(q_term).ok_or(Error::Overflow {
            reason: "sphere volume",
        })?;
        sum = sum.checked_add(term).ok_or(Error::Overflow {
            reason: "sphere volume",
        })?;
    }
    Ok(sum)
}

/// Counts the words that differ from a fixed word in at most a chosen number of positions. Use
/// it to calculate the size of an error neighborhood.
///
/// Returns the number of words within Hamming distance `r` of a word in an alphabet of size `q`.
///
/// # Usage
/// Use it to count a Hamming ball; for a limit on code size, use [`hamming_bound`].
/// `q >= 2` is the alphabet size, `n` the length in symbols (zero is valid) and `r` in `0..=n`
/// the radius in symbols. The result is exact and must fit `u128`.
/// Common mistake: passing the minimum distance `d` as `r`; the packing radius is `(d - 1) / 2`.
///
/// # Errors
/// `InvalidInput` for `q < 2` or `r > n`, and `Overflow` when a term or the sum does not fit `u128`.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::sphere_volume;
/// // The word itself and its 7 neighbours.
/// assert_eq!(sphere_volume(2, 7, 1)?, 8);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
/// - [`hamming_bound`]: divides `q^n` by this volume at radius `(d - 1) / 2`.
/// - [`gilbert_varshamov_bound`]: divides `q^n` by this volume at radius `d - 1`.
///
/// Reading aid: [Hamming distance](https://en.wikipedia.org/wiki/Hamming_distance).
///
/// # References
/// - Method: `docs/methods/bounds.md#sphere_volume`.
pub fn sphere_volume(q: u32, n: u32, r: u32) -> Result<u128, Error> {
    invalid_q(q)?;
    if r > n {
        return Err(invalid("r", "must be at most n"));
    }
    sphere_valid(q, n, r)
}

/// Calculates an upper limit on code size from word length and minimum distance. Use it for a
/// quick check on a proposed code.
///
/// Returns the Singleton upper bound `q^(n-d+1)` for `A_q(n,d)`.
///
/// # Usage
/// Use it for a quick upper limit on code size; compare [`hamming_bound`] and use the smaller.
/// `q >= 2` is the alphabet size, `n >= 1` the length in symbols and `d` in `1..=n` the minimum
/// Hamming distance.
/// It is an upper bound: a code of this size need not exist.
/// Common mistake: swapping `n` and `d`.
///
/// # Errors
/// `InvalidInput` for `q < 2`, `n = 0` or `d` outside `1..=n`, and `Overflow` when `q^(n-d+1)`
/// does not fit `u128`.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::singleton_bound;
/// assert_eq!(singleton_bound(2, 7, 3)?, 32);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
/// - [`hamming_bound`]: upper bound from sphere packing.
/// - [`plotkin_bound`]: binary upper bound for large `d`.
/// - [`gilbert_varshamov_bound`]: the lower bound.
///
/// Reading aid: [Singleton bound](https://en.wikipedia.org/wiki/Singleton_bound).
///
/// # References
/// - Method: `docs/methods/bounds.md#singleton_bound`.
/// - formula: `Singleton 1964`, locator missing, not read.
pub fn singleton_bound(q: u32, n: u32, d: u32) -> Result<u128, Error> {
    invalid_q(q)?;
    invalid_n(n)?;
    invalid_d(n, d)?;
    pow_checked(u128::from(q), n - d + 1, "bound")
}

/// Calculates an upper limit on code size by counting disjoint error neighborhoods. Use it to
/// check whether a proposed size can fit the required distance.
///
/// Returns the Hamming upper bound `floor(q^n / V_q(n, floor((d-1)/2)))`.
///
/// # Usage
/// Use it for the sphere-packing upper limit on code size; compare [`singleton_bound`].
/// `q >= 2` is the alphabet size, `n >= 1` the length in symbols and `d` in `1..=n` the minimum
/// Hamming distance.
/// It is an upper bound: a code of this size need not exist.
/// Common mistakes: reading it as an achievable size, or passing the number of errors as `d`.
///
/// # Errors
/// `InvalidInput` for `q < 2`, `n = 0` or `d` outside `1..=n`, and `Overflow` when `q^n` does
/// not fit `u128`.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::hamming_bound;
/// // Met by the [7, 4, 3] Hamming code.
/// assert_eq!(hamming_bound(2, 7, 3)?, 16);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
/// - [`singleton_bound`]: another upper bound, `q^(n-d+1)`.
/// - [`plotkin_bound`]: binary upper bound for large `d`.
/// - [`gilbert_varshamov_bound`]: the lower bound.
/// - [`sphere_volume`]: the divisor used here.
///
/// Reading aid: [Hamming bound](https://en.wikipedia.org/wiki/Hamming_bound).
///
/// # References
/// - Method: `docs/methods/bounds.md#hamming_bound`.
/// - formula: `Hamming 1950`, locator missing, not read.
/// - see-also: `MacWilliams and Sloane 1977`, locator missing, not read.
pub fn hamming_bound(q: u32, n: u32, d: u32) -> Result<u128, Error> {
    invalid_q(q)?;
    invalid_n(n)?;
    invalid_d(n, d)?;
    let words = pow_checked(u128::from(q), n, "bound")?;
    Ok(words / sphere_valid(q, n, (d - 1) / 2)?)
}

/// Calculates a lower bound on the size achievable by some code with the chosen distance. Use
/// it to compare existence guarantees with upper size limits.
///
/// Returns the Gilbert–Varshamov lower bound `ceil(q^n / V_q(n,d-1))`.
///
/// # Usage
/// Use it for a code size that is guaranteed to exist; for upper limits use [`hamming_bound`].
/// `q >= 2` is the alphabet size, `n >= 1` the length in symbols and `d` in `1..=n` the minimum
/// Hamming distance.
/// Common mistake: reading it as the largest size; larger codes may exist.
///
/// # Errors
/// `InvalidInput` for `q < 2`, `n = 0` or `d` outside `1..=n`, and `Overflow` when `q^n` does
/// not fit `u128`.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::gilbert_varshamov_bound;
/// assert_eq!(gilbert_varshamov_bound(2, 7, 3)?, 5);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
/// - [`hamming_bound`]: upper bound from sphere packing.
/// - [`singleton_bound`]: upper bound `q^(n-d+1)`.
/// - [`sphere_volume`]: the divisor used here.
///
/// Reading aid: [Gilbert-Varshamov bound](https://en.wikipedia.org/wiki/Gilbert%E2%80%93Varshamov_bound).
///
/// # References
/// - Method: `docs/methods/bounds.md#gilbert_varshamov_bound`.
/// - formula: `Gilbert 1952`, locator missing, not read.
pub fn gilbert_varshamov_bound(q: u32, n: u32, d: u32) -> Result<u128, Error> {
    invalid_q(q)?;
    invalid_n(n)?;
    invalid_d(n, d)?;
    let words = pow_checked(u128::from(q), n, "bound")?;
    let volume = sphere_valid(q, n, d - 1)?;
    Ok(words / volume + u128::from(words % volume != 0))
}

/// Calculates the supported upper bound on the size of a binary code. Use it to compare code-
/// size limits for the documented distance cases.
///
/// Returns the binary Plotkin bound in its four stated parameter cases.
///
/// # Usage
/// Use it as an upper limit on binary code size when `d` is large; otherwise use [`hamming_bound`].
/// `n >= 1` is the length in bits and `d` in `1..=n` the minimum Hamming distance.
/// It applies only when `n <= 2d` (`d` even) or `n <= 2d + 1` (`d` odd).
/// Common mistakes: using it for a non-binary alphabet, or for a small `d`.
///
/// # Errors
/// `InvalidInput` for `n = 0` or `d` outside `1..=n`, `NoValue` outside the four Plotkin cases,
/// and `Overflow` when `d` is even and `2d` does not fit `u32`.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::plotkin_bound;
/// assert_eq!(plotkin_bound(7, 4)?, 8);
/// assert!(plotkin_bound(7, 2).is_err());
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
/// - [`hamming_bound`]: upper bound for any `q` and `d`.
/// - [`singleton_bound`]: upper bound `q^(n-d+1)`.
/// - [`gilbert_varshamov_bound`]: the lower bound.
///
/// Reading aid: [Plotkin bound](https://en.wikipedia.org/wiki/Plotkin_bound).
///
/// # References
/// - Method: `docs/methods/bounds.md#plotkin_bound`.
/// - formula: `Plotkin 1960`, locator missing, not read.
pub fn plotkin_bound(n: u32, d: u32) -> Result<u128, Error> {
    invalid_n(n)?;
    invalid_d(n, d)?;
    let (numerator, denominator) = if d % 2 == 0
        && n < d
            .checked_mul(2)
            .ok_or(Error::Overflow { reason: "bound" })?
    {
        (u128::from(d), u128::from(2 * d - n))
    } else if d % 2 == 0 && n == 2 * d {
        return Ok(u128::from(4_u32) * u128::from(d));
    } else if d % 2 == 1 && n < 2 * d + 1 {
        (u128::from(d + 1), u128::from(2 * d + 1 - n))
    } else if d % 2 == 1 && n == 2 * d + 1 {
        return Ok(u128::from(4_u32) * u128::from(d) + 4);
    } else {
        return Err(Error::NoValue {
            reason: "Plotkin bound condition does not hold",
        });
    };
    Ok(2 * (numerator / denominator))
}

/// Calculates a lower limit on the length of a linear code. Use it to check how many symbols
/// the chosen message dimension and distance require.
///
/// Returns the Griesmer lower bound on length, `sum ceil(d/q^i)`, for a linear code.
///
/// The loop stops at the first term `q^i >= d`. Each remaining term is 1, so the rest of the sum
/// is a count and a large `k` costs no more time than a small one.
///
/// # Usage
/// Use it for the least length of a linear `[n, k, d]` code; for code size at a fixed length, use
/// [`singleton_bound`] or [`hamming_bound`]. `q >= 2` is the field size, `k >= 1` the dimension in
/// symbols and `d >= 1` the minimum Hamming distance.
/// It is a lower bound: a code of this length need not exist.
/// Common mistakes: passing a length `n` or a code size `q^k` in place of `k`.
///
/// # Errors
/// `InvalidInput` for `q < 2`, `k = 0` or `d = 0`, and `Overflow` when the sum does not fit `u64`.
///
/// # Examples
/// ```
/// use ricemath_finite_fields_codes::griesmer_length;
/// // 3 + 2 + 1 + 1.
/// assert_eq!(griesmer_length(2, 4, 3)?, 7);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
/// - [`singleton_bound`]: upper bound on size at a given length.
/// - [`hamming_bound`]: sphere-packing upper bound on size.
///
/// Reading aid: [Griesmer bound](https://en.wikipedia.org/wiki/Griesmer_bound).
///
/// # References
/// - Method: `docs/methods/bounds.md#griesmer_length`.
/// - formula: `Griesmer 1960`, locator missing, not read.
pub fn griesmer_length(q: u32, k: u32, d: u64) -> Result<u64, Error> {
    invalid_q(q)?;
    if k == 0 {
        return Err(invalid("k", "must be at least 1"));
    }
    if d == 0 {
        return Err(invalid("d", "must be at least 1"));
    }
    let distance = u128::from(d);
    let mut power = 1_u128;
    let mut total = 0_u128;
    // Once q^i >= d every remaining term ceil(d / q^i) is exactly 1, so the rest of the
    // sum is the count of remaining terms. This keeps the loop short for a large k.
    for i in 0..k {
        if power >= distance {
            let remaining = u128::from(k - i);
            total = total
                .checked_add(remaining)
                .ok_or(Error::Overflow { reason: "length" })?;
            break;
        }
        total = total
            .checked_add(distance / power + u128::from(distance % power != 0))
            .ok_or(Error::Overflow { reason: "length" })?;
        power = power.saturating_mul(u128::from(q));
    }
    u64::try_from(total).map_err(|_| Error::Overflow { reason: "length" })
}
