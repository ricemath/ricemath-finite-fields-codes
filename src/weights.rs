//! The weight distribution of a linear code over GF(p), the Krawtchouk polynomials and the
//! `MacWilliams` identity (the weight distribution of the dual code).
//!
//! The specification is in `spec/weights.yaml` and the tests are in `tests/weights.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub fn weight_distribution(field: Fp, n: usize, k: usize, generator: &[u32], out: &mut [u64]) -> Result<(), Error>
//! pub fn krawtchouk(q: u32, n: u32, j: u32, x: u32) -> Result<i128, Error>
//! pub fn macwilliams(q: u32, n: usize, k: u32, a: &[u64], out: &mut [u64]) -> Result<(), Error>
//! ```
//!
//! `weight_distribution`: `generator` is the `k x n` matrix, row-major; `out[w]` (`w = 0..=n`)
//! is the number of the `p^k` messages `u` whose codeword `u G` has Hamming weight `w` (a
//! matrix of rank below `k` counts each codeword `p^(k - rank)` times); `out[n+1..]` is set to
//! 0. Enumerate the messages in any order (for example as base-p counters, adding a row of `G`
//! to the codeword at each step).
//!
//! `krawtchouk`: `K_j(x) = sum_s (-1)^s (q-1)^(j-s) C(x, s) C(n-x, j-s)`, the sum over
//! `s = max(0, j - (n - x)) ..= min(j, x)` ascending, each term and each partial sum in `i128`
//! with checked operations (`Error::Overflow` on any overflow).
//!
//! `macwilliams`: `out[j] = q^-k sum_{i=0..=n} a[i] K_j(i)` (`j = 0..=n`; `out[n+1..]` zero).
//! The sum runs ascending in `i` with checked `i128` products and partial sums; `Overflow` when
//! a `K`, a product or a partial sum overflows, or a result is above `u64::MAX`; `InvalidInput`
//! `"a"` when a sum is negative or not a multiple of `q^k` (then `a` is not the distribution
//! of a linear code). `q` need not be prime.
//!
//! Inputs, checked first in the order of the arguments: `n` in `1..=64` (`weight_distribution`)
//! or `n <= 64` (`krawtchouk`, `macwilliams`; else `InvalidInput` `"n"`); `k` in `1..=n` and
//! `p^k <= 2^24` (`"k"`); `generator` exactly `k n` entries, each below `p` (`"generator"`);
//! `q >= 2` (`"q"`, checked before `n`); `j <= n` (`"j"`), `x <= n` (`"x"`); `a` exactly
//! `n + 1` entries with the sum `q^k` (sum and power in `u128`; an overflow of either is
//! `InvalidInput` `"a"`); `out` at least `n + 1` entries (`BufferTooSmall` `"out"`).

use crate::error::{Error, check_room, invalid};
use crate::field::Fp;

const OVERFLOW: Error = Error::Overflow {
    reason: "weight arithmetic",
};

