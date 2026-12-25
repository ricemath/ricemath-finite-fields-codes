//! Irreducible and primitive polynomials over GF(p): the tests, the order of `x`, and the
//! first such polynomial of a degree.
//!
//! The specification is in `spec/irreducible.yaml` and the tests are in `tests/irreducible.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub fn is_irreducible(field: Fp, f: &[u32]) -> Result<bool, Error>
//! pub fn order_of_x(field: Fp, f: &[u32]) -> Result<u64, Error>
//! pub fn is_primitive(field: Fp, f: &[u32]) -> Result<bool, Error>
//! pub fn first_irreducible(field: Fp, m: usize, out: &mut [u32]) -> Result<usize, Error>
//! pub fn first_primitive(field: Fp, m: usize, out: &mut [u32]) -> Result<usize, Error>
//! ```
//!
//! Inputs, checked first (helpers `crate::poly::check_poly`, `crate::error::invalid`): `f`
//! every coefficient below `p`, degree `1..=MAX_DEGREE` (else `InvalidInput` `"f"`; `f` need
//! not be monic: the tests use `f / lead(f)`); `m` in `1..=MAX_DEGREE` (`"m"`); `out` at least
//! `m + 1` entries (`BufferTooSmall` `"out"`; the functions return `m + 1` and zero `out[m+1..]`).
//!
//! Method (use `crate::poly::{Buf, pow_mod_buf, sub_buf, gcd_buf, monic_buf}` and the
//! crate-internal `crate::field::{distinct_prime_factors, MAX_PRIME_FACTORS}`):
//!
//! ```text
//! is_irreducible (Rabin): n = deg f, F = f monic, h_k = x^(p^k) mod F, computed as h_0 = x mod F
//!     and h_k = h_(k-1)^p mod F (pow_mod with e = p; no p^k is formed). f is irreducible
//!     exactly when h_n = x mod F and gcd(h_(n/q) - x, F) = 1 for each prime q dividing n.
//! order_of_x: f(0) = 0 -> InvalidInput "f"; not irreducible -> InvalidInput "f";
//!     N = p^m - 1 above u64::MAX (checked_pow) -> Overflow; else e = N, and for each prime q of
//!     N: while q | e and x^(e/q) = 1 mod F: e = e / q. Return e.
//! is_primitive: f(0) = 0 or not irreducible -> false; p^m - 1 above u64::MAX -> Overflow;
//!     else order_of_x(f) = p^m - 1. (Degree 1: x + c is primitive when -c is a primitive root.)
//! first_irreducible / first_primitive: the first monic f = x^m + sum_{i<m} c_i x^i of degree m
//!     that passes the test, in this order: first by the height h = max_i c_i (h = 0, 1, ...,
//!     p - 1), then, within one height, by the integer N = sum c_i p^i (that is, count the
//!     digit vectors (c_0, ..., c_(m-1)) in base h + 1 with c_(m-1) most significant and keep
//!     those with max c_i = h). For p = 2 this is the plain order N = 0, 1, 2, ... A plain
//!     N order for a large p tests all p constants first (x^4 + c is never irreducible when
//!     p = 3 mod 4), so it does not end in time.
//!     first_primitive gives Overflow when p^m - 1 is above u64::MAX, before the search.
//! ```

use crate::error::{Error, check_room, invalid};
use crate::field::{Fp, MAX_PRIME_FACTORS, distinct_prime_factors};
use crate::poly::{Buf, check_nonzero, gcd_buf, monic_buf, pow_mod_buf, sub_buf};
use crate::types::MAX_DEGREE;

fn checked_f(field: Fp, f: &[u32]) -> Result<Buf, Error> {
    let f = check_nonzero("f", field, f)?;
    if f.len() < 2 {
        return Err(invalid("f", "degree must be at least 1"));
    }
    Ok(monic_buf(field, &f))
}

