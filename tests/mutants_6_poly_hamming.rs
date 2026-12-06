//! Regression checks for polynomial convolution and code boundary diagnostics.

#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::{Error, Fp, hamming, poly, reed_muller, reed_solomon};

#[test]
fn multiplication_preserves_constant_and_linear_terms() {
    // (1 + x)(1 - x) = 1 - x^2 over GF(7), including both endpoint coefficients.
    let mut out = [9; 5];
    assert_eq!(
        poly::mul(Fp::new(7).unwrap(), &[1, 1], &[1, 6], &mut out),
        Ok(3)
    );
    assert_eq!(out, [1, 0, 6, 0, 0]);
}

#[test]
fn generator_reports_full_required_capacity() {
    let field = Fp::new(7).unwrap();
    for capacity in 0..5 {
        let mut out = vec![9; capacity];
        assert_eq!(
            reed_solomon::rs_generator(field, 6, 2, 3, &mut out),
            Err(Error::BufferTooSmall {
                name: "out",
                needed: 5,
            })
        );
        assert!(out.iter().all(|&v| v == 9));
    }
}

#[test]
fn hamming_boundary_bits_and_extended_parity() {
    // The all-one word has even intersection with each parity-check row.
    assert_eq!(hamming::hamming_encode(6, (1 << 57) - 1), Ok(u64::MAX >> 1));
    assert_eq!(hamming::hamming_syndrome(6, u64::MAX >> 1), Ok(0));
    assert_eq!(
        hamming::extended_hamming_encode(6, (1 << 57) - 1),
        Ok(u64::MAX)
    );
    let decoded = hamming::extended_hamming_decode(6, u64::MAX ^ (1 << 63)).unwrap();
    assert_eq!(
        (decoded.codeword, decoded.message, decoded.errors),
        (u64::MAX, (1 << 57) - 1, 1)
    );
}

#[test]
fn majority_tie_is_failure_and_transform_tie_chooses_least_word() {
    assert_eq!(
        reed_muller::rm_decode(0, 2, 0b0011),
        Err(Error::DecodingFailure)
    );
    let decoded = reed_muller::rm1_decode_soft(2, &[0; 4]).unwrap();
    assert_eq!(
        (decoded.codeword, decoded.message, decoded.errors),
        (0, 0, 0)
    );
}
