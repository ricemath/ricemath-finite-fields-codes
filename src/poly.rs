//! Dense polynomials over GF(p): sum, difference, scaling, product, division with remainder,
//! monic greatest common divisor, value, derivative and arithmetic modulo a polynomial.
//!
//! A polynomial is a slice of coefficients, lowest degree first;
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

/// Finds the highest power with a nonzero coefficient in a polynomial. Use it to measure
/// polynomial size while ignoring trailing zeros.
///
/// The degree of `a`: the index of its last nonzero coefficient (`None` for the zero
/// polynomial).
///
/// # Usage
///
/// Use this to find the effective degree before choosing buffer sizes; use [`monic`]
/// to normalize coefficients. `a` is lowest degree first, with any `u32` coefficients
/// and any slice length; this function does not check field membership or size limits.
/// Trailing zeros do not raise the degree; empty and all-zero slices return `None`.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::poly::degree;
/// assert_eq!(degree(&[1, 0, 3, 0, 0]), Some(2));
/// assert_eq!(degree(&[0, 0]), None);
/// ```
///
/// # See also
///
/// [`monic`] normalizes a nonzero polynomial; [`eval`] computes a value.
///
/// Reading aid: [Polynomial arithmetic](https://en.wikipedia.org/wiki/Polynomial).
///
/// # References
/// - Method: `docs/methods/poly.md#degree`.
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

/// Adds two polynomials by combining matching coefficients in the field. Use it to combine
/// polynomial expressions without changing their representation.
///
/// `a + b`.
///
/// # Usage
///
/// Use this to add polynomials; use [`sub`] for a difference. `a` and `b` list
/// coefficients lowest degree first, each below `field.modulus()`, with degree at most
/// [`MAX_DEGREE`]. Empty slices and trailing zeros are allowed.
/// `out` needs room for the trimmed sum; the returned length excludes cleared trailing
/// zeros. Cancellation can make the result shorter than either input.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `a` or `b` has a coefficient at least `p` or degree above
/// [`MAX_DEGREE`]; [`Error::BufferTooSmall`] if `out` cannot hold the trimmed sum.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly::add};
/// let mut out = [0; 3];
/// let len = add(Fp::new(5).unwrap(), &[1, 2, 3], &[4, 0, 2], &mut out).unwrap();
/// assert_eq!((len, out), (2, [0, 2, 0]));
/// ```
///
/// # See also
///
/// [`sub`] subtracts; [`scale`] multiplies by a scalar.
///
/// Reading aid: [Polynomial arithmetic](https://en.wikipedia.org/wiki/Polynomial).
///
/// # References
/// - Method: `docs/methods/poly.md#add`.
pub fn add(field: Fp, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    let b = check_poly("b", field, b)?;
    add_buf(field, &a, &b).write_to("out", out)
}

/// Subtracts one polynomial from another using field arithmetic on matching coefficients. Use
/// it to undo a polynomial sum.
///
/// `a - b`.
///
/// # Usage
///
/// Use this for a polynomial difference; use [`add`] for a sum. `a` and `b` are
/// lowest degree first, with coefficients below `field.modulus()` and degree at most
/// [`MAX_DEGREE`]; empty slices and trailing zeros are allowed.
/// `out` must hold the trimmed difference; its unused tail is cleared. Subtraction
/// wraps in the field, so negative integer coefficients must be represented modulo `p`.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `a` or `b` has a coefficient at least `p` or degree above
/// [`MAX_DEGREE`]; [`Error::BufferTooSmall`] if `out` cannot hold the trimmed difference.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly::sub};
/// let mut out = [0; 2];
/// assert_eq!(sub(Fp::new(5).unwrap(), &[1, 2], &[3, 1], &mut out).unwrap(), 2);
/// assert_eq!(out, [3, 1]);
/// ```
///
/// # See also
///
/// [`add`] adds; [`scale`] multiplies by a scalar.
///
/// Reading aid: [Polynomial arithmetic](https://en.wikipedia.org/wiki/Polynomial).
///
/// # References
/// - Method: `docs/methods/poly.md#sub`.
pub fn sub(field: Fp, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    let b = check_poly("b", field, b)?;
    sub_buf(field, &a, &b).write_to("out", out)
}