fn rabin(field: Fp, f: &Buf) -> Result<bool, Error> {
    let n = f.len() - 1;
    let mut primes = [0; MAX_PRIME_FACTORS];
    let count = distinct_prime_factors(u64::try_from(n).map_err(|_| overflow())?, &mut primes);
    let x = pow_mod_buf(field, &Buf::from_slice(&[0, 1]), 1, f)?;
    let mut h = x;
    for k in 1..=n {
        h = pow_mod_buf(field, &h, u64::from(field.modulus()), f)?;
        for &q in primes.iter().take(count) {
            if k == n / usize::try_from(q).map_err(|_| overflow())?
                && gcd_buf(field, &sub_buf(field, &h, &x), f) != Buf::constant(1)
            {
                return Ok(false);
            }
        }
    }
    Ok(h == x)
}

fn overflow() -> Error {
    Error::Overflow {
        reason: "p^m - 1 exceeds u64",
    }
}

fn group_size(field: Fp, m: usize) -> Result<u64, Error> {
    let m = u32::try_from(m).map_err(|_| overflow())?;
    let power = u128::from(field.modulus())
        .checked_pow(m)
        .ok_or_else(overflow)?;
    u64::try_from(power - 1).map_err(|_| overflow())
}

fn order(field: Fp, f: &Buf, mut e: u64) -> Result<u64, Error> {
    let mut primes = [0; MAX_PRIME_FACTORS];
    let count = distinct_prime_factors(e, &mut primes);
    let x = Buf::from_slice(&[0, 1]);
    for &q in primes.iter().take(count) {
        while e % q == 0 && pow_mod_buf(field, &x, e / q, f)? == Buf::constant(1) {
            e /= q;
        }
    }
    Ok(e)
}

/// Checks whether a polynomial can split into smaller polynomial factors over the field. Use it
/// before choosing an extension-field modulus.
///
/// Whether `f` is irreducible over `field`, by Rabin's test; scaling does not matter.
///
/// # Usage
///
/// Use this to test a given polynomial; use [`first_irreducible`] to construct one
/// or [`is_primitive`] to also require a generator. `f` is lowest degree first,
/// with coefficients below `field.modulus()` and degree `1..=MAX_DEGREE`.
/// Scaling and trailing zeros do not change the answer. Zero and constant
/// polynomials are invalid inputs, rather than tests returning `false`.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `f` has a coefficient at least `p`, degree above
/// [`MAX_DEGREE`], or degree below one (including the zero polynomial).
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, is_irreducible};
/// assert_eq!(is_irreducible(Fp::new(2).unwrap(), &[1, 1, 1]).unwrap(), true);
/// ```
///
/// # See also
///
/// [`first_irreducible`] constructs a polynomial; [`is_primitive`] also tests the order of `x`.
///
/// Reading aid: [Irreducible polynomials](https://en.wikipedia.org/wiki/Irreducible_polynomial).
///
/// # References
/// - Method: `docs/methods/irreducible.md#is_irreducible`.
/// - algorithm: `Rabin 1980`, locator missing, not read.
/// - see-also: `von zur Gathen and Gerhard 2013`, locator missing, not read.
pub fn is_irreducible(field: Fp, f: &[u32]) -> Result<bool, Error> {
    rabin(field, &checked_f(field, f)?)
}

