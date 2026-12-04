//! Mutation regressions for field arithmetic, binary codes and factor output boundaries.
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::{
    Error, Factor, Fp,
    bch::{bch_encode, bch_syndromes, cyclic_encode},
    factor::equal_degree_factorization,
    sqfree::{distinct_degree_factorization, squarefree_factorization},
};

#[test]
fn cyclic_zero_generator_is_rejected() {
    // Given g = 0, when encoding, then validation rejects it before taking its logarithm.
    assert!(matches!(
        cyclic_encode(7, 0, 0),
        Err(Error::InvalidInput { name: "g", .. })
    ));
}

#[test]
fn equal_degree_accepts_exact_output_capacity() {
    // Given (x+1)(x+2) over GF(3), when splitting into two slots, then both roots survive.
    let field = Fp::new(3).unwrap();
    let mut out = [Factor::EMPTY; 2];
    assert_eq!(
        equal_degree_factorization(field, &[2, 0, 1], 1, &mut out),
        Ok(2)
    );
    assert_eq!(out[0].poly(), &[1, 1]);
    assert_eq!(out[1].poly(), &[2, 1]);
    assert!(out.iter().all(|g| g.multiplicity == 1));
    // The two rootless binary cubics multiply to 1+x+...+x^6; here d is not one.
    let binary = Fp::new(2).unwrap();
    let mut cubics = [Factor::EMPTY; 2];
    assert_eq!(
        equal_degree_factorization(binary, &[1; 7], 3, &mut cubics),
        Ok(2)
    );
    assert_eq!(cubics[0].poly(), &[1, 1, 0, 1]);
    assert_eq!(cubics[1].poly(), &[1, 0, 1, 1]);
    assert!(cubics.iter().all(|g| g.multiplicity == 1));
    assert_eq!(
        equal_degree_factorization(field, &[2, 0, 1], 1, &mut out[..1]),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 2
        })
    );
}

#[test]
fn constant_and_linear_factorization_boundaries() {
    // Given constants or x, when grouping factors, then only x produces a nonempty part.
    let field = Fp::new(3).unwrap();
    for group in [squarefree_factorization, distinct_degree_factorization] {
        let mut out = [Factor {
            multiplicity: 99,
            ..Factor::EMPTY
        }; 2];
        assert_eq!(group(field, &[2], &mut out), Ok(0));
        assert_eq!(out, [Factor::EMPTY; 2]);
        assert_eq!(group(field, &[0, 2], &mut out), Ok(1));
        assert_eq!(out[0].poly(), &[0, 1]);
        assert_eq!(out[0].multiplicity, 1);
        assert_eq!(out[1], Factor::EMPTY);
        assert_eq!(group(field, &[2], &mut []), Ok(0));
    }
}

#[test]
fn reduced_subtraction_at_largest_modulus() {
    // Given arbitrary u32 representatives, when subtracting, then congruent inputs cancel.
    let field = Fp::new(4_294_967_291).unwrap();
    assert_eq!(field.sub(u32::MAX, 4), 0);
    assert_eq!(field.sub(0, u32::MAX), 4_294_967_287);
    assert_eq!(field.sub(u32::MAX, 0), 4);
}

#[test]
fn highest_bch_message_and_single_low_bit_syndromes() {
    // Given the repetition BCH code of length 3, when encoding 1, then all bits are one.
    assert_eq!(bch_encode(2, 7, 1, 1), Ok(7));
    let mut out = [99; 3];
    // Given the polynomial 1, when evaluated at every syndrome point, then each value is 1.
    assert_eq!(bch_syndromes(2, 7, 1, 1, &mut out), Ok(()));
    assert_eq!(out, [1, 1, 0]);
    // x+1 at alpha and alpha² in GF(4): alpha+1 and alpha²+1 = alpha.
    assert_eq!(bch_syndromes(2, 7, 1, 3, &mut out), Ok(()));
    assert_eq!(out, [3, 2, 0]);
}
