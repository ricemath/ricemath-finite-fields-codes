//! The extension field `GF(p^m) = GF(p)[x] / (f)` for a monic modulus `f` of degree `m`.
//!
//! Status: implemented. Row `EXT-FIELD-GF-P-M-ARITHMETIC` writes this module and its test file
//! `tests/ext.rs`, and sets `status: implemented` in `spec/ext.yaml`.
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
///
/// # Example
/// ```
/// assert_eq!(ricemath_finite_fields_codes::ext::MAX_EXT_DEGREE, 32);
/// ```
pub const MAX_EXT_DEGREE: usize = 32;

/// Quotient algebra with a monic modulus; elements have exactly `degree()` coefficients below p.
///
/// # Example
/// ```
/// use ricemath_finite_fields_codes::{ext::ExtField, Fp};
/// assert_eq!(ExtField::new(Fp::new(2).unwrap(), &[1, 1, 1]).unwrap().degree(), 2);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExtField {
    field: Fp,
    m: usize,
    modulus: [u32; MAX_EXT_DEGREE + 1],
}

impl ExtField {
    /// Constructs GF(p)[x]/(modulus), allowing trailing zeros and reducible moduli.
    /// # Errors
    /// `InvalidInput` modulus unless coefficients are below p and the trimmed modulus is monic of degree 1..=32.
    /// # Example
    /// ```
    /// use ricemath_finite_fields_codes::{ext::ExtField, Fp};
    /// assert_eq!(ExtField::new(Fp::new(7).unwrap(), &[1, 0, 1]).unwrap().degree(), 2);
    /// ```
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

    /// Degree of the monic modulus, between 1 and 32; takes no element inputs.
    /// # Example
    /// ```
    /// use ricemath_finite_fields_codes::{ext::ExtField, Fp};
    /// assert_eq!(ExtField::new(Fp::new(2).unwrap(), &[0, 1]).unwrap().degree(), 1);
    /// ```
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

    fn modulus(&self) -> Buf {
        Buf::from_slice(&self.modulus)
    }

    fn write(a: &Buf, out: &mut [u32]) -> Result<(), Error> {
        a.write_to("out", out).map(|_| ())
    }

