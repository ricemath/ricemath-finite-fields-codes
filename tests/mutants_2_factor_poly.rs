//! Boundary checks for factoring and stack polynomial mutation gaps.
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::{
    Error, Factor, Fp,
    factor::equal_degree_factorization,
    poly,
    sqfree::{distinct_degree_factorization, squarefree_factorization},
};

#[test]
fn equal_degree_short_output_is_unchanged() {
    let marker = Factor {
        multiplicity: 91,
        ..Factor::EMPTY
    };
    let mut out = [marker; 1];
    // x(x + 1) has exactly two linear factors over GF(2).
    assert_eq!(
        equal_degree_factorization(Fp::new(2).unwrap(), &[0, 1, 1], 1, &mut out),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 2
        })
    );
    assert_eq!(out, [marker]);
}

#[test]
fn monomial_products_retain_all_coefficients() {
    let field = Fp::new(5).unwrap();
    for (a, b, expected) in [
        (&[1, 2, 3][..], &[1][..], &[1, 2, 3][..]),
        (&[0, 1][..], &[2, 3][..], &[0, 2, 3][..]),
        (&[2, 3][..], &[0, 1][..], &[0, 2, 3][..]),
    ] {
        let mut out = [4; 6];
        let len = poly::mul(field, a, b, &mut out).unwrap();
        assert_eq!(&out[..len], expected);
        assert!(out[len..].iter().all(|&c| c == 0));
    }
}

#[test]
fn constant_and_linear_degree_groups() {
    let field = Fp::new(3).unwrap();
    for function in [squarefree_factorization, distinct_degree_factorization] {
        let mut out = [Factor::EMPTY; 3];
        assert_eq!(function(field, &[2], &mut out), Ok(0));
        assert_eq!(out, [Factor::EMPTY; 3]);
        assert_eq!(function(field, &[2, 2], &mut out), Ok(1));
        assert_eq!(out[0].poly(), &[1, 1]);
        assert_eq!(out[0].multiplicity, 1);
        assert_eq!(&out[1..], &[Factor::EMPTY; 2]);
    }
}

#[test]
fn multiplicity_beyond_part_capacity_does_not_store_units() {
    let field = Fp::new(13).unwrap();
    // (x - 1)^12 = 1 + x + ... + x^12 in GF(13), since
    // (x - 1)^13 = x^13 - 1 and the geometric sum divides by x - 1.
    let mut out = [Factor::EMPTY; 2];
    assert_eq!(squarefree_factorization(field, &[1; 13], &mut out), Ok(1));
    assert_eq!(out[0].poly(), &[12, 1]);
    assert_eq!(out[0].multiplicity, 12);
    assert_eq!(out[1], Factor::EMPTY);
}

#[test]
fn equal_degree_exact_output_preserves_factor_metadata() {
    let mut out = [Factor::EMPTY; 3];
    assert_eq!(
        equal_degree_factorization(Fp::new(2).unwrap(), &[0, 1, 1], 1, &mut out),
        Ok(2)
    );
    assert_eq!(out[0].poly(), &[0, 1]);
    assert_eq!(out[1].poly(), &[1, 1]);
    assert!(out[..2].iter().all(|g| g.multiplicity == 1));
    assert_eq!(out[2], Factor::EMPTY);
}