/// Multiplies every coefficient of a polynomial by one field element. Use it to change a
/// polynomial by a constant factor.
///
/// `c a` (`c` is reduced modulo `p`).
///
/// # Usage
///
/// Use this for multiplication by a field element; use [`mul`] for a polynomial
/// multiplier. `a` is lowest degree first, with coefficients below `field.modulus()`
/// and degree at most [`MAX_DEGREE`]; empty slices and trailing zeros are allowed.
/// `c` is any `u32` and is reduced modulo `p`, unlike coefficients of `a`.
/// `out` must hold the trimmed result; its unused tail is cleared. A zero scalar
/// produces length zero, rather than a constant polynomial of length one.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `a` has a coefficient at least `p` or degree above
/// [`MAX_DEGREE`]; [`Error::BufferTooSmall`] if `out` cannot hold the trimmed result.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly::scale};
/// let mut out = [0; 2];
/// assert_eq!(scale(Fp::new(5).unwrap(), &[1, 2], 7, &mut out).unwrap(), 2);
/// assert_eq!(out, [2, 4]);
/// ```
///
/// # See also
///
/// [`mul`] multiplies polynomials; [`monic`] scales to leading coefficient one.
///
/// Reading aid: [Polynomial arithmetic](https://en.wikipedia.org/wiki/Polynomial).
///
/// # References
/// - Method: `docs/methods/poly.md#scale`.
pub fn scale(field: Fp, a: &[u32], c: u32, out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    scale_buf(field, &a, field.reduce(u64::from(c))).write_to("out", out)
}

/// Multiplies two polynomials using field arithmetic for their coefficients. Use it when you
/// need the complete product before taking any remainder.
///
/// `a b` (degree up to `2 MAX_DEGREE`).
///
/// # Usage
///
/// Use this for a full product; use [`mul_mod`] when only a residue is needed.
/// `a` and `b` are lowest degree first, with coefficients below `field.modulus()` and
/// degree at most [`MAX_DEGREE`]; empty slices and trailing zeros are allowed.
/// `out` must hold the trimmed product, up to `2 * MAX_DEGREE + 1` coefficients;
/// its unused tail is cleared. The product may exceed the input degree limit and
/// cannot then be passed directly to other public polynomial operations.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `a` or `b` has a coefficient at least `p` or degree above
/// [`MAX_DEGREE`]; [`Error::BufferTooSmall`] if `out` cannot hold the trimmed product.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly::mul};
/// let mut out = [0; 3];
/// assert_eq!(mul(Fp::new(2).unwrap(), &[1, 1], &[1, 1], &mut out).unwrap(), 3);
/// assert_eq!(out, [1, 0, 1]);
/// ```
///
/// # See also
///
/// [`mul_mod`] reduces the product; [`scale`] uses a scalar multiplier.
///
/// Reading aid: [Polynomial arithmetic](https://en.wikipedia.org/wiki/Polynomial).
///
/// # References
/// - Method: `docs/methods/poly.md#mul`.
pub fn mul(field: Fp, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    let b = check_poly("b", field, b)?;
    mul_buf(field, &a, &b)?.write_to("out", out)
}

/// Divides one polynomial by another and returns both the quotient and the leftover polynomial.
/// Use it when you need both parts of polynomial division.
///
/// The quotient `q` and the remainder `r` of `a / b`: `a = q b + r`, `deg r < deg b`. Returns
/// `(len q, len r)`.
///
/// # Usage
///
/// Use this when both quotient and remainder are needed; use [`rem`] for just the
/// remainder. `a` and nonzero `b` are lowest degree first, with coefficients below
/// `field.modulus()` and degree at most [`MAX_DEGREE`]; trailing zeros are allowed.
/// `q` and `r` must hold their respective trimmed results; unused tails are cleared.
/// This is polynomial long division in GF(p), not coefficientwise integer division;
/// `b` need not be monic, but an empty or all-zero divisor is invalid.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `a` or `b` has a coefficient at least `p` or degree above
/// [`MAX_DEGREE`], or if `b` is zero; [`Error::BufferTooSmall`] if `q` or `r` cannot
/// hold its trimmed result.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly::div_rem};
/// let (mut q, mut r) = ([0; 2], [0; 1]);
/// assert_eq!(div_rem(Fp::new(5).unwrap(), &[2, 3, 1], &[1, 1], &mut q, &mut r).unwrap(), (2, 0));
/// assert_eq!((q, r), ([2, 1], [0]));
/// ```
///
/// # See also
///
/// [`rem`] omits the quotient; [`gcd`] finds a monic common divisor.
///
/// Reading aid: [Polynomial long division](https://en.wikipedia.org/wiki/Polynomial_long_division).
///
/// # References
/// - Method: `docs/methods/poly.md#div_rem`.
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

