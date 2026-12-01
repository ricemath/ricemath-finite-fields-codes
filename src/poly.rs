//! Dense polynomials over GF(p): sum, difference, scaling, product, division with remainder,
//! monic greatest common divisor, value, derivative and arithmetic modulo a polynomial.
//!
//! Status: implemented (seed). A polynomial is a slice of coefficients, lowest degree first;
//! trailing zeros are allowed and ignored, and the empty slice is the zero polynomial. Each
//! coefficient must be below `p`, and the degree at most [`MAX_DEGREE`] (design point C3).
//! Each function writes its result to the caller slice `out`, returns the result length `len`
//! (the degree plus 1, 0 for the zero polynomial) and sets `out[len..]` to zero.
//!
//! The crate-internal type `Buf` and its functions (`add_buf`, `sub_buf`, `scale_buf`,
//! `mul_buf`, `div_rem_buf`, `monic_buf`, `gcd_buf`, `mul_mod_buf`, `pow_mod_buf`,
//! `derivative_buf`, `eval_buf`) are the same operations on a stack polynomial of up to
//! `SCRATCH = 2 MAX_LEN` coefficients; the rows of the other modules build on them.

use crate::error::{Error, check_room, invalid};
use crate::field::Fp;
use crate::types::{MAX_DEGREE, MAX_LEN};

/// The capacity of a [`Buf`]: `2 MAX_LEN` coefficients (a product of two polynomials of degree
/// `MAX_DEGREE` fits).
pub(crate) const SCRATCH: usize = 2 * MAX_LEN;

/// A polynomial on the stack: `c[..len]`, lowest degree first, trimmed (`len = 0` or
/// `c[len - 1] != 0`), zero from `len` on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Buf {
    len: usize,
    c: [u32; SCRATCH],
}

impl Buf {
    /// The zero polynomial.
    pub(crate) const ZERO: Self = Self {
        len: 0,
        c: [0; SCRATCH],
    };

    /// The constant polynomial `v` (must be below `p`).
    pub(crate) fn constant(v: u32) -> Self {
        let mut b = Self::ZERO;
        b.set(0, v);
        b
    }

    /// A copy of `a` (coefficients from `SCRATCH` on are dropped; the public functions check
    /// the degree first), trimmed.
    pub(crate) fn from_slice(a: &[u32]) -> Self {
        let mut b = Self::ZERO;
        for (dst, &src) in b.c.iter_mut().zip(a) {
            *dst = src;
        }
        b.len = a.len().min(SCRATCH);
        b.trim();
        b
    }

    /// The coefficients `c[..len]`.
    pub(crate) fn as_slice(&self) -> &[u32] {
        self.c.get(..self.len).unwrap_or(&[])
    }

    /// The length (degree plus 1; 0 for the zero polynomial).
    pub(crate) fn len(&self) -> usize {
        self.len
    }

    /// Whether this is the zero polynomial.
    pub(crate) fn is_zero(&self) -> bool {
        self.len == 0
    }

    /// The degree (`None` for the zero polynomial).
    pub(crate) fn degree(&self) -> Option<usize> {
        self.len.checked_sub(1)
    }

    /// The coefficient of `x^i` (0 from `len` on).
    pub(crate) fn coeff(&self, i: usize) -> u32 {
        self.c.get(i).copied().unwrap_or(0)
    }

    /// The leading coefficient (0 for the zero polynomial).
    pub(crate) fn lead(&self) -> u32 {
        self.degree().map_or(0, |d| self.coeff(d))
    }

    /// Sets the coefficient of `x^i` (ignored for `i >= SCRATCH`) and trims.
    pub(crate) fn set(&mut self, i: usize, v: u32) {
        if let Some(slot) = self.c.get_mut(i) {
            *slot = v;
            if v != 0 && i >= self.len {
                self.len = i + 1;
            }
            self.trim();
        }
    }

    fn trim(&mut self) {
        while self.len > 0 && self.coeff(self.len - 1) == 0 {
            self.len -= 1;
        }
    }

    /// Writes the polynomial to `out` (the output argument `name`) and zeros `out[len..]`.
    ///
    /// # Errors
    ///
    /// [`Error::BufferTooSmall`] when `out` is shorter than `len`.
    pub(crate) fn write_to(&self, name: &'static str, out: &mut [u32]) -> Result<usize, Error> {
        check_room(name, out, self.len)?;
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.coeff(i);
        }
        Ok(self.len)
    }
}

