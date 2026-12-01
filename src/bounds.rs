//! Bounds on the size `A_q(n, d)` of a code of length `n` and minimum distance `d` over an
//! alphabet of `q` symbols, the Hamming-sphere volume, and the Griesmer bound on the length of
//! a linear code.
//!
//! Status: implemented. Row `CODE-SIZE-BOUNDS` writes this module and its test file
//! `tests/bounds.rs`, and sets `status: implemented` in `spec/bounds.yaml`.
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

/// Returns the number of words within Hamming distance `r` of a word in an alphabet of size `q`.
///
/// `q` must be at least two and `r` at most `n`; `n` may be zero. The exact result must fit `u128`.
///
/// # Errors
/// Returns `InvalidInput` for invalid `q` or `r`, and `Overflow` when an intermediate or result does not fit.
///
/// # Example
/// ```
/// assert_eq!(ricemath_finite_fields_codes::bounds::sphere_volume(2, 7, 1).unwrap(), 8);
/// ```
pub fn sphere_volume(q: u32, n: u32, r: u32) -> Result<u128, Error> {
    invalid_q(q)?;
    if r > n {
        return Err(invalid("r", "must be at most n"));
    }
    sphere_valid(q, n, r)
}

/// Returns the Singleton upper bound `q^(n-d+1)` for `A_q(n,d)`.
///
/// `q` must be at least two, `n` at least one, and `d` in `1..=n`.
///
/// # Errors
/// Returns `InvalidInput` for an invalid argument and `Overflow` when the result does not fit `u128`.
///
/// # Example
/// ```
/// assert_eq!(ricemath_finite_fields_codes::bounds::singleton_bound(2, 7, 3).unwrap(), 32);
/// ```
pub fn singleton_bound(q: u32, n: u32, d: u32) -> Result<u128, Error> {
    invalid_q(q)?;
    invalid_n(n)?;
    invalid_d(n, d)?;
    pow_checked(u128::from(q), n - d + 1, "bound")
}

/// Returns the Hamming upper bound `floor(q^n / V_q(n, floor((d-1)/2)))`.
///
/// `q` must be at least two, `n` at least one, and `d` in `1..=n`.
///
/// # Errors
/// Returns `InvalidInput` for an invalid argument and `Overflow` when `q^n` or the sphere volume does not fit.
///
/// # Example
/// ```
/// assert_eq!(ricemath_finite_fields_codes::bounds::hamming_bound(2, 7, 3).unwrap(), 16);
/// ```
pub fn hamming_bound(q: u32, n: u32, d: u32) -> Result<u128, Error> {
    invalid_q(q)?;
    invalid_n(n)?;
    invalid_d(n, d)?;
    let words = pow_checked(u128::from(q), n, "bound")?;
    Ok(words / sphere_valid(q, n, (d - 1) / 2)?)
}

/// Returns the Gilbert–Varshamov lower bound `ceil(q^n / V_q(n,d-1))`.
///
/// `q` must be at least two, `n` at least one, and `d` in `1..=n`.
///
/// # Errors
/// Returns `InvalidInput` for an invalid argument and `Overflow` when `q^n` or the sphere volume does not fit.
///
/// # Example
/// ```
/// assert_eq!(ricemath_finite_fields_codes::bounds::gilbert_varshamov_bound(2, 7, 3).unwrap(), 5);
/// ```
pub fn gilbert_varshamov_bound(q: u32, n: u32, d: u32) -> Result<u128, Error> {
    invalid_q(q)?;
    invalid_n(n)?;
    invalid_d(n, d)?;
    let words = pow_checked(u128::from(q), n, "bound")?;
    let volume = sphere_valid(q, n, d - 1)?;
    Ok(words / volume + u128::from(words % volume != 0))
}

/// Returns the binary Plotkin bound in its four stated parameter cases.
///
/// `n` must be at least one and `d` in `1..=n`.
///
/// # Errors
/// Returns `InvalidInput` for an invalid argument and `NoValue` outside the four Plotkin cases.
///
/// # Example
/// ```
/// assert_eq!(ricemath_finite_fields_codes::bounds::plotkin_bound(7, 4).unwrap(), 8);
/// ```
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

/// Returns the Griesmer lower bound on length, `sum ceil(d/q^i)`, for a linear code.
///
/// `q` and `k` must be at least two and one respectively, and `d` at least one.
///
/// # Errors
/// Returns `InvalidInput` for an invalid argument and `Overflow` when the sum does not fit `u64`.
///
/// # Example
/// ```
/// assert_eq!(ricemath_finite_fields_codes::bounds::griesmer_length(2, 4, 3).unwrap(), 7);
/// ```
pub fn griesmer_length(q: u32, k: u32, d: u64) -> Result<u64, Error> {
    invalid_q(q)?;
    if k == 0 {
        return Err(invalid("k", "must be at least 1"));
    }
    if d == 0 {
        return Err(invalid("d", "must be at least 1"));
    }
    let mut power = 1_u128;
    let mut total = 0_u128;
    for _ in 0..k {
        let distance = u128::from(d);
        total = total
            .checked_add(distance / power + u128::from(distance % power != 0))
            .ok_or(Error::Overflow { reason: "length" })?;
        power = power.saturating_mul(u128::from(q));
    }
    u64::try_from(total).map_err(|_| Error::Overflow { reason: "length" })
}