/// Finds the polynomial left over after division by another polynomial. Use it when you need
/// only the remainder.
///
/// The remainder of `a / b`.
///
/// # Usage
///
/// Use this to reduce a polynomial modulo `b`; use [`div_rem`] if the quotient is
/// also needed. `a` and nonzero `b` are lowest degree first, with coefficients below
/// `field.modulus()` and degree at most [`MAX_DEGREE`]; trailing zeros are allowed.
/// `out` must hold the trimmed remainder; its unused tail is cleared. A nonzero
/// constant divisor gives the zero polynomial, while a zero divisor is invalid.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `a` or `b` has a coefficient at least `p` or degree above
/// [`MAX_DEGREE`], or if `b` is zero; [`Error::BufferTooSmall`] if `out` cannot hold
/// the trimmed remainder.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly::rem};
/// let mut out = [0; 2];
/// assert_eq!(rem(Fp::new(5).unwrap(), &[1, 0, 1], &[1, 1], &mut out).unwrap(), 1);
/// assert_eq!(out, [2, 0]);
/// ```
///
/// # See also
///
/// [`div_rem`] also returns the quotient; [`mul_mod`] multiplies before reducing.
///
/// Reading aid: [Polynomial long division](https://en.wikipedia.org/wiki/Polynomial_long_division).
///
/// # References
/// - Method: `docs/methods/poly.md#rem`.
pub fn rem(field: Fp, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    let b = check_nonzero("b", field, b)?;
    let (_, r) =
        div_rem_buf(field, &a, &b).ok_or_else(|| invalid("b", "is the zero polynomial"))?;
    r.write_to("out", out)
}

/// Scales a nonzero polynomial so its highest coefficient becomes one. Use it to compare
/// factors in a common form.
///
/// `a` divided by its leading coefficient.
///
/// # Usage
///
/// Use this to normalize a nonzero polynomial to leading coefficient one; use
/// [`scale`] for an arbitrary scalar. `a` is lowest degree first, with coefficients
/// below `field.modulus()` and degree at most [`MAX_DEGREE`]; trailing zeros are allowed.
/// `out` must hold the trimmed polynomial; its unused tail is cleared. Empty and
/// all-zero inputs cannot be made monic and are rejected.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `a` is zero, has a coefficient at least `p`, or has degree
/// above [`MAX_DEGREE`]; [`Error::BufferTooSmall`] if `out` cannot hold the result.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly::monic};
/// let mut out = [0; 2];
/// assert_eq!(monic(Fp::new(5).unwrap(), &[4, 2], &mut out).unwrap(), 2);
/// assert_eq!(out, [2, 1]);
/// ```
///
/// # See also
///
/// [`scale`] uses a chosen scalar; [`gcd`] returns a monic common divisor.
///
/// Reading aid: [Polynomial arithmetic](https://en.wikipedia.org/wiki/Polynomial).
///
/// # References
/// - Method: `docs/methods/poly.md#monic`.
pub fn monic(field: Fp, a: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_nonzero("a", field, a)?;
    monic_buf(field, &a).write_to("out", out)
}

