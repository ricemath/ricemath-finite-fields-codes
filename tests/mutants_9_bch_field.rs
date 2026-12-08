//! Mutant regressions for BCH syndromes and field subtraction with operands at or above p.
use ricemath_finite_fields_codes::{Fp, bch::bch_syndromes};

// GF(8) with x^3 + x + 1: alpha^3 = alpha + 1 = 0b011 and alpha^6 = alpha^2 + 1 = 0b101.
// The word x^3 + 1 has S1 = alpha^3 + 1 = alpha = 0b010 and S2 = alpha^6 + 1 = alpha^2 = 0b100.
// The Horner step at bit 0 adds 1 to the odd value alpha^3, so XOR and OR give other bits.
#[test]
fn syndromes_of_a_word_whose_horner_step_meets_an_odd_value() {
    let mut out = [0_u32; 8];
    assert_eq!(bch_syndromes(3, 0b1011, 1, 0b1001, &mut out), Ok(()));
    assert_eq!(out[..2], [0b010, 0b100]);
    assert!(out[2..].iter().all(|&s| s == 0));
}

// Exact arithmetic modulo 7: 9 - 1 = 8 = 1, 0 - 9 = -9 = 5, 13 - 13 = 0 and 6 - 7 = 6.
#[test]
fn subtraction_reduces_operands_at_or_above_the_modulus() {
    let f = Fp::new(7).expect("7 is prime");
    assert_eq!(f.sub(9, 1), 1);
    assert_eq!(f.sub(0, 9), 5);
    assert_eq!(f.sub(13, 13), 0);
    assert_eq!(f.sub(6, 7), 6);
    assert_eq!(f.sub(u32::MAX, u32::MAX), 0);
}
