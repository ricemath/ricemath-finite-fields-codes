//! The error type of every function, and the shared input checks.
//!
//! Design point C4 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: a modulus that is not prime, a coefficient that is not below the
    /// modulus, a degree or a size outside its range, a slice of the wrong length, or an input
    /// that does not have a property the function needs (for example a polynomial that is not
    /// square-free).
    InvalidInput {
        /// The name of the argument, as in the signature of the function.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// An output slice of the caller is too short.
    BufferTooSmall {
        /// The name of the output argument.
        name: &'static str,
        /// The number of entries the function needs.
        needed: usize,
    },
    /// The element or polynomial has no inverse (zero, or not coprime to the modulus).
    NoInverse,
    /// The inputs are valid, but the quantity is not defined for them (for example a bound
    /// whose condition does not hold).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// An exact result or an intermediate value does not fit the integer type of the function.
    Overflow {
        /// Which quantity.
        reason: &'static str,
    },
    /// A decoder found no codeword within its correction radius.
    DecodingFailure,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::BufferTooSmall { name, needed } => {
                write!(f, "output {name} is too short: {needed} entries needed")
            }
            Self::NoInverse => write!(f, "no inverse"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::Overflow { reason } => write!(f, "overflow: {reason}"),
            Self::DecodingFailure => write!(f, "no codeword within the correction radius"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] of the argument `name`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks that the output slice `name` has at least `needed` entries.
pub(crate) fn check_room<T>(name: &'static str, out: &[T], needed: usize) -> Result<(), Error> {
    if out.len() >= needed {
        Ok(())
    } else {
        Err(Error::BufferTooSmall { name, needed })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_room, invalid};

    #[test]
    fn room_and_invalid() {
        assert_eq!(check_room("out", &[0_u32; 3], 3), Ok(()));
        assert_eq!(
            check_room("out", &[0_u32; 2], 3),
            Err(Error::BufferTooSmall {
                name: "out",
                needed: 3
            })
        );
        assert!(matches!(
            invalid("p", "x"),
            Error::InvalidInput { name: "p", .. }
        ));
    }
}