/// Finds the largest polynomial factor shared by two inputs, with highest coefficient one. Use
/// it to detect or remove common factors.
///
/// The monic greatest common divisor of `a` and `b` (the zero polynomial when both are zero),
/// by Euclid's algorithm.
///
/// # Usage
///
/// Use this for a common divisor normalized to leading coefficient one; use
/// [`div_rem`] to divide by a known divisor. `a` and `b` are lowest degree first,
/// with coefficients below `field.modulus()` and degree at most [`MAX_DEGREE`].
/// Empty slices and trailing zeros are allowed. `out` must hold the trimmed gcd;
/// its unused tail is cleared. Two zero inputs give length zero, not the constant one.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `a` or `b` has a coefficient at least `p` or degree above
/// [`MAX_DEGREE`]; [`Error::BufferTooSmall`] if `out` cannot hold the trimmed gcd.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly::gcd};
/// let mut out = [0; 3];
/// assert_eq!(gcd(Fp::new(7).unwrap(), &[2, 4, 1], &[4, 3], &mut out).unwrap(), 2);
/// assert_eq!(out, [6, 1, 0]);
/// ```
///
/// # See also
///
/// [`div_rem`] divides polynomials; [`monic`] normalizes a single polynomial.
///
/// Reading aid: [Polynomial Euclidean algorithm](https://en.wikipedia.org/wiki/Polynomial_greatest_common_divisor).
///
/// # References
/// - Method: `docs/methods/poly.md#gcd`.
/// - algorithm: `von zur Gathen and Gerhard 2013`, locator missing, not read.
pub fn gcd(field: Fp, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    let b = check_poly("b", field, b)?;
    gcd_buf(field, &a, &b).write_to("out", out)
}

/// Calculates a polynomial’s value at a field element. Use it to test a candidate root or
/// evaluate a codeword polynomial.
///
/// The value `a(x)` (`x` is reduced modulo `p`).
///
/// # Usage
///
/// Use this for the field value at a point; use [`derivative`] for a polynomial's
/// formal derivative. `a` is lowest degree first, with coefficients below
/// `field.modulus()` and degree at most [`MAX_DEGREE`]; trailing zeros are allowed.
/// `x` is any `u32` and is reduced modulo `p`, unlike coefficients of `a`.
/// An empty or all-zero polynomial evaluates to zero; no output buffer is needed.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `a` has a coefficient at least `p` or degree above
/// [`MAX_DEGREE`].
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly::eval};
/// assert_eq!(eval(Fp::new(13).unwrap(), &[1, 2, 0, 1], 3).unwrap(), 8);
/// ```
///
/// # See also
///
/// [`derivative`] returns derivative coefficients; [`rem`] reduces by a polynomial.
///
/// Reading aid: [Horner’s method](https://en.wikipedia.org/wiki/Horner%27s_method).
///
/// # References
/// - Method: `docs/methods/poly.md#eval`.
pub fn eval(field: Fp, a: &[u32], x: u32) -> Result<u32, Error> {
    let a = check_poly("a", field, a)?;
    Ok(eval_buf(field, &a, field.reduce(u64::from(x))))
}

/// Builds a polynomial’s formal derivative by lowering each power and scaling its coefficient.
/// Use it when checking for repeated polynomial factors.
///
/// The formal derivative of `a`.
///
/// # Usage
///
/// Use this for symbolic differentiation over GF(p); use [`eval`] for a value at a
/// point. `a` is lowest degree first, with coefficients below `field.modulus()` and
/// degree at most [`MAX_DEGREE`]; empty slices and trailing zeros are allowed.
/// `out` must hold the trimmed derivative; its unused tail is cleared. Multipliers
/// are reduced modulo `p`, so a nonconstant p-th power can have zero derivative.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `a` has a coefficient at least `p` or degree above
/// [`MAX_DEGREE`]; [`Error::BufferTooSmall`] if `out` cannot hold the trimmed derivative.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly::derivative};
/// let mut out = [0; 2];
/// assert_eq!(derivative(Fp::new(5).unwrap(), &[1, 2, 3], &mut out).unwrap(), 2);
/// assert_eq!(out, [2, 1]);
/// ```
///
/// # See also
///
/// [`eval`] evaluates at a point; [`degree`] finds the effective degree.
///
/// Reading aid: [Formal derivatives](https://en.wikipedia.org/wiki/Formal_derivative).
///
/// # References
/// - Method: `docs/methods/poly.md#derivative`.
pub fn derivative(field: Fp, a: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    derivative_buf(field, &a).write_to("out", out)
}