    /// Coefficientwise sum; elements have m coefficients below p, out at least m.
    /// # Errors
    /// `InvalidInput` a then b; `BufferTooSmall` out, checked before arithmetic.
    /// # Example
    /// ```
    /// use ricemath_finite_fields_codes::{ext::ExtField, Fp};
    /// let f = ExtField::new(Fp::new(7).unwrap(), &[1, 0, 1]).unwrap();
    /// let mut o = [0; 2]; f.add(&[6, 1], &[2, 3], &mut o).unwrap(); assert_eq!(o, [1, 4]);
    /// ```
    pub fn add(&self, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<(), Error> {
        let (a, b) = (self.check("a", a)?, self.check("b", b)?);
        check_room("out", out, self.m)?;
        Self::write(&add_buf(self.field, &a, &b), out)
    }

    /// Coefficientwise difference; input and output rules as for [`Self::add`].
    /// # Errors
    /// `InvalidInput` a then b; `BufferTooSmall` out, checked before arithmetic.
    /// # Example
    /// ```
    /// use ricemath_finite_fields_codes::{ext::ExtField, Fp};
    /// let f = ExtField::new(Fp::new(7).unwrap(), &[1, 0, 1]).unwrap();
    /// let mut o = [0; 2]; f.sub(&[1, 0], &[2, 3], &mut o).unwrap(); assert_eq!(o, [6, 4]);
    /// ```
    pub fn sub(&self, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<(), Error> {
        let (a, b) = (self.check("a", a)?, self.check("b", b)?);
        check_room("out", out, self.m)?;
        Self::write(&sub_buf(self.field, &a, &b), out)
    }

    /// Product modulo the modulus; input and output rules as for [`Self::add`].
    /// # Errors
    /// `InvalidInput` a then b; `BufferTooSmall` out, checked before arithmetic.
    /// # Example
    /// ```
    /// use ricemath_finite_fields_codes::{ext::ExtField, Fp};
    /// let f = ExtField::new(Fp::new(7).unwrap(), &[1, 0, 1]).unwrap();
    /// let mut o = [0; 2]; f.mul(&[0, 1], &[0, 1], &mut o).unwrap(); assert_eq!(o, [6, 0]);
    /// ```
    pub fn mul(&self, a: &[u32], b: &[u32], out: &mut [u32]) -> Result<(), Error> {
        let (a, b) = (self.check("a", a)?, self.check("b", b)?);
        check_room("out", out, self.m)?;
        Self::write(&mul_mod_buf(self.field, &a, &b, &self.modulus())?, out)
    }

    /// Inverse by extended Euclid; a has m coefficients below p, out at least m.
    /// # Errors
    /// `InvalidInput` a, then `BufferTooSmall` out; `NoInverse` for zero or a zero divisor.
    /// # Example
    /// ```
    /// use ricemath_finite_fields_codes::{ext::ExtField, Fp};
    /// let f = ExtField::new(Fp::new(7).unwrap(), &[1, 0, 1]).unwrap();
    /// let mut o = [0; 2]; f.inv(&[0, 1], &mut o).unwrap(); assert_eq!(o, [0, 6]);
    /// ```
    pub fn inv(&self, a: &[u32], out: &mut [u32]) -> Result<(), Error> {
        let a = self.check("a", a)?;
        check_room("out", out, self.m)?;
        let modulus = self.modulus();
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
        Self::write(&s, out)
    }

    /// Power modulo the modulus, including 0^0 = 1; a has m coefficients below p, out at least m.
    /// # Errors
    /// `InvalidInput` a, then `BufferTooSmall` out, checked before arithmetic.
    /// # Example
    /// ```
    /// use ricemath_finite_fields_codes::{ext::ExtField, Fp};
    /// let f = ExtField::new(Fp::new(7).unwrap(), &[1, 0, 1]).unwrap();
    /// let mut o = [0; 2]; f.pow(&[0, 1], 4, &mut o).unwrap(); assert_eq!(o, [1, 0]);
    /// ```
    pub fn pow(&self, a: &[u32], e: u64, out: &mut [u32]) -> Result<(), Error> {
        let a = self.check("a", a)?;
        check_room("out", out, self.m)?;
        Self::write(&pow_mod_buf(self.field, &a, e, &self.modulus())?, out)
    }

    /// Frobenius a^p; a has m coefficients below p, out at least m.
    /// # Errors
    /// `InvalidInput` a, then `BufferTooSmall` out, checked before arithmetic.
    /// # Example
    /// ```
    /// use ricemath_finite_fields_codes::{ext::ExtField, Fp};
    /// let f = ExtField::new(Fp::new(7).unwrap(), &[1, 0, 1]).unwrap();
    /// let mut o = [0; 2]; f.frobenius(&[0, 1], &mut o).unwrap(); assert_eq!(o, [0, 6]);
    /// ```
    pub fn frobenius(&self, a: &[u32], out: &mut [u32]) -> Result<(), Error> {
        self.pow(a, u64::from(self.field.modulus()), out)
    }

    fn matrix(&self, a: &Buf) -> Result<[[u32; MAX_EXT_DEGREE]; MAX_EXT_DEGREE], Error> {
        let mut rows = [[0; MAX_EXT_DEGREE]; MAX_EXT_DEGREE];
        for j in 0..self.m {
            let mut basis = Buf::ZERO;
            basis.set(j, 1);
            let column = mul_mod_buf(self.field, a, &basis, &self.modulus())?;
            for (i, row) in rows.iter_mut().take(self.m).enumerate() {
                if let Some(slot) = row.get_mut(j) {
                    *slot = column.coeff(i);
                }
            }
        }
        Ok(rows)
    }

    /// Trace of multiplication by a, also for reducible moduli; a has m coefficients below p.
    /// # Errors
    /// `InvalidInput` a when its length or coefficients are invalid.
    /// # Example
    /// ```
    /// use ricemath_finite_fields_codes::{ext::ExtField, Fp};
    /// let f = ExtField::new(Fp::new(7).unwrap(), &[1, 0, 1]).unwrap();
    /// assert_eq!(f.trace(&[3, 1]), Ok(6));
    /// ```
    pub fn trace(&self, a: &[u32]) -> Result<u32, Error> {
        let a = self.check("a", a)?;
        Ok(self
            .matrix(&a)?
            .iter()
            .take(self.m)
            .enumerate()
            .fold(0, |sum, (i, row)| {
                self.field.add(sum, row.get(i).copied().unwrap_or(0))
            }))
    }

    /// Determinant of multiplication by a, also for reducible moduli; a has m coefficients below p.
    /// # Errors
    /// `InvalidInput` a when its length or coefficients are invalid.
    /// # Example
    /// ```
    /// use ricemath_finite_fields_codes::{ext::ExtField, Fp};
    /// let f = ExtField::new(Fp::new(7).unwrap(), &[1, 0, 1]).unwrap();
    /// assert_eq!(f.norm(&[0, 1]), Ok(1));
    /// ```
    pub fn norm(&self, a: &[u32]) -> Result<u32, Error> {
        let a = self.check("a", a)?;
        let mut rows = self.matrix(&a)?;
        let mut det = 1;
        for k in 0..self.m {
            let Some(pivot) = rows
                .iter()
                .take(self.m)
                .enumerate()
                .skip(k)
                .find_map(|(i, row)| (row.get(k).copied().unwrap_or(0) != 0).then_some(i))
            else {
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
}
