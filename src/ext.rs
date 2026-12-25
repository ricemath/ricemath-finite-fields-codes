//! The extension field `GF(p^m) = GF(p)[x] / (f)` for a monic modulus `f` of degree `m`.
//!
//! The specification is in `spec/ext.yaml` and the tests are in `tests/ext.rs`.
//!
//! Items to write (keep each signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub const MAX_EXT_DEGREE: usize = 32;
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! pub struct ExtField { field: Fp, m: usize, modulus: [u32; MAX_EXT_DEGREE + 1] }
//! impl ExtField {
//!     pub fn new(field: Fp, modulus: &[u32]) -> Result<Self, Error>
//!     pub const fn degree(&self) -> usize
//!     pub fn add(&self, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<(), Error>
//!     pub fn sub(&self, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<(), Error>
//!     pub fn mul(&self, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<(), Error>
//!     pub fn inv(&self, a: &[u32], out: &mut [u32]) -> Result<(), Error>
//!     pub fn pow(&self, a: &[u32], e: u64, out: &mut [u32]) -> Result<(), Error>
//!     pub fn frobenius(&self, a: &[u32], out: &mut [u32]) -> Result<(), Error>
//!     pub fn trace(&self, a: &[u32]) -> Result<u32, Error>
//!     pub fn norm(&self, a: &[u32]) -> Result<u32, Error>
//! }
//! ```
//!
//! An element is a slice of exactly `m` coefficients (the polynomial of degree below `m`,
//! lowest degree first), each below `p`. Each output `out` gets exactly `m` coefficients in
//! `out[..m]` (zeros included); `out[m..]` is set to zero. The modulus need not be
//! irreducible: then the ring is not a field, and `inv` of a zero divisor is
//! `Error::NoInverse` (the module `irreducible` tests the modulus).
//!
//! Inputs, checked first in the order of the arguments (`crate::error::{invalid,
//! check_room}`): `new`: every coefficient of `modulus` below `p`, then the trimmed `modulus`
//! of degree `1..=MAX_EXT_DEGREE` with leading coefficient 1 (else `InvalidInput` `"modulus"`);
//! methods: `a`, then `b`, exactly `m` entries each below `p` (else `InvalidInput` `"a"` /
//! `"b"`), then `out` at least `m` entries (`BufferTooSmall` `"out"`).
//!
//! Method (use `crate::poly::{Buf, add_buf, sub_buf, mul_mod_buf, pow_mod_buf, div_rem_buf}`):
//!
//! ```text
//! mul:       a b mod f                     pow: a^e mod f (a^0 = 1, also for a = 0)
//! inv:       extended Euclid on (f, a): s a + t f = g; g = 1 (a constant c != 0: scale by
//!            1/c) gives s mod f; a = 0 or deg g >= 1 gives NoInverse
//! frobenius: a^p mod f
//! trace:     the trace of the matrix M of the map y -> a y (column j = a x^j mod f), that is
//!            sum over j of the coefficient of x^j in a x^j mod f
//! norm:      the determinant of M mod p, by Gaussian elimination over GF(p) (a zero column
//!            pivot gives 0; a row swap negates)
//! ```
//!
//! For an irreducible `f`, `trace(a) = sum_{i<m} a^(p^i)` and `norm(a) = a^((p^m - 1)/(p - 1))`
//! (route X of the fixtures); the matrix definition holds for every monic `f`.
use crate::error::{Error, check_room, invalid};
use crate::field::Fp;
use crate::poly::{Buf, add_buf, div_rem_buf, mul_mod_buf, pow_mod_buf, sub_buf};
/// Largest supported extension degree; moduli have degree 1 through this bound.
/// # Example
/// ```
/// assert_eq!(ricemath_finite_fields_codes::ext::MAX_EXT_DEGREE, 32);
/// ```
pub const MAX_EXT_DEGREE: usize = 32;
/// Quotient algebra with a monic modulus; elements have exactly `degree()` coefficients below p.
/// # Example
/// ```
/// use ricemath_finite_fields_codes::{ext::ExtField, Fp}; assert_eq!(ExtField::new(Fp::new(2).unwrap(), &[1, 1, 1]).unwrap().degree(), 2);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExtField {
    field: Fp,
    m: usize,
    modulus: [u32; MAX_EXT_DEGREE + 1],
}
impl ExtField {
    /// Builds arithmetic on coefficient lists using a chosen polynomial for remainders. Use an
    /// irreducible polynomial when you need an extension field.
    ///
    /// Constructs `GF(p)[x]/(modulus)`, allowing trailing zeros and reducible moduli.
    ///
    /// # Usage
    ///
    /// Construct a quotient algebra over the checked prime field `field` (`p < 2^32`).
    /// `modulus` lists exact coefficients below `p`, lowest degree first; after trimming
    /// trailing zeros it must be monic of degree `m` in `1..=32`.
    /// Use [`crate::is_irreducible`] first when field laws are required: construction
    /// accepts reducible moduli too. Do not pass coefficients in highest-degree-first order.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `modulus` if any coefficient is at least `p`,
    /// or if its trimmed form is not monic of degree `1..=32`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::{Error, ExtField, Fp};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let f = ExtField::new(Fp::new(7)?, &[1, 0, 1])?;
    ///     assert_eq!(f.degree(), 2);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::degree`] gives the required element length; [`crate::is_irreducible`]
    /// checks whether the quotient is a field.
    ///
    /// Reading aid: [Polynomial quotient rings](https://en.wikipedia.org/wiki/Quotient_ring).
    ///
    /// # References
    /// - Method: `docs/methods/ext.md#extfieldnew`.
    pub fn new(field: Fp, modulus: &[u32]) -> Result<Self, Error> {
        if modulus.iter().any(|&c| c >= field.modulus()) {
            return Err(invalid("modulus", "each coefficient must be below p"));
        }
        let m = modulus
            .iter()
            .rposition(|&c| c != 0)
            .filter(|&d| (1..=MAX_EXT_DEGREE).contains(&d) && modulus.get(d) == Some(&1))
            .ok_or_else(|| invalid("modulus", "must be monic of degree 1..=32"))?;
        let mut result = Self {
            field,
            m,
            modulus: [0; MAX_EXT_DEGREE + 1],
        };
        for (dst, &src) in result.modulus.iter_mut().zip(modulus) {
            *dst = src;
        }
        Ok(result)
    }
    /// Returns how many coefficients each element of this algebra needs. Use it to size element
    /// slices and output buffers.
    ///
    /// Degree of the monic modulus, between 1 and 32; takes no element inputs.
    ///
    /// # Usage
    ///
    /// Use this to size element slices and output buffers: it returns the modulus degree
    /// `m` in `1..=32`, measured in polynomial powers, not the number of modulus entries.
    /// Use [`Self::new`] to choose the modulus; an element needs exactly `m` coefficients,
    /// while a trimmed modulus has `m + 1`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::{Error, ExtField, Fp};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let f = ExtField::new(Fp::new(2)?, &[0, 1])?;
    ///     assert_eq!(f.degree(), 1);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::new`] selects the modulus; [`Self::add`] writes an element of this length.
    ///
    /// Reading aid: [Polynomial quotient rings](https://en.wikipedia.org/wiki/Quotient_ring).
    ///
    /// # References
    /// - Method: `docs/methods/ext.md#extfielddegree`.
    #[must_use]
    pub const fn degree(&self) -> usize {
        self.m
    }
    fn check(&self, name: &'static str, a: &[u32]) -> Result<Buf, Error> {
        if a.len() != self.m || a.iter().any(|&c| c >= self.field.modulus()) {
            return Err(invalid(name, "must have m coefficients below p"));
        }
        Ok(Buf::from_slice(a))
    }
    /// Adds two coefficient lists in this algebra. Use it to combine elements represented with
    /// the same modulus polynomial.
    ///
    /// Coefficientwise sum; elements have m coefficients below p, out at least m.
    ///
    /// # Usage
    ///
    /// Use this for addition in the quotient algebra; use [`Self::sub`] for a difference.
    /// `a` and `b` each contain exactly `m = self.degree()` coefficients below `p`,
    /// lowest degree first, where `1 <= m <= 32`. These are exact residues, not floats.
    /// `out` needs at least `m` entries; any entries beyond `m` are zeroed.
    /// Pad short elements with zeros; trailing zeros still count toward their length.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `a`, then `b`, unless each has exactly `m`
    /// coefficients below `p`; then [`Error::BufferTooSmall`] if `out` has fewer
    /// than `m` entries. Inputs are checked before arithmetic.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::{Error, ExtField, Fp};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let f = ExtField::new(Fp::new(7)?, &[1, 0, 1])?;
    ///     let mut out = [0; 2];
    ///     f.add(&[6, 1], &[2, 3], &mut out)?;
    ///     assert_eq!(out, [1, 4]);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::sub`] subtracts; [`Self::mul`] multiplies modulo the modulus.
    ///
    /// Reading aid: [Polynomial quotient rings](https://en.wikipedia.org/wiki/Quotient_ring).
    ///
    /// # References
    /// - Method: `docs/methods/ext.md#extfieldadd`.
    pub fn add(&self, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<(), Error> {
        let (a, b) = (self.check("a", a)?, self.check("b", b)?);
        check_room("out", out, self.m)?;
        add_buf(self.field, &a, &b).write_to("out", out).map(|_| ())
    }
    /// Subtracts one coefficient list from another in this algebra. Use it to undo addition
    /// with the same modulus polynomial.
    ///
    /// Coefficientwise difference; input and output rules as for [`Self::add`].
    ///
    /// # Usage
    ///
    /// Use this for `a - b` in the quotient algebra; use [`Self::add`] for a sum.
    /// `a` and `b` each contain exactly `m = self.degree()` coefficients below `p`,
    /// lowest degree first, where `1 <= m <= 32`.
    /// `out` needs at least `m` entries; any entries beyond `m` are zeroed.
    /// Do not swap the operands or omit trailing zero coefficients.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `a`, then `b`, unless each has exactly `m`
    /// coefficients below `p`; then [`Error::BufferTooSmall`] if `out` has fewer
    /// than `m` entries. Inputs are checked before arithmetic.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::{Error, ExtField, Fp};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let f = ExtField::new(Fp::new(7)?, &[1, 0, 1])?;
    ///     let mut out = [0; 2];
    ///     f.sub(&[1, 0], &[2, 3], &mut out)?;
    ///     assert_eq!(out, [6, 4]);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::add`] adds; [`Self::mul`] multiplies modulo the modulus.
    ///
    /// Reading aid: [Polynomial quotient rings](https://en.wikipedia.org/wiki/Quotient_ring).
    ///
    /// # References
    /// - Method: `docs/methods/ext.md#extfieldsub`.
    pub fn sub(&self, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<(), Error> {
        let (a, b) = (self.check("a", a)?, self.check("b", b)?);
        check_room("out", out, self.m)?;
        sub_buf(self.field, &a, &b).write_to("out", out).map(|_| ())
    }
    /// Multiplies two elements and reduces their polynomial product using this algebra’s
    /// modulus. Use it for products in the chosen extension or quotient.
    ///
    /// Product modulo the modulus; input and output rules as for [`Self::add`].
    ///
    /// # Usage
    ///
    /// Use this for a product reduced modulo the stored modulus; use [`Self::pow`]
    /// for repeated multiplication of one element.
    /// `a` and `b` each contain exactly `m = self.degree()` coefficients below `p`,
    /// lowest degree first, where `1 <= m <= 32`.
    /// `out` needs at least `m` entries; any entries beyond `m` are zeroed.
    /// Do not use coefficientwise multiplication or omit trailing zero coefficients.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `a`, then `b`, unless each has exactly `m`
    /// coefficients below `p`; then [`Error::BufferTooSmall`] if `out` has fewer
    /// than `m` entries. Inputs are checked before arithmetic.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::{Error, ExtField, Fp};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let f = ExtField::new(Fp::new(7)?, &[1, 0, 1])?;
    ///     let mut out = [0; 2];
    ///     f.mul(&[0, 1], &[0, 1], &mut out)?;
    ///     assert_eq!(out, [6, 0]);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::pow`] raises to an integer power; [`Self::inv`] finds a multiplicative inverse.
    ///
    /// Reading aid: [Polynomial quotient rings](https://en.wikipedia.org/wiki/Quotient_ring).
    ///
    /// # References
    /// - Method: `docs/methods/ext.md#extfieldmul`.
    pub fn mul(&self, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<(), Error> {
        let (a, b) = (self.check("a", a)?, self.check("b", b)?);
        check_room("out", out, self.m)?;
        mul_mod_buf(self.field, &a, &b, &Buf::from_slice(&self.modulus))?
            .write_to("out", out)
            .map(|_| ())
    }
    /// Finds an element that multiplies the input to give one in this algebra. Use it to
    /// prepare division when that inverse exists.
    ///
    /// Inverse by extended Euclid; a has m coefficients below p, out at least m.
    ///
    /// # Usage
    ///
    /// Use this to invert a unit, then [`Self::mul`] to divide by that unit.
    /// `a` contains exactly `m = self.degree()` coefficients below `p`, lowest degree
    /// first, where `1 <= m <= 32`. `out` needs at least `m` entries; excess entries
    /// are zeroed. Zero has no inverse; with a reducible modulus, some nonzero elements
    /// also have no inverse. Use [`Self::pow`] for nonnegative powers.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] if `a` does not have exactly `m` coefficients
    /// below `p`; then [`Error::BufferTooSmall`] if `out` has fewer than `m` entries.
    /// [`Error::NoInverse`] if `a` is zero or a zero divisor modulo the modulus.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::{Error, ExtField, Fp};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let f = ExtField::new(Fp::new(7)?, &[1, 0, 1])?;
    ///     let mut out = [0; 2];
    ///     f.inv(&[0, 1], &mut out)?;
    ///     assert_eq!(out, [0, 6]);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::mul`] checks the inverse by multiplication; [`Self::norm`] is zero
    /// for elements that cannot be inverted.
    ///
    /// Reading aid: [Extended Euclidean algorithm](https://en.wikipedia.org/wiki/Extended_Euclidean_algorithm).
    ///
    /// # References
    /// - Method: `docs/methods/ext.md#extfieldinv`.
    /// - algorithm: `von zur Gathen and Gerhard 2013`, locator missing, not read.
    pub fn inv(&self, a: &[u32], out: &mut [u32]) -> Result<(), Error> {
        let a = self.check("a", a)?;
        check_room("out", out, self.m)?;
        let modulus = Buf::from_slice(&self.modulus);
        let (mut r, mut next, mut s, mut t) = (modulus, a, Buf::ZERO, Buf::constant(1));
        while let Some((q, rem)) = div_rem_buf(self.field, &r, &next) {
            let u = sub_buf(self.field, &s, &mul_mod_buf(self.field, &q, &t, &modulus)?);
            (r, next, s, t) = (next, rem, t, u);
        }
        if r.len() != 1 {
            return Err(Error::NoInverse);
        }
        let scale = self.field.inv(r.lead())?;
        for i in 0..self.m {
            s.set(i, self.field.mul(s.coeff(i), scale));
        }
        s.write_to("out", out).map(|_| ())
    }
    /// Raises an element to a whole-number power in this algebra. Use it for repeated
    /// multiplication with the chosen modulus polynomial.
    ///
    /// Power modulo the modulus, including 0^0 = 1; a has m coefficients below p, out at least m.
    ///
    /// # Usage
    ///
    /// Use this for `a^e` modulo the stored modulus; use [`Self::frobenius`] for `a^p`.
    /// `a` contains exactly `m = self.degree()` coefficients below `p`, lowest degree
    /// first, where `1 <= m <= 32`. `e` is a nonnegative integer exponent over the full
    /// `u64` range; use [`Self::inv`] for inversion rather than a negative exponent.
    /// `out` needs at least `m` entries; excess entries are zeroed.
    /// Exponent zero returns one even for the zero element.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] if `a` does not have exactly `m` coefficients
    /// below `p`; then [`Error::BufferTooSmall`] if `out` has fewer than `m` entries.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::{Error, ExtField, Fp};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let f = ExtField::new(Fp::new(7)?, &[1, 0, 1])?;
    ///     let mut out = [0; 2];
    ///     f.pow(&[0, 1], 4, &mut out)?;
    ///     assert_eq!(out, [1, 0]);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::frobenius`] specializes to exponent `p`; [`Self::inv`] inverts a unit.
    ///
    /// Reading aid: [Exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring).
    ///
    /// # References
    /// - Method: `docs/methods/ext.md#extfieldpow`.
    pub fn pow(&self, a: &[u32], e: u64, out: &mut [u32]) -> Result<(), Error> {
        let a = self.check("a", a)?;
        check_room("out", out, self.m)?;
        pow_mod_buf(self.field, &a, e, &Buf::from_slice(&self.modulus))?
            .write_to("out", out)
            .map(|_| ())
    }
    /// Raises an element to the power of the starting field’s prime. Use it to move between
    /// related elements in a finite field extension.
    ///
    /// Frobenius a^p; a has m coefficients below p, out at least m.
    ///
    /// # Usage
    ///
    /// Use this for the characteristic-`p` power map; use [`Self::pow`] for other powers.
    /// `a` contains exactly `m = self.degree()` coefficients below `p`, lowest degree
    /// first, where `1 <= m <= 32`. `out` needs at least `m` entries; excess entries
    /// are zeroed. This raises the whole element to `p`, not each coefficient in place.
    /// With a reducible modulus the map need not be invertible.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] if `a` does not have exactly `m` coefficients
    /// below `p`; then [`Error::BufferTooSmall`] if `out` has fewer than `m` entries.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::{Error, ExtField, Fp};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let f = ExtField::new(Fp::new(7)?, &[1, 0, 1])?;
    ///     let mut out = [0; 2];
    ///     f.frobenius(&[0, 1], &mut out)?;
    ///     assert_eq!(out, [0, 6]);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::pow`] accepts any `u64` exponent; [`Self::trace`] returns a base-field scalar.
    ///
    /// Reading aid: [Frobenius map](https://en.wikipedia.org/wiki/Frobenius_endomorphism).
    ///
    /// # References
    /// - Method: `docs/methods/ext.md#extfieldfrobenius`.
    pub fn frobenius(&self, a: &[u32], out: &mut [u32]) -> Result<(), Error> {
        self.pow(a, u64::from(self.field.modulus()), out)
    }
    fn matrix(&self, a: &Buf) -> Result<[[u32; MAX_EXT_DEGREE]; MAX_EXT_DEGREE], Error> {
        let mut rows = [[0; MAX_EXT_DEGREE]; MAX_EXT_DEGREE];
        let mut column = *a;
        for j in 0..self.m {
            for (i, row) in rows.iter_mut().take(self.m).enumerate() {
                if let Some(slot) = row.get_mut(j) {
                    *slot = column.coeff(i);
                }
            }
            column = mul_mod_buf(
                self.field,
                &column,
                &Buf::from_slice(&[0, 1]),
                &Buf::from_slice(&self.modulus),
            )?;
        }
        Ok(rows)
    }
    /// Adds the diagonal entries of the matrix describing multiplication by an element. Use it
    /// to obtain a scalar summary that also works for reducible moduli.
    ///
    /// Trace of multiplication by a, also for reducible moduli; a has m coefficients below p.
    ///
    /// # Usage
    ///
    /// Use this for the trace of the linear map `y -> a y` over the base field;
    /// use [`Self::norm`] for its determinant. `a` contains exactly
    /// `m = self.degree()` coefficients below `p`, lowest degree first (`1 <= m <= 32`).
    /// The result is a base-field residue below `p`, not an extension-element slice.
    /// The matrix definition applies to reducible moduli too; do not assume the
    /// conjugate-power sum formula unless the modulus is irreducible.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] if `a` does not have exactly `m` coefficients below `p`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::{Error, ExtField, Fp};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let f = ExtField::new(Fp::new(7)?, &[1, 0, 1])?;
    ///     assert_eq!(f.trace(&[3, 1])?, 6);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::norm`] computes the determinant instead; [`Self::frobenius`] computes `a^p`.
    ///
    /// Reading aid: [Field trace](https://en.wikipedia.org/wiki/Field_trace).
    ///
    /// # References
    /// - Method: `docs/methods/ext.md#extfieldtrace`.
    /// - formula: `Lidl and Niederreiter 1997`, locator missing, not read.
    pub fn trace(&self, a: &[u32]) -> Result<u32, Error> {
        let a = self.check("a", a)?;
        let mut sum = 0;
        for (i, row) in self.matrix(&a)?.iter().take(self.m).enumerate() {
            sum = self.field.add(sum, row.get(i).copied().unwrap_or(0));
        }
        Ok(sum)
    }
    /// Calculates the determinant of the matrix describing multiplication by an element. Use it
    /// to obtain a scalar summary that also works for reducible moduli.
    ///
    /// Determinant of multiplication by a, also for reducible moduli; a has m coefficients below p.
    ///
    /// # Usage
    ///
    /// Use this for the determinant of the linear map `y -> a y` over the base field;
    /// use [`Self::trace`] for its trace. `a` contains exactly
    /// `m = self.degree()` coefficients below `p`, lowest degree first (`1 <= m <= 32`).
    /// The result is a base-field residue below `p`, not an extension-element slice.
    /// A zero divisor has norm zero, which is a successful result. Do not assume the
    /// field power formula for a reducible modulus.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] if `a` does not have exactly `m` coefficients below `p`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::{Error, ExtField, Fp};
    ///
    /// fn main() -> Result<(), Error> {
    ///     let f = ExtField::new(Fp::new(7)?, &[1, 0, 1])?;
    ///     assert_eq!(f.norm(&[0, 1])?, 1);
    ///     Ok(())
    /// }
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::trace`] computes the trace instead; [`Self::inv`] inverts elements
    /// with nonzero norm.
    ///
    /// Reading aid: [Field norm](https://en.wikipedia.org/wiki/Field_norm).
    ///
    /// # References
    /// - Method: `docs/methods/ext.md#extfieldnorm`.
    /// - formula: `Lidl and Niederreiter 1997`, locator missing, not read.
    pub fn norm(&self, a: &[u32]) -> Result<u32, Error> {
        let a = self.check("a", a)?;
        let mut rows = self.matrix(&a)?;
        let mut det = 1;
        for k in 0..self.m {
            let pivot = (k..self.m).find(|&i| rows.get(i).and_then(|r| r.get(k)) != Some(&0));
            let Some(pivot) = pivot else {
                return Ok(0);
            };
            if pivot != k {
                rows.swap(k, pivot);
                det = self.field.neg(det);
            }
            let row = rows.get(k).copied().unwrap_or([0; MAX_EXT_DEGREE]);
            det = self.field.mul(det, row.get(k).copied().unwrap_or(0));
            let inverse = self.field.inv(row.get(k).copied().unwrap_or(0))?;
            for target in rows.iter_mut().take(self.m).skip(k + 1) {
                let scale = self.field.mul(target.get(k).copied().unwrap_or(0), inverse);
                for (dst, src) in target.iter_mut().zip(row).take(self.m).skip(k) {
                    *dst = self.field.sub(*dst, self.field.mul(scale, src));
                }
            }
        }
        Ok(det)
    }
    /// Finds the smallest monic polynomial that becomes zero at an element. Use it to describe
    /// that element using coefficients from the starting field.
    ///
    /// Monic polynomial of least degree annihilating `a`, lowest coefficient first.
    ///
    /// # Usage
    /// Pass exactly `m` coefficients below `p`; `out` needs at least `m + 1` entries.
    /// Returns degree plus one and zeros the remaining output, for any monic modulus.
    ///
    /// # Errors
    /// Checks `a` first ([`Error::InvalidInput`]), then `out` ([`Error::BufferTooSmall`]).
    ///
    /// # Examples
    /// ```
    /// use ricemath_finite_fields_codes::{ExtField, Fp};
    /// let f = ExtField::new(Fp::new(2)?, &[1, 1, 1])?;
    /// let mut g = [0; 3];
    /// assert_eq!(f.min_poly(&[0, 1], &mut g)?, 3);
    /// assert_eq!(g, [1, 1, 1]);
    /// # Ok::<(), ricemath_finite_fields_codes::Error>(())
    /// ```
    /// # See also
    /// [`Self::order`] computes the multiplicative order; [`Self::pow`] evaluates powers.
    ///
    /// Reading aid: [Minimal polynomials](https://en.wikipedia.org/wiki/Minimal_polynomial_(field_theory)).
    ///
    /// # References
    /// - Method: `docs/methods/ext.md#extfieldmin_poly`.
    /// - algorithm: `Lidl and Niederreiter 1997`, locator missing, not read.
    pub fn min_poly(&self, a: &[u32], out: &mut [u32]) -> Result<usize, Error> {
        let a = self.check("a", a)?;
        check_room("out", out, self.m + 1)?;
        let modulus = Buf::from_slice(&self.modulus);
        let mut rows = [[0; MAX_EXT_DEGREE + 1]; MAX_EXT_DEGREE + 1];
        let mut power = Buf::constant(1);
        for j in 0..=self.m {
            for (i, row) in rows.iter_mut().take(self.m).enumerate() {
                if let Some(slot) = row.get_mut(j) {
                    *slot = power.coeff(i);
                }
            }
            power = mul_mod_buf(self.field, &power, &a, &modulus)?;
        }
        for k in 0..=self.m {
            let pivot = (k..self.m).find(|&i| rows.get(i).and_then(|r| r.get(k)) != Some(&0));
            let Some(pivot) = pivot else {
                out.fill(0);
                for (dst, row) in out.iter_mut().zip(rows).take(k) {
                    *dst = self.field.neg(row.get(k).copied().unwrap_or(0));
                }
                if let Some(dst) = out.get_mut(k) {
                    *dst = 1;
                }
                return Ok(k + 1);
            };
            rows.swap(k, pivot);
            let mut row = rows.get(k).copied().unwrap_or([0; MAX_EXT_DEGREE + 1]);
            let inverse = self.field.inv(row.get(k).copied().unwrap_or(0))?;
            for c in &mut row {
                *c = self.field.mul(*c, inverse);
            }
            for (i, target) in rows.iter_mut().take(self.m).enumerate() {
                if i == k {
                    *target = row;
                } else {
                    let scale = target.get(k).copied().unwrap_or(0);
                    for (dst, src) in target.iter_mut().zip(row) {
                        *dst = self.field.sub(*dst, self.field.mul(scale, src));
                    }
                }
            }
        }
        Err(Error::NoValue {
            reason: "no dependence found",
        })
    }
    /// Finds the repeating cycle length of an element’s powers within the stated group order.
    /// Use it to test multiplicative behavior in a finite field extension.
    ///
    /// Multiplicative order among the divisors of `p^m - 1`.
    ///
    /// # Usage
    /// Pass exactly `m` coefficients below `p`. For reducible moduli only elements
    /// whose order divides `p^m - 1` have a result.
    ///
    /// # Errors
    /// Checks `a` first ([`Error::InvalidInput`]); [`Error::Overflow`] if `p^m - 1`
    /// exceeds `u64`; [`Error::NoValue`] if `a^(p^m - 1) != 1`, including zero.
    ///
    /// # Examples
    /// ```
    /// use ricemath_finite_fields_codes::{ExtField, Fp};
    /// let f = ExtField::new(Fp::new(2)?, &[1, 1, 1])?;
    /// assert_eq!(f.order(&[0, 1])?, 3);
    /// # Ok::<(), ricemath_finite_fields_codes::Error>(())
    /// ```
    /// # See also
    /// [`Self::min_poly`] gives an annihilating polynomial; [`Self::pow`] computes powers.
    ///
    /// Reading aid: [Multiplicative order](https://en.wikipedia.org/wiki/Multiplicative_order).
    ///
    /// # References
    /// - Method: `docs/methods/ext.md#extfieldorder`.
    /// - algorithm: `Lidl and Niederreiter 1997`, locator missing, not read.
    pub fn order(&self, a: &[u32]) -> Result<u64, Error> {
        let a = self.check("a", a)?;
        let overflow = Error::Overflow {
            reason: "p^m - 1 exceeds u64",
        };
        let size = u128::from(self.field.modulus())
            .checked_pow(u32::try_from(self.m).map_err(|_| overflow)?)
            .and_then(|n| n.checked_sub(1))
            .ok_or(overflow)?;
        let mut e = u64::try_from(size).map_err(|_| overflow)?;
        let modulus = Buf::from_slice(&self.modulus);
        let is_one = |n| -> Result<bool, Error> {
            Ok(pow_mod_buf(self.field, &a, n, &modulus)?.as_slice() == [1])
        };
        if !is_one(e)? {
            return Err(Error::NoValue {
                reason: "a^(p^m - 1) must equal one",
            });
        }
        let mut primes = [0; crate::field::MAX_PRIME_FACTORS];
        let count = crate::field::distinct_prime_factors(e, &mut primes);
        for &q in primes.iter().take(count) {
            while e % q == 0 && is_one(e / q)? {
                e /= q;
            }
        }
        Ok(e)
    }
}