/// The degree of `a`: the index of its last nonzero coefficient (`None` for the zero
/// polynomial).
///
/// # Example
///
/// ```
/// use ricemath_finite_fields_codes::poly::degree;
/// assert_eq!(degree(&[1, 0, 3, 0, 0]), Some(2));
/// assert_eq!(degree(&[0, 0]), None);
/// ```
#[must_use]
pub fn degree(a: &[u32]) -> Option<usize> {
    a.iter().rposition(|&c| c != 0)
}

/// Checks the polynomial argument `name`: each coefficient below `p`, degree at most
/// [`MAX_DEGREE`]. Returns it as a [`Buf`].
pub(crate) fn check_poly(name: &'static str, field: Fp, a: &[u32]) -> Result<Buf, Error> {
    if a.iter().any(|&c| c >= field.modulus()) {
        return Err(invalid(name, "each coefficient must be below p"));
    }
    if degree(a).is_some_and(|d| d > MAX_DEGREE) {
        return Err(invalid(name, "degree above MAX_DEGREE"));
    }
    Ok(Buf::from_slice(a))
}

/// Checks the polynomial argument `name` and that it is not the zero polynomial.
pub(crate) fn check_nonzero(name: &'static str, field: Fp, a: &[u32]) -> Result<Buf, Error> {
    let b = check_poly(name, field, a)?;
    if b.is_zero() {
        Err(invalid(name, "is the zero polynomial"))
    } else {
        Ok(b)
    }
}

/// `a + b`.
pub(crate) fn add_buf(field: Fp, a: &Buf, b: &Buf) -> Buf {
    let mut r = Buf::ZERO;
    for i in (0..a.len().max(b.len())).rev() {
        r.set(i, field.add(a.coeff(i), b.coeff(i)));
    }
    r
}

/// `a - b`.
pub(crate) fn sub_buf(field: Fp, a: &Buf, b: &Buf) -> Buf {
    let mut r = Buf::ZERO;
    for i in (0..a.len().max(b.len())).rev() {
        r.set(i, field.sub(a.coeff(i), b.coeff(i)));
    }
    r
}

/// `c a`.
pub(crate) fn scale_buf(field: Fp, a: &Buf, c: u32) -> Buf {
    let mut r = Buf::ZERO;
    for i in (0..a.len()).rev() {
        r.set(i, field.mul(a.coeff(i), c));
    }
    r
}

/// `a b` by the schoolbook sums `sum_{i + j = k} a_i b_j`.
///
/// # Errors
///
/// [`Error::Overflow`] when `deg a + deg b >= SCRATCH`.
pub(crate) fn mul_buf(field: Fp, a: &Buf, b: &Buf) -> Result<Buf, Error> {
    if a.is_zero() || b.is_zero() {
        return Ok(Buf::ZERO);
    }
    if a.len() + b.len() - 1 > SCRATCH {
        return Err(Error::Overflow {
            reason: "product degree above the stack polynomial capacity",
        });
    }
    let p = u64::from(field.modulus());
    let mut r = Buf::ZERO;
    for k in (0..a.len() + b.len() - 1).rev() {
        let lo = k.saturating_sub(b.len() - 1);
        let hi = k.min(a.len() - 1);
        let mut acc = 0_u64;
        for i in lo..=hi {
            acc = (acc + u64::from(a.coeff(i)) * u64::from(b.coeff(k - i))) % p;
        }
        r.set(k, field.reduce(acc));
    }
    Ok(r)
}

/// `(q, r)` with `a = q b + r` and `deg r < deg b` (`None` when `b` is zero). Long division by
/// the inverse of the leading coefficient of `b`.
pub(crate) fn div_rem_buf(field: Fp, a: &Buf, b: &Buf) -> Option<(Buf, Buf)> {
    let db = b.degree()?;
    let inv = field.inv(b.lead()).ok()?;
    let mut r = *a;
    let mut q = Buf::ZERO;
    while let Some(dr) = r.degree() {
        if dr < db {
            break;
        }
        let shift = dr - db;
        let t = field.mul(r.lead(), inv);
        q.set(shift, t);
        for j in 0..=db {
            let v = field.sub(r.coeff(shift + j), field.mul(t, b.coeff(j)));
            r.set(shift + j, v);
        }
    }
    Some((q, r))
}

