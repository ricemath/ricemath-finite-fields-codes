//! The extension field `GF(p^m) = GF(p)[x] / (f)` for a monic modulus `f` of degree `m`.
//!
//! Status: planned. Row `EXT-FIELD-GF-P-M-ARITHMETIC` writes this module and its test file
//! `tests/ext.rs`, and sets `status: implemented` in `spec/ext.yaml`. Nothing else is in this
//! file yet.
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
