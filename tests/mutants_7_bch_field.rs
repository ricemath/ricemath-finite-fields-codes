//! Mutant regressions for BCH syndromes, cyclic encoding, prime tests and the factor stages.
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::{
    Error, Factor, Fp,
    bch::{bch_encode, bch_syndromes, cyclic_encode},
    factor::equal_degree_factorization,
    is_prime,
    sqfree::{distinct_degree_factorization, squarefree_factorization},
};

fn syndromes(m: u32, prim: u32, t: u32, word: u64) -> [u32; 8] {
    let mut out = [0_u32; 8];
    assert_eq!(bch_syndromes(m, prim, t, word, &mut out), Ok(()));
    out
}

#[test]
fn syndromes_are_linear_in_the_word() {
    // Given words a and b, when syndromes are taken, then S(a + b) = S(a) + S(b) in GF(2^m):
    // a syndrome is an evaluation, and evaluation is linear over GF(2).
    for (m, prim, t) in [
        (3_u32, 0b1011_u32, 1_u32),
        (4, 0b1_0011, 2),
        (5, 0b10_0101, 3),
    ] {
        let n = (1_u64 << m) - 1;
        let words = [1_u64, 2, 3, 5, 0b1011, n >> 1, n, n ^ 0b110];
        for &a in &words {
            for &b in &words {
                let (sa, sb, sab) = (
                    syndromes(m, prim, t, a),
                    syndromes(m, prim, t, b),
                    syndromes(m, prim, t, a ^ b),
                );
                for ((x, y), z) in sa.iter().zip(&sb).zip(&sab) {
                    assert_eq!(x ^ y, *z, "m={m} a={a:#b} b={b:#b}");
                }
            }
        }
    }
}

#[test]
fn syndromes_of_codeword_plus_error_equal_syndromes_of_error() {
    // Given a codeword c and an error e, when syndromes are taken, then S(c + e) = S(e).
    let (m, prim, t) = (4_u32, 0b1_0011_u32, 2_u32);
    for message in [1_u64, 0b101, 0b111_1111] {
        let c = bch_encode(m, prim, t, message).unwrap_or(0);
        assert_eq!(syndromes(m, prim, t, c), [0; 8]);
        for e in [1_u64, 0b11, 1 << 14, (1 << 9) | 1] {
            assert_eq!(syndromes(m, prim, t, c ^ e), syndromes(m, prim, t, e));
        }
    }
}

#[test]
fn cyclic_encode_rejects_generators_below_degree_one() {
    // Given g = 0 or g = 1 (no degree 1), when encoding, then g is named as invalid.
    for g in [0_u64, 1] {
        assert!(
            matches!(
                cyclic_encode(7, g, 0),
                Err(Error::InvalidInput { name: "g", .. })
            ),
            "g={g}"
        );
    }
    // x^3 + x + 1 divides x^7 + 1: the zero message gives the zero codeword.
    assert_eq!(cyclic_encode(7, 0b1011, 0), Ok(0));
}

#[test]
fn prime_test_at_the_trial_bound() {
    // Given numbers at and near 64^2, when tested, then products are composite.
    assert!(!is_prime(4096));
    assert!(!is_prime(4097)); // 17 * 241
    assert!(!is_prime(67 * 67));
    assert!(!is_prime(67 * 71));
    assert!(!is_prime(65_537 * 3));
    assert!(is_prime(65_537)); // 2^16 + 1, a Fermat prime
    assert!(is_prime(61));
    assert!(!is_prime(1));
}

#[test]
fn equal_degree_split_needs_exactly_degree_over_d_entries() {
    // Given (x^2 + 1)(x^2 + x + 2) over GF(3) and d = 2, when splitting, then 2 entries suffice
    // and 1 entry is too small with needed = 4 / 2.
    let f3 = Fp::new(3).unwrap_or_else(|_| unreachable!());
    let f = [2, 1, 0, 1, 1];
    let mut out = [Factor::EMPTY; 2];
    assert_eq!(equal_degree_factorization(f3, &f, 2, &mut out), Ok(2));
    assert_eq!(out[0].poly(), &[1, 0, 1]);
    assert_eq!(out[1].poly(), &[2, 1, 1]);
    let mut short = [Factor::EMPTY; 1];
    assert_eq!(
        equal_degree_factorization(f3, &f, 2, &mut short),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 2
        })
    );
}

#[test]
fn equal_degree_split_over_gf2_with_degree_three() {
    // Given (x^3 + x + 1)(x^3 + x^2 + 1) = x^6 + ... + 1 over GF(2), when d = 3, then both
    // cubics come out in canonical order.
    let f2 = Fp::new(2).unwrap_or_else(|_| unreachable!());
    let mut out = [Factor::EMPTY; 3];
    assert_eq!(equal_degree_factorization(f2, &[1; 7], 3, &mut out), Ok(2));
    assert_eq!(out[0].poly(), &[1, 1, 0, 1]);
    assert_eq!(out[1].poly(), &[1, 0, 1, 1]);
    assert_eq!(out[2], Factor::EMPTY);
}

#[test]
fn distinct_degree_of_two_linear_factors_of_degree_two() {
    // Given a degree-2 product of two distinct linears, when grouped, then one part of
    // irreducible degree 1 (not one part of degree 2).
    for (p, f) in [(2_u32, [0_u32, 1, 1]), (3, [2, 0, 1]), (5, [2, 3, 1])] {
        let field = Fp::new(p).unwrap_or_else(|_| unreachable!());
        let mut out = [Factor::EMPTY; 2];
        assert_eq!(
            distinct_degree_factorization(field, &f, &mut out),
            Ok(1),
            "p={p}"
        );
        assert_eq!(out[0].poly(), &f[..]);
        assert_eq!(out[0].multiplicity, 1);
        assert_eq!(out[1], Factor::EMPTY);
    }
    // x^2 + 1 over GF(3) is irreducible: one part of degree 2.
    let f3 = Fp::new(3).unwrap_or_else(|_| unreachable!());
    let mut out = [Factor::EMPTY; 1];
    assert_eq!(
        distinct_degree_factorization(f3, &[1, 0, 1], &mut out),
        Ok(1)
    );
    assert_eq!(out[0].multiplicity, 2);
}

#[test]
fn squarefree_of_a_constant_and_a_pth_power() {
    // Given a nonzero constant, when factoring, then there are no parts.
    let f3 = Fp::new(3).unwrap_or_else(|_| unreachable!());
    let mut out = [Factor::EMPTY; 2];
    assert_eq!(squarefree_factorization(f3, &[2], &mut out), Ok(0));
    assert_eq!(out, [Factor::EMPTY; 2]);
    // (x + 1)^3 = x^3 + 1 over GF(3): one part x + 1 with multiplicity 3.
    assert_eq!(squarefree_factorization(f3, &[1, 0, 0, 1], &mut out), Ok(1));
    assert_eq!((out[0].poly(), out[0].multiplicity), (&[1, 1][..], 3));
}