/// `a` divided by its leading coefficient (the zero polynomial stays zero).
pub(crate) fn monic_buf(field: Fp, a: &Buf) -> Buf {
    match field.inv(a.lead()) {
        Ok(inv) => scale_buf(field, a, inv),
        Err(_) => Buf::ZERO,
    }
}

/// The monic greatest common divisor (zero when both are zero), by Euclid's algorithm.
pub(crate) fn gcd_buf(field: Fp, a: &Buf, b: &Buf) -> Buf {
    let (mut x, mut y) = (*a, *b);
    while let Some((_, r)) = div_rem_buf(field, &x, &y) {
        x = y;
        y = r;
    }
    monic_buf(field, &x)
}

/// `a b mod m` (`m` not zero; `a` and `b` of degree below `deg m` or at most `MAX_DEGREE`).
///
/// # Errors
///
/// [`Error::Overflow`] from [`mul_buf`]; [`Error::InvalidInput`] `m` when `m` is zero.
pub(crate) fn mul_mod_buf(field: Fp, a: &Buf, b: &Buf, m: &Buf) -> Result<Buf, Error> {
    let prod = mul_buf(field, a, b)?;
    div_rem_buf(field, &prod, m)
        .map(|(_, r)| r)
        .ok_or_else(|| invalid("m", "is the zero polynomial"))
}

/// `a^e mod m` by square and multiply from the high bit (`a^0 = 1 mod m`).
///
/// # Errors
///
/// As [`mul_mod_buf`].
pub(crate) fn pow_mod_buf(field: Fp, a: &Buf, e: u64, m: &Buf) -> Result<Buf, Error> {
    let base = div_rem_buf(field, a, m)
        .map(|(_, r)| r)
        .ok_or_else(|| invalid("m", "is the zero polynomial"))?;
    let one = div_rem_buf(field, &Buf::constant(1), m).map_or(Buf::ZERO, |(_, r)| r);
    let mut acc = one;
    for bit in (0..u64::BITS - e.leading_zeros()).rev() {
        acc = mul_mod_buf(field, &acc, &acc, m)?;
        if (e >> bit) & 1 == 1 {
            acc = mul_mod_buf(field, &acc, &base, m)?;
        }
    }
    Ok(acc)
}

/// The formal derivative `sum i a_i x^(i-1)`.
pub(crate) fn derivative_buf(field: Fp, a: &Buf) -> Buf {
    let mut r = Buf::ZERO;
    for i in (1..a.len()).rev() {
        let k = u32::try_from(i).unwrap_or(0);
        r.set(i - 1, field.mul(field.reduce(u64::from(k)), a.coeff(i)));
    }
    r
}

/// `a(x)` by Horner's rule from the highest coefficient.
pub(crate) fn eval_buf(field: Fp, a: &Buf, x: u32) -> u32 {
    a.as_slice()
        .iter()
        .rev()
        .fold(0, |acc, &c| field.add(field.mul(acc, x), c))
}

/// `a + b`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `a` or `b` (a coefficient not below `p`, or a degree above
/// [`MAX_DEGREE`]); [`Error::BufferTooSmall`] `out`.
///
/// # Example
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly};
/// let f = Fp::new(5).unwrap();
/// let mut out = [9; 4];
/// // (1 + 2x + 3x^2) + (4 + 2x^2) = 5 + 2x + 5x^2 = 2x over GF(5).
/// let len = poly::add(f, &[1, 2, 3], &[4, 0, 2], &mut out).unwrap();
/// assert_eq!((len, out), (2, [0, 2, 0, 0]));
/// ```
pub fn add(field: Fp, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    let b = check_poly("b", field, b)?;
    add_buf(field, &a, &b).write_to("out", out)
}

/// `a - b`.
///
/// # Errors
///
/// As [`add`].
pub fn sub(field: Fp, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    let b = check_poly("b", field, b)?;
    sub_buf(field, &a, &b).write_to("out", out)
}

/// `c a` (`c` is reduced modulo `p`).
///
/// # Errors
///
/// [`Error::InvalidInput`] `a`; [`Error::BufferTooSmall`] `out`.
pub fn scale(field: Fp, a: &[u32], c: u32, out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    scale_buf(field, &a, field.reduce(u64::from(c))).write_to("out", out)
}