/// Counts codewords according to their number of nonzero symbols by enumerating messages. Use
/// it to study a small code given by a generator matrix.
///
/// Counts messages by the Hamming weight of their codeword over `field`.
/// Requires `1 <= k <= n <= 64`, at most `2^24` messages and `k*n` generator
/// entries below the modulus. Clears every output entry beyond weight `n`.
///
/// # Usage
///
/// Counts codeword weights by enumerating all `p^k` messages. For a high-rate code, enumerate the
/// dual and apply [`macwilliams`]. `1 <= k <= n <= 64` (symbols), `p^k <= 2^24`; `generator` is
/// `k*n` entries below `p`, row-major; `out` holds at least `n + 1` counts (index = weight).
/// Common mistakes: a column-major matrix, or rows of rank below `k` (each codeword is then
/// counted `p^(k - rank)` times).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `n`, `k` (also `p^k > 2^24`) or `generator`, checked in that order.
/// - [`Error::BufferTooSmall`] `out`: fewer than `n + 1` entries.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{weight_distribution, Fp};
/// // The [3, 2] even-weight code over GF(2).
/// let mut out = [0; 4];
/// weight_distribution(Fp::new(2)?, 3, 2, &[1, 1, 0, 0, 1, 1], &mut out)?;
/// assert_eq!(out, [1, 0, 3, 0]);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// - [`macwilliams`]: the distribution of the dual code from this one.
/// - [`krawtchouk`]: the coefficients of that transform.
///
/// Reading aid: [Weight enumerators](https://en.wikipedia.org/wiki/Enumerator_polynomial).
///
/// # References
/// - Method: `docs/methods/weights.md#weight_distribution`.
pub fn weight_distribution(
    field: Fp,
    n: usize,
    k: usize,
    generator: &[u32],
    out: &mut [u64],
) -> Result<(), Error> {
    if !(1..=64).contains(&n) {
        return Err(invalid("n", "must be in 1..=64"));
    }
    if k == 0 || k > n {
        return Err(invalid("k", "must be in 1..=n"));
    }
    let messages = u32::try_from(k)
        .ok()
        .and_then(|k| field.modulus().checked_pow(k))
        .filter(|&v| v <= 1 << 24)
        .ok_or_else(|| invalid("k", "too many messages"))?;
    if generator.len() != k * n || generator.iter().any(|&v| v >= field.modulus()) {
        return Err(invalid("generator", "must have k*n entries below p"));
    }
    check_room("out", out, n + 1)?;
    out.fill(0);
    let mut digits = [0_u32; 64];
    let mut word = [0_u32; 64];
    for _ in 0..messages {
        let weight = word.iter().take(n).filter(|&&v| v != 0).count();
        if let Some(count) = out.get_mut(weight) {
            *count = count.checked_add(1).ok_or(OVERFLOW)?;
        }
        for (digit, row) in digits.iter_mut().zip(generator.chunks_exact(n)) {
            for (v, &g) in word.iter_mut().zip(row) {
                *v = field.add(*v, g);
            }
            *digit = digit.checked_add(1).ok_or(OVERFLOW)?;
            if *digit < field.modulus() {
                break;
            }
            *digit = 0;
        }
    }
    Ok(())
}

fn choose(n: u32, k: u32) -> Result<i128, Error> {
    let mut value = 1_i128;
    for i in 0..k.min(n - k) {
        value = value.checked_mul(i128::from(n - i)).ok_or(OVERFLOW)? / i128::from(i + 1);
    }
    Ok(value)
}

/// Calculates a Krawtchouk polynomial value from word length, alphabet size and weight. Use it
/// when studying or transforming code weight distributions.
///
/// Evaluates `K_j(x) = sum_s (-1)^s (q-1)^(j-s) C(x,s) C(n-x,j-s)`.
/// Requires `q >= 2`, `n <= 64`, `j <= n` and `x <= n`.
///
/// # Usage
///
/// One Krawtchouk value, for transforms and bounds you build yourself; to transform a whole
/// weight distribution use [`macwilliams`]. `q >= 2` (alphabet size, need not be prime),
/// `n <= 64`, degree `j <= n`, point `x <= n`.
/// Common mistakes: swapping `j` and `x`, or passing `q - 1` as `q`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `q`, `n`, `j` or `x`: the first one outside the ranges above.
/// - [`Error::Overflow`]: a term or partial sum exceeds `i128`.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::krawtchouk;
/// // K_0 is 1; K_1(x) = (q - 1) n - q x.
/// assert_eq!(krawtchouk(2, 7, 0, 3)?, 1);
/// assert_eq!(krawtchouk(2, 7, 1, 3)?, 1);
/// assert_eq!(krawtchouk(2, 7, 3, 0)?, 35);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// - [`macwilliams`]: the transform that sums these values.
/// - [`sphere_volume`](crate::sphere_volume): another counting quantity over the same `q`, `n`.
///
/// Reading aid: [Krawtchouk polynomials](https://en.wikipedia.org/wiki/Kravchuk_polynomials).
///
/// # References
/// - Method: `docs/methods/weights.md#krawtchouk`.
pub fn krawtchouk(q: u32, n: u32, j: u32, x: u32) -> Result<i128, Error> {
    if q < 2 {
        return Err(invalid("q", "must be at least 2"));
    }
    if n > 64 {
        return Err(invalid("n", "must be at most 64"));
    }
    if j > n {
        return Err(invalid("j", "must be at most n"));
    }
    if x > n {
        return Err(invalid("x", "must be at most n"));
    }
    let mut sum = 0_i128;
    for s in j.saturating_sub(n - x)..=j.min(x) {
        let term = i128::from(q - 1)
            .checked_pow(j - s)
            .and_then(|v| v.checked_mul(choose(x, s).ok()?))
            .and_then(|v| v.checked_mul(choose(n - x, j - s).ok()?))
            .ok_or(OVERFLOW)?;
        sum = if s % 2 == 0 {
            sum.checked_add(term)
        } else {
            sum.checked_sub(term)
        }
        .ok_or(OVERFLOW)?;
    }
    Ok(sum)
}

