//! Exact boundary regressions for BCH, cyclic codes and factor group output.
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::{
    Error, Factor, Fp,
    bch::{bch_encode, bch_syndromes, cyclic_encode, qr_generators},
    factor::equal_degree_factorization,
    sqfree::{distinct_degree_factorization, squarefree_factorization},
};

#[test]
fn invalid_cyclic_arguments_preserve_validation_order() {
    // Given invalid arguments, when encoding, then the earliest argument is named.
    for (n, g, message, name) in [
        (1, 0, u64::MAX, "n"),
        (64, 0, 0, "n"),
        (7, 1, u64::MAX, "g"),
        (7, 2, 0, "g"),
        (7, 128, 0, "g"),
        (7, 3, 64, "message"),
    ] {
        assert!(matches!(cyclic_encode(n, g, message),
            Err(Error::InvalidInput { name: actual, .. }) if actual == name));
    }
    // x+1 generates the even-weight code; its parity bit is the message parity.
    for message in 0_u64..64 {
        let word = cyclic_encode(7, 3, message).unwrap();
        assert_eq!(word >> 1, message);
        assert_eq!(word.count_ones() % 2, 0);
    }
}

#[test]
fn qr_input_boundaries_reject_composites_and_wrong_residues() {
    // Given inadmissible lengths, when constructing QR codes, then n is rejected.
    for n in [0, 6, 8, 9, 15, 25, 49, 63, 64] {
        assert!(matches!(
            qr_generators(n),
            Err(Error::InvalidInput { name: "n", .. })
        ));
    }
}

#[test]
fn bch_syndrome_errors_do_not_write_the_buffer() {
    // Given an out-of-range word or short buffer, when checking, then out is intact.
    let mut out = [99; 1];
    assert!(matches!(
        bch_syndromes(2, 7, 1, 8, &mut out),
        Err(Error::InvalidInput { name: "word", .. })
    ));
    assert_eq!(out, [99]);
    assert_eq!(
        bch_syndromes(2, 7, 1, 1, &mut out),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 2
        })
    );
    assert_eq!(out, [99]);
    assert!(matches!(
        bch_encode(2, 7, u32::MAX, 0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
}

#[test]
fn factor_output_capacity_is_checked_before_writing() {
    // x(x+1) over GF(2) needs two factors, but only one degree/multiplicity group.
    let field = Fp::new(2).unwrap();
    let marker = Factor {
        multiplicity: 93,
        ..Factor::EMPTY
    };
    let mut out = [marker];
    assert_eq!(
        equal_degree_factorization(field, &[0, 1, 1], 1, &mut out),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 2
        })
    );
    assert_eq!(out, [marker]);
    for group in [squarefree_factorization, distinct_degree_factorization] {
        assert_eq!(group(field, &[0, 1, 1], &mut out), Ok(1));
        assert_eq!(out[0].poly(), &[0, 1, 1]);
        assert_eq!(out[0].multiplicity, 1);
        assert_eq!(group(field, &[1], &mut []), Ok(0));
    }
}