/// Finds how many multiplications by the variable return to one modulo a polynomial. Use it to
/// check a polynomial’s multiplicative cycle.
///
/// The least positive `e` with `x^e = 1 mod f`.
///
/// # Usage
///
/// Use this for the multiplicative order of the residue of `x`; use [`is_primitive`]
/// if only maximal order matters. `f` is lowest degree first, with coefficients below
/// `field.modulus()`, degree `1..=MAX_DEGREE`, irreducible, and with nonzero constant
/// coefficient. Scaling and trailing zeros are allowed. Here `m` is the degree of
/// `f`; `p^m - 1` must fit `u64`. An irreducible `f = x` is still invalid because
/// its residue of `x` is zero and has no multiplicative order.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `f` has a coefficient at least `p`, degree outside
/// `1..=MAX_DEGREE`, is reducible, or has zero constant coefficient;
/// [`Error::Overflow`] if `p^m - 1` exceeds `u64::MAX`.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, order_of_x};
/// assert_eq!(order_of_x(Fp::new(2).unwrap(), &[1, 1, 1]).unwrap(), 3);
/// ```
///
/// # See also
///
/// [`is_primitive`] tests maximal order; [`is_irreducible`] checks irreducibility alone.
///
/// Reading aid: [Multiplicative order](https://en.wikipedia.org/wiki/Multiplicative_order).
///
/// # References
/// - Method: `docs/methods/irreducible.md#order_of_x`.
/// - algorithm: `Lidl and Niederreiter 1997`, locator missing, not read.
pub fn order_of_x(field: Fp, f: &[u32]) -> Result<u64, Error> {
    let f = checked_f(field, f)?;
    if f.coeff(0) == 0 || !rabin(field, &f)? {
        return Err(invalid(
            "f",
            "must be irreducible with nonzero constant coefficient",
        ));
    }
    order(field, &f, group_size(field, f.len() - 1)?)
}

/// Checks whether a polynomial defines a field in which powers of the variable visit every
/// nonzero element. Use it to test a candidate generator polynomial.
///
/// Whether `f` is irreducible and `x` has order `p^m - 1` modulo `f`.
///
/// # Usage
///
/// Use this to check that `x` generates the nonzero elements modulo `f`; use
/// [`is_irreducible`] if a generator is unnecessary. `f` is lowest degree first,
/// with coefficients below `field.modulus()` and degree `1..=MAX_DEGREE`.
/// Scaling and trailing zeros are allowed. Reducible polynomials and those with zero
/// constant coefficient return `false`; zero and constant polynomials are invalid.
/// For an irreducible `f` with nonzero constant coefficient, `p^m - 1` must fit `u64`,
/// where `m` is its degree.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `f` has a coefficient at least `p` or degree outside
/// `1..=MAX_DEGREE`; [`Error::Overflow`] if an irreducible `f` with nonzero constant
/// coefficient has `p^m - 1` above `u64::MAX`.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, is_primitive};
/// assert_eq!(is_primitive(Fp::new(2).unwrap(), &[1, 1, 1]).unwrap(), true);
/// ```
///
/// # See also
///
/// [`order_of_x`] returns the order; [`first_primitive`] constructs a primitive polynomial.
///
/// Reading aid: [Primitive polynomials](https://en.wikipedia.org/wiki/Primitive_polynomial_(field_theory)).
///
/// # References
/// - Method: `docs/methods/irreducible.md#is_primitive`.
pub fn is_primitive(field: Fp, f: &[u32]) -> Result<bool, Error> {
    let f = checked_f(field, f)?;
    if f.coeff(0) == 0 || !rabin(field, &f)? {
        return Ok(false);
    }
    let size = group_size(field, f.len() - 1)?;
    Ok(order(field, &f, size)? == size)
}

fn search(field: Fp, m: usize, out: &mut [u32], primitive: bool) -> Result<usize, Error> {
    if !(1..=MAX_DEGREE).contains(&m) {
        return Err(invalid("m", "must be in 1..=MAX_DEGREE"));
    }
    check_room("out", out, m + 1)?;
    let size = if primitive { group_size(field, m)? } else { 0 };
    for height in 0..field.modulus() {
        let mut f = Buf::ZERO;
        f.set(m, 1);
        loop {
            if (0..m).any(|i| f.coeff(i) == height)
                && (!primitive || f.coeff(0) != 0)
                && rabin(field, &f)?
                && (!primitive || order(field, &f, size)? == size)
            {
                return f.write_to("out", out);
            }
            let mut i = 0;
            while i < m && f.coeff(i) == height {
                f.set(i, 0);
                i += 1;
            }
            if i == m {
                break;
            }
            f.set(i, f.coeff(i) + 1);
        }
    }
    Err(Error::NoValue {
        reason: "no polynomial passed the search",
    })
}