/// Transforms a code’s weight counts into the corresponding counts for its dual. Use it when
/// the original distribution is easier to obtain than the dual’s.
///
/// Transforms a weight distribution to `out[j] = sum_i a[i] K_j(i) / q^k`.
/// Requires `q >= 2`, `n <= 64` and exactly `n+1` counts summing to `q^k`.
/// The alphabet size need not be prime. Clears output beyond weight `n`.
///
/// # Usage
///
/// Gets the dual code's weight distribution without enumerating the dual; for the distribution of
/// a generator matrix use [`weight_distribution`]. `q >= 2`, `n <= 64`, `k` the dimension of the
/// code of `a`; `a` has `n + 1` counts with sum `q^k`; `out` holds at least `n + 1` entries.
/// Common mistakes: passing the dual dimension `n - k` as `k`, or trimming trailing zeros of `a`.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `q`, `n` or `a`: `a` has the wrong length or sum, or a transformed
///   count is negative or not an integer.
/// - [`Error::BufferTooSmall`] `out`: fewer than `n + 1` entries.
/// - [`Error::Overflow`]: `i128` arithmetic overflows, or a count exceeds `u64`.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::macwilliams;
/// // The dual of the [3, 2] even-weight code is the repetition code.
/// let mut dual = [0; 4];
/// macwilliams(2, 3, 2, &[1, 0, 3, 0], &mut dual)?;
/// assert_eq!(dual, [1, 0, 0, 1]);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// - [`weight_distribution`]: makes the input `a` from a generator matrix.
/// - [`krawtchouk`]: one coefficient of the transform.
///
/// Reading aid: [MacWilliams transform](https://en.wikipedia.org/wiki/Enumerator_polynomial).
///
/// # References
/// - Method: `docs/methods/weights.md#macwilliams`.
/// - formula: `MacWilliams and Sloane 1977`, locator missing, not read.
pub fn macwilliams(q: u32, n: usize, k: u32, a: &[u64], out: &mut [u64]) -> Result<(), Error> {
    if q < 2 {
        return Err(invalid("q", "must be at least 2"));
    }
    if n > 64 {
        return Err(invalid("n", "must be at most 64"));
    }
    let bad_a = || invalid("a", "must be a distribution of size q^k");
    if a.len() != n + 1 {
        return Err(bad_a());
    }
    let size = u128::from(q).checked_pow(k).ok_or_else(bad_a)?;
    let total = a
        .iter()
        .try_fold(0_u128, |v, &a| v.checked_add(u128::from(a)))
        .ok_or_else(bad_a)?;
    if total != size {
        return Err(bad_a());
    }
    check_room("out", out, n + 1)?;
    let divisor = i128::try_from(size).map_err(|_| OVERFLOW)?;
    let degree = u32::try_from(n).map_err(|_| OVERFLOW)?;
    out.fill(0);
    for (j, result) in out.iter_mut().take(n + 1).enumerate() {
        let j = u32::try_from(j).map_err(|_| OVERFLOW)?;
        let mut sum = 0_i128;
        for (i, &count) in a.iter().enumerate() {
            let i = u32::try_from(i).map_err(|_| OVERFLOW)?;
            let term = i128::from(count)
                .checked_mul(krawtchouk(q, degree, j, i)?)
                .ok_or(OVERFLOW)?;
            sum = sum.checked_add(term).ok_or(OVERFLOW)?;
        }
        if sum < 0 || sum % divisor != 0 {
            return Err(bad_a());
        }
        *result = u64::try_from(sum / divisor).map_err(|_| OVERFLOW)?;
    }
    Ok(())
}
