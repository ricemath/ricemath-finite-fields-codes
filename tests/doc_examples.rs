//! The Rust code blocks of the documentation pages, one test per block (page and block name).

use ricemath_finite_fields_codes::Error;

#[test]
fn readme_reed_solomon_quick_start() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{Fp, rs_decode, rs_encode};

    let gf7 = Fp::new(7)?;
    let (mut sent, mut fixed) = ([0; 6], [0; 6]);
    rs_encode(gf7, 6, 2, 3, &[4, 5], &mut sent)?; // n = 6, k = 2, alpha = 3
    let mut received = sent;
    received[0] = gf7.add(received[0], 1);
    received[3] = gf7.add(received[3], 2);
    let errors = rs_decode(gf7, 6, 2, 3, &received, &mut fixed)?;
    assert_eq!((errors, fixed), (2, sent));
    assert_eq!(fixed[2..], [4, 5]); // the message is in the high positions
    Ok(())
}

#[test]
fn readme_errors_and_input_rules() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{Error, Fp, plotkin_bound};

    assert_eq!(Fp::new(13)?.inv(0), Err(Error::NoInverse));
    assert!(matches!(Fp::new(12), Err(Error::InvalidInput { .. })));
    assert!(matches!(plotkin_bound(10, 2), Err(Error::NoValue { .. })));
    Ok(())
}