/// Searches for a polynomial of the requested degree that cannot split over the field. Use it
/// to choose an extension-field modulus in the documented order.
///
/// Writes the first monic irreducible of degree `m`, ordered by height then lower coefficients.
///
/// # Usage
///
/// Use this to construct a monic modulus; use [`first_primitive`] if `x` must also
/// generate the nonzero elements. `m` is a degree in `1..=MAX_DEGREE`; `out` needs
/// at least `m + 1` coefficients, lowest degree first. Returns `m + 1` and clears
/// the unused tail. Height means the largest lower coefficient; ties use the integer
/// `sum c_i p^i`. This is not a Conway-polynomial lookup. In degree one the first
/// result is `x`, so its constant coefficient is zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `m` is outside `1..=MAX_DEGREE`;
/// [`Error::BufferTooSmall`] if `out.len() < m + 1`;
/// [`Error::NoValue`] if the search exhausts all candidates without a match.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, first_irreducible};
/// let mut out = [0; 3];
/// assert_eq!(first_irreducible(Fp::new(2).unwrap(), 1, &mut out).unwrap(), 2);
/// assert_eq!(out, [0, 1, 0]);
/// ```
///
/// # See also
///
/// [`first_primitive`] also requires maximal order; [`is_irreducible`] tests an existing polynomial.
///
/// Reading aid: [Irreducible polynomials](https://en.wikipedia.org/wiki/Irreducible_polynomial).
///
/// # References
/// - Method: `docs/methods/irreducible.md#first_irreducible`.
pub fn first_irreducible(field: Fp, m: usize, out: &mut [u32]) -> Result<usize, Error> {
    search(field, m, out, false)
}

/// Searches for a polynomial whose variable generates every nonzero element of the resulting
/// field. Use it when choosing a modulus with a full multiplicative cycle.
///
/// Writes the first monic primitive of degree `m`, ordered by height then lower coefficients.
///
/// # Usage
///
/// Use this to construct a monic modulus for which `x` generates the nonzero elements;
/// use [`first_irreducible`] if that order is unnecessary. `m` is a degree in
/// `1..=MAX_DEGREE`; `p^m - 1` must fit `u64`. `out` needs at least `m + 1`
/// coefficients, lowest degree first; returns `m + 1` and clears the unused tail.
/// Height means the largest lower coefficient; ties use the integer `sum c_i p^i`.
/// This is not a Conway-polynomial lookup; overflow is checked before searching.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `m` is outside `1..=MAX_DEGREE`;
/// [`Error::BufferTooSmall`] if `out.len() < m + 1`;
/// [`Error::Overflow`] if `p^m - 1` exceeds `u64::MAX`;
/// [`Error::NoValue`] if the search exhausts all candidates without a match.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, first_primitive};
/// let mut out = [0; 3];
/// assert_eq!(first_primitive(Fp::new(2).unwrap(), 1, &mut out).unwrap(), 2);
/// assert_eq!(out, [1, 1, 0]);
/// ```
///
/// # See also
///
/// [`first_irreducible`] omits the order requirement; [`is_primitive`] tests an existing polynomial.
///
/// Reading aid: [Primitive polynomials](https://en.wikipedia.org/wiki/Primitive_polynomial_(field_theory)).
///
/// # References
/// - Method: `docs/methods/irreducible.md#first_primitive`.
pub fn first_primitive(field: Fp, m: usize, out: &mut [u32]) -> Result<usize, Error> {
    search(field, m, out, true)
}

