//! Exact generated rows and minimal-polynomial/order properties in quotient algebras.
#[cfg(test)]
mod common;
use ricemath_finite_fields_codes::{Error, ExtField, Fp, is_irreducible};

#[test]
fn checks_before_arithmetic() {
    let f = ExtField::new(Fp::new(2).unwrap(), &[1, 1, 1]).unwrap();
    assert!(matches!(f.min_poly(&[], &mut []), Err(Error::InvalidInput { name: "a", .. })));
    assert!(matches!(f.order(&[2, 0]), Err(Error::InvalidInput { name: "a", .. })));
    assert_eq!(f.min_poly(&[0, 1], &mut [0; 2]), Err(Error::BufferTooSmall { name: "out", needed: 3 }));
}