/// Multiplies two polynomials and keeps the remainder after division by a modulus polynomial.
/// Use it for multiplication in a polynomial quotient.
///
/// `a b mod m`.
///
/// # Usage
///
/// Use this for a product in `GF(p)[x]/(m)`; use [`mul`] for the full product.
/// `a`, `b`, and nonzero `m` are lowest degree first, with coefficients below
/// `field.modulus()` and degree at most [`MAX_DEGREE`]; trailing zeros are allowed.
/// `out` must hold the trimmed residue; its unused tail is cleared. The modulus
/// need not be irreducible or monic; a nonzero constant modulus gives length zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `a`, `b`, or `m` has a coefficient at least `p` or degree
/// above [`MAX_DEGREE`], or if `m` is zero; [`Error::BufferTooSmall`] if `out` cannot
/// hold the trimmed residue.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly::mul_mod};
/// let mut out = [0; 2];
/// assert_eq!(mul_mod(Fp::new(2).unwrap(), &[0, 1], &[0, 1], &[1, 1, 1], &mut out).unwrap(), 2);
/// assert_eq!(out, [1, 1]);
/// ```
///
/// # See also
///
/// [`mul`] keeps the full product; [`pow_mod`] computes a modular power.
///
/// Reading aid: [Polynomial arithmetic](https://en.wikipedia.org/wiki/Polynomial).
///
/// # References
/// - Method: `docs/methods/poly.md#mul_mod`.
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

/// Raises a polynomial to a power while keeping remainders modulo another polynomial. Use it
/// when the full power would be unnecessarily large.
///
/// `a^e mod m`, with `a^0 = 1 mod m`.
///
/// # Usage
///
/// Use this for repeated multiplication modulo `m`; use [`mul_mod`] for two factors.
/// `a` and nonzero `m` are lowest degree first, with coefficients below
/// `field.modulus()` and degree at most [`MAX_DEGREE`]; trailing zeros are allowed.
/// `e` is any `u64` exponent, including zero. `out` must hold the trimmed residue;
/// its unused tail is cleared. The modulus need not be irreducible or monic;
/// for constant `m` even exponent zero gives the zero residue, not one.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `a` or `m` has a coefficient at least `p` or degree above
/// [`MAX_DEGREE`], or if `m` is zero; [`Error::BufferTooSmall`] if `out` cannot hold
/// the trimmed residue.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, poly::pow_mod};
/// let mut out = [0; 4];
/// assert_eq!(pow_mod(Fp::new(2).unwrap(), &[0, 1], 7, &[1, 1, 0, 1], &mut out).unwrap(), 1);
/// assert_eq!(out, [1, 0, 0, 0]);
/// ```
///
/// # See also
///
/// [`mul_mod`] multiplies two residues; [`crate::order_of_x`] finds an exponent giving one.
///
/// Reading aid: [Exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring).
///
/// # References
/// - Method: `docs/methods/poly.md#pow_mod`.
/// - algorithm: `von zur Gathen and Gerhard 2013`, locator missing, not read.
pub fn pow_mod(field: Fp, a: &[u32], e: u64, m: &[u32], out: &mut [u32]) -> Result<usize, Error> {
    let a = check_poly("a", field, a)?;
    let m = check_nonzero("m", field, m)?;
    pow_mod_buf(field, &a, e, &m)?.write_to("out", out)
}

#[cfg(test)]
mod mutation_tests {
    use super::{Buf, SCRATCH, mul_buf};
    use crate::{Error, Fp};

    #[test]
    fn scratch_product_capacity_and_monomial_identity() {
        let field = Fp::new(5).unwrap();
        let mut top = Buf::ZERO;
        top.set(SCRATCH - 1, 1);
        // Multiplication by one preserves even the last representable coefficient.
        assert_eq!(mul_buf(field, &top, &Buf::constant(1)), Ok(top));
        let x = Buf::from_slice(&[0, 1]);
        assert!(matches!(
            mul_buf(field, &top, &x),
            Err(Error::Overflow { .. })
        ));
        assert!(matches!(
            mul_buf(field, &x, &top),
            Err(Error::Overflow { .. })
        ));
        let mut a = Buf::ZERO;
        a.set(64, 1);
        let mut b = Buf::ZERO;
        b.set(65, 1);
        assert_eq!(mul_buf(field, &a, &b), Ok(top));
        assert_eq!(mul_buf(field, &b, &a), Ok(top));
    }
}