/// Counts the monic polynomials of a degree that cannot split over the field. Use it to
/// estimate how many possible extension-field moduli exist.
///
/// The number of monic irreducible polynomials of degree `m` over `field`.
/// # Usage
///
/// Estimate the search space for [`first_irreducible`] using Gauss's formula.
/// Degree one includes `x`. Powers and the positive and negative sums use `u128`.
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, irreducible::count_irreducible};
/// assert_eq!(count_irreducible(Fp::new(2).unwrap(), 3).unwrap(), 2);
/// ```
/// # See also
///
/// [`count_primitive`], [`is_irreducible`], [`first_irreducible`].
/// Compare the primitive count with [`count_primitive`]; use [`first_irreducible`]
/// to find a candidate and [`is_irreducible`] to test one.
///
/// Reading aid: [Irreducible polynomials](https://en.wikipedia.org/wiki/Irreducible_polynomial).
/// # Errors
///
/// [`Error::InvalidInput`] for `m` outside `1..=MAX_DEGREE`;
/// [`Error::Overflow`] if `p^m` or an intermediate sum exceeds `u128::MAX`.
///
/// # References
/// - Method: `docs/methods/irreducible.md#count_irreducible`.
/// - formula: `Lidl and Niederreiter 1997`, locator missing, not read.
pub fn count_irreducible(field: Fp, m: usize) -> Result<u128, Error> {
    if !(1..=MAX_DEGREE).contains(&m) {
        return Err(invalid("m", "must be in 1..=MAX_DEGREE"));
    }
    let overflow = || Error::Overflow {
        reason: "polynomial count arithmetic exceeds u128",
    };
    let mut primes = [0; MAX_PRIME_FACTORS];
    let count = distinct_prime_factors(u64::try_from(m).map_err(|_| overflow())?, &mut primes);
    let (mut positive, mut negative) = (0_u128, 0_u128);
    for d in (1..=m).filter(|d| m % d == 0) {
        let d64 = u64::try_from(d).map_err(|_| overflow())?;
        let mut sign = 1;
        for &q in primes.iter().take(count).filter(|&&q| d64 % q == 0) {
            if d64 % q.checked_mul(q).ok_or_else(overflow)? == 0 {
                sign = 0;
                break;
            }
            sign = -sign;
        }
        if sign != 0 {
            let exponent = u32::try_from(m / d).map_err(|_| overflow())?;
            let term = u128::from(field.modulus())
                .checked_pow(exponent)
                .ok_or_else(overflow)?;
            let sum = if sign > 0 {
                &mut positive
            } else {
                &mut negative
            };
            *sum = sum.checked_add(term).ok_or_else(overflow)?;
        }
    }
    positive
        .checked_sub(negative)
        .ok_or_else(overflow)?
        .checked_div(u128::try_from(m).map_err(|_| overflow())?)
        .ok_or_else(overflow)
}
/// Counts the monic polynomials of a degree whose roots generate all nonzero extension-field
/// elements. Use it to estimate how many primitive moduli exist.
///
/// The number of monic primitive polynomials of degree `m` over `field`.
/// # Usage
///
/// Estimate the search space for [`first_primitive`] as `phi(p^m - 1) / m`.
/// The group order must fit `u64`; `phi(1) = 1` includes degree one over GF(2).
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, irreducible::count_primitive};
/// assert_eq!(count_primitive(Fp::new(2).unwrap(), 3).unwrap(), 2);
/// ```
/// # See also
///
/// [`count_irreducible`], [`is_primitive`], [`first_primitive`].
/// Compare the total irreducible count with [`count_irreducible`]; use [`first_primitive`]
/// to find a candidate and [`is_primitive`] to test one.
///
/// Reading aid: [Primitive polynomials](https://en.wikipedia.org/wiki/Primitive_polynomial_(field_theory)).
/// # Errors
///
/// [`Error::InvalidInput`] for `m` outside `1..=MAX_DEGREE`;
/// [`Error::Overflow`] if `p^m - 1` exceeds `u64::MAX`.
///
/// # References
/// - Method: `docs/methods/irreducible.md#count_primitive`.
/// - formula: `Lidl and Niederreiter 1997`, locator missing, not read.
pub fn count_primitive(field: Fp, m: usize) -> Result<u64, Error> {
    if !(1..=MAX_DEGREE).contains(&m) {
        return Err(invalid("m", "must be in 1..=MAX_DEGREE"));
    }
    let mut phi = group_size(field, m)?;
    let mut primes = [0; MAX_PRIME_FACTORS];
    let count = distinct_prime_factors(phi, &mut primes);
    for &q in primes.iter().take(count) {
        phi = (phi / q).checked_mul(q - 1).ok_or_else(overflow)?;
    }
    Ok(phi / u64::try_from(m).map_err(|_| overflow())?)
}
