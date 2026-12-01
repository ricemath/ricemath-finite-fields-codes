//! Exact finite-field and coding-theory math: the prime field GF(p) and the extension fields
//! GF(p^m), polynomials over GF(p) with irreducibility tests and factoring, Hamming,
//! Reed-Muller, Reed-Solomon and binary BCH codes, weight distributions, the dual weight
//! distribution (the `MacWilliams` identity) and bounds on the size of codes.
//!
//! Every value is an exact integer: there is no floating-point arithmetic and no tolerance.
//! Sizes are fixed and small (`p < 2^32`, polynomial degree at most [`MAX_DEGREE`], binary
//! codewords in a `u64`); results go to caller slices or are returned by value. A function
//! returns its value or an [`Error`].
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`field`] and [`poly`] are written. Each other function module holds the
//! description of the functions that a row writes; functions are called by their module path,
//! for example `ricemath_finite_fields_codes::poly::gcd`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing and has no
//! dependency.
//!
//! ```
//! use ricemath_finite_fields_codes::{Fp, poly};
//! let f = Fp::new(13).unwrap();
//! assert_eq!(f.inv(5), Ok(8));
//! assert_eq!(f.primitive_root(), 2);
//! // x^3 + 2x + 1 at x = 3: 27 + 6 + 1 = 34 = 8 mod 13.
//! assert_eq!(poly::eval(f, &[1, 2, 0, 1], 3), Ok(8));
//! ```
//! Root paths cover every function module (polynomial arithmetic stays under `poly`).
//!
//! ```
//! use ricemath_finite_fields_codes as ff;
//! let f = ff::Fp::new(2)?;
//! let _extension = ff::ExtField::new(f, &[1, 1, 1])?;
//! assert!(ff::MAX_EXT_DEGREE >= 2);
//! assert!(ff::is_prime(2));
//! assert_eq!(ff::poly::eval(f, &[1, 1], 1)?, 0);
//! assert!(ff::is_irreducible(f, &[1, 1, 1])?);
//! let mut factors = [ff::Factor::EMPTY; ff::MAX_LEN];
//! ff::squarefree_factorization(f, &[1, 1, 1], &mut factors)?;
//! ff::factor(f, &[1, 1, 1], &mut factors)?;
//! assert_eq!(ff::hamming_encode(3, 0)?, 0);
//! assert_eq!(ff::rm_dimension(1, 3)?, 4);
//! assert_eq!(ff::krawtchouk(2, 3, 0, 0)?, 1);
//! assert_eq!(ff::sphere_volume(2, 3, 0)?, 1);
//! let mut out = [0; ff::MAX_LEN];
//! let prime = ff::Fp::new(7)?;
//! ff::rs_generator(prime, 6, 2, 3, &mut out)?;
//! assert_eq!(ff::rs_decode(prime, 6, 2, 3, &[0; 6], &mut out)?, 0);
//! assert_eq!(ff::bch_encode(3, 11, 1, 0)?, 0);
//! assert_eq!(ff::bch_decode(3, 11, 1, 0)?.codeword, 0);
//! # Ok::<(), ff::Error>(())
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod types;

pub mod field;
pub mod poly;

pub mod bch;
pub mod bch_decode;
pub mod bounds;
pub mod ext;
pub mod factor;
pub mod hamming;
pub mod irreducible;
pub mod reed_muller;
pub mod reed_solomon;
pub mod rs_decode;
pub mod sqfree;
pub mod weights;

pub use error::Error;
pub use field::Fp;
pub use types::{BinaryDecoded, Factor, MAX_DEGREE, MAX_LEN};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use field::is_prime;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.contains('.'));
    }
}
