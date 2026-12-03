//! Regression tests for field arithmetic mutation boundaries.

#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::{Error, Fp};

/// Subtraction accepts unreduced operands, including the largest u32.
#[test]
fn subtraction_unreduced_operands() -> Result<(), Error> {
    let f = Fp::new(7)?;
    assert_eq!(f.sub(15, 9), 6);
    assert_eq!(f.sub(9, 15), 1);
    assert_eq!(f.sub(u32::MAX, u32::MAX), 0);
    let f = Fp::new(4_294_967_291)?;
    // u32::MAX is four in this field.
    assert_eq!(f.sub(u32::MAX, 3), 1);
    assert_eq!(f.sub(3, u32::MAX), 4_294_967_290);
    Ok(())
}