/// `a b` (degree up to `2 MAX_DEGREE`).
///
/// # Errors
///
/// As [`add`].
///
/// # Example
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly};
/// let f = Fp::new(2).unwrap();
/// let mut out = [0; 3];
/// // (x + 1)^2 = x^2 + 1 over GF(2).
/// assert_eq!(poly::mul(f, &[1, 1], &[1, 1], &mut out), Ok(3));
/// assert_eq!(out, [1, 0, 1]);
/// ```
pub fn mul(field: Fp, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    let b = check_poly("b", field, b)?;
    mul_buf(field, &a, &b)?.write_to("out", out)
}

/// The quotient `q` and the remainder `r` of `a / b`: `a = q b + r`, `deg r < deg b`. Returns
/// `(len q, len r)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `a` or `b` (also when `b` is the zero polynomial);
/// [`Error::BufferTooSmall`] `q` or `r`.
pub fn div_rem(
    field: Fp,
    a: &[u32],
    b: &[u32],
    q: &mut [u32],
    r: &mut [u32],
) -> Result<(usize, usize), Error> {
    let a = check_poly("a", field, a)?;
    let b = check_nonzero("b", field, b)?;
    let (qb, rb) =
        div_rem_buf(field, &a, &b).ok_or_else(|| invalid("b", "is the zero polynomial"))?;
    Ok((qb.write_to("q", q)?, rb.write_to("r", r)?))
}

/// The remainder of `a / b`.
///
/// # Errors
///
/// As [`div_rem`] (the output is `out`).
pub fn rem(field: Fp, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    let b = check_nonzero("b", field, b)?;
    let (_, r) =
        div_rem_buf(field, &a, &b).ok_or_else(|| invalid("b", "is the zero polynomial"))?;
    r.write_to("out", out)
}

/// `a` divided by its leading coefficient.
///
/// # Errors
///
/// [`Error::InvalidInput`] `a` (also when `a` is the zero polynomial);
/// [`Error::BufferTooSmall`] `out`.
pub fn monic(field: Fp, a: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_nonzero("a", field, a)?;
    monic_buf(field, &a).write_to("out", out)
}

/// The monic greatest common divisor of `a` and `b` (the zero polynomial when both are zero),
/// by Euclid's algorithm.
///
/// # Errors
///
/// As [`add`].
///
/// # Example
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly};
/// let f = Fp::new(7).unwrap();
/// let mut out = [0; 3];
/// // gcd((x - 1)(x - 2), 3 (x - 1)) = x - 1 = x + 6.
/// assert_eq!(poly::gcd(f, &[2, 4, 1], &[4, 3], &mut out), Ok(2));
/// assert_eq!(out, [6, 1, 0]);
/// ```
pub fn gcd(field: Fp, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    let b = check_poly("b", field, b)?;
    gcd_buf(field, &a, &b).write_to("out", out)
}

/// The value `a(x)` (`x` is reduced modulo `p`).
///
/// # Errors
///
/// [`Error::InvalidInput`] `a`.
pub fn eval(field: Fp, a: &[u32], x: u32) -> Result<u32, Error> {
    let a = check_poly("a", field, a)?;
    Ok(eval_buf(field, &a, field.reduce(u64::from(x))))
}

/// The formal derivative of `a`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `a`; [`Error::BufferTooSmall`] `out`.
pub fn derivative(field: Fp, a: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    derivative_buf(field, &a).write_to("out", out)
}

/// `a b mod m`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `a`, `b` or `m` (also when `m` is the zero polynomial);
/// [`Error::BufferTooSmall`] `out`.
pub fn mul_mod(
    field: Fp,
    a: &[u32],
    b: &[u32],
    m: &[u32],
    out: &mut [u32],
) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    let b = check_poly("b", field, b)?;
    let m = check_nonzero("m", field, m)?;
    mul_mod_buf(field, &a, &b, &m)?.write_to("out", out)
}

/// `a^e mod m`, with `a^0 = 1 mod m`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `a` or `m` (also when `m` is the zero polynomial);
/// [`Error::BufferTooSmall`] `out`.
///
/// # Example
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly};
/// let f = Fp::new(2).unwrap();
/// let mut out = [0; 4];
/// // x^7 = 1 modulo x^3 + x + 1 over GF(2).
/// assert_eq!(poly::pow_mod(f, &[0, 1], 7, &[1, 1, 0, 1], &mut out), Ok(1));
/// assert_eq!(out, [1, 0, 0, 0]);
/// ```
pub fn pow_mod(field: Fp, a: &[u32], e: u64, m: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    let m = check_nonzero("m", field, m)?;
    pow_mod_buf(field, &a, e, &m)?.write_to("out", out)
}
