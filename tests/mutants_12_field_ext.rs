//! Tests for the mutants of `docs/mutants/12-field-ext.md`: field subtraction, extension norm and
//! minimal polynomial, the Plotkin bound, the error text, the BCH decoder and the erasure decoder.

use ricemath_finite_fields_codes::bch_decode::bch_decode;
use ricemath_finite_fields_codes::ext::ExtField;
use ricemath_finite_fields_codes::rs_decode::rs_decode_erasures;
use ricemath_finite_fields_codes::{Error, Fp, plotkin_bound, rs_encode};

#[test]
fn fp_sub_small_prime_all_pairs_and_unreduced_inputs() {
    let p = 7_u32;
    let f = Fp::new(p).unwrap();
    for a in 0..40_u32 {
        for b in 0..40_u32 {
            let want = (i64::from(a) - i64::from(b)).rem_euclid(i64::from(p));
            assert_eq!(i64::from(f.sub(a, b)), want, "a={a} b={b}");
        }
    }
    let big = Fp::new(4_294_967_291).unwrap();
    assert_eq!(big.sub(0, 1), 4_294_967_290);
    assert_eq!(big.sub(u32::MAX, 0), 4);
    assert_eq!(big.sub(5, u32::MAX), 1);
    assert_eq!(big.sub(3, 3), 0);
}

#[test]
fn plotkin_boundary_values() {
    // d even, n < 2d: 2 floor(d / (2d - n)).
    assert_eq!(plotkin_bound(7, 4), Ok(8));
    assert_eq!(plotkin_bound(6, 4), Ok(4));
    assert_eq!(plotkin_bound(5, 4), Ok(2));
    // d odd, n < 2d + 1: 2 floor((d + 1) / (2d + 1 - n)).
    assert_eq!(plotkin_bound(6, 3), Ok(8));
    assert_eq!(plotkin_bound(5, 3), Ok(4));
    // n = 2d and n = 2d + 1.
    assert_eq!(plotkin_bound(8, 4), Ok(16));
    assert_eq!(plotkin_bound(7, 3), Ok(16));
    assert!(matches!(plotkin_bound(10, 2), Err(Error::NoValue { .. })));
}

#[test]
fn error_display_text() {
    assert_eq!(Error::NoInverse.to_string(), "no inverse");
    assert!(!Error::DecodingFailure.to_string().is_empty());
    let e = Error::InvalidInput {
        name: "x",
        reason: "bad",
    };
    assert_eq!(e.to_string(), "invalid input x: bad");
    assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
    assert!(Error::Overflow { reason: "r" }.to_string().contains('r'));
}

fn gf9() -> ExtField {
    // x^2 + 1 over GF(3).
    ExtField::new(Fp::new(3).unwrap(), &[1, 0, 1]).unwrap()
}

fn gf8() -> ExtField {
    // x^3 + x + 1 over GF(2).
    ExtField::new(Fp::new(2).unwrap(), &[1, 1, 0, 1]).unwrap()
}

#[test]
fn norm_is_a_power_and_min_poly_has_the_element_as_root() {
    let f = gf9();
    for a0 in 0..3_u32 {
        for a1 in 0..3_u32 {
            let a = [a0, a1];
            // The norm of a over GF(3) is a^((9 - 1) / (3 - 1)) = a^4, a constant.
            let mut pw = [0_u32; 2];
            f.pow(&a, 4, &mut pw).unwrap();
            assert_eq!(f.norm(&a), Ok(pw[0]), "a={a:?}");
            assert_eq!(pw[1], 0);
            let tr = f.trace(&a).unwrap();
            let mut out = [9_u32; 3];
            let len = f.min_poly(&a, &mut out).unwrap();
            if a1 == 0 {
                // x - a0.
                assert_eq!((len, out[0], out[1]), (2, (3 - a0) % 3, 1), "a={a:?}");
            } else {
                // x^2 - tr x + norm.
                assert_eq!(len, 3, "a={a:?}");
                assert_eq!(out, [pw[0], (3 - tr) % 3, 1], "a={a:?}");
            }
        }
    }
}

#[test]
fn norm_and_min_poly_degree_three() {
    let f = gf8();
    for v in 0..8_u32 {
        let a = [v & 1, (v >> 1) & 1, (v >> 2) & 1];
        let mut pw = [0_u32; 3];
        // The norm over GF(2) is a^7.
        f.pow(&a, 7, &mut pw).unwrap();
        assert_eq!(f.norm(&a), Ok(pw[0]), "a={a:?}");
        let mut out = [7_u32; 4];
        let len = f.min_poly(&a, &mut out).unwrap();
        let want = if v == 0 || v == 1 { 2 } else { 4 };
        assert_eq!(len, want, "a={a:?}");
        // The polynomial has the element as root: evaluate by Horner.
        let mut acc = [0_u32; 3];
        for &c in out[..len].iter().rev() {
            let mut t = [0_u32; 3];
            f.mul(&acc, &a, &mut t).unwrap();
            t[0] ^= c;
            acc = t;
        }
        assert_eq!(acc, [0, 0, 0], "a={a:?}");
    }
}

#[test]
fn bch_decode_single_error_and_clean_word() {
    // BCH(15, 7) with t = 2: codeword 465 is message 1.
    let d = bch_decode(4, 19, 2, 465).unwrap();
    assert_eq!((d.codeword, d.message, d.errors), (465, 1, 0));
    for bit in 0..15 {
        let d = bch_decode(4, 19, 2, 465 ^ (1 << bit)).unwrap();
        assert_eq!((d.codeword, d.message, d.errors), (465, 1, 1), "bit {bit}");
    }
}

#[test]
fn rs_erasures_with_errors_and_erasures() {
    // RS(6, 2) over GF(7), alpha = 3: 2e + f <= 4.
    let field = Fp::new(7).unwrap();
    let mut c = [0_u32; 6];
    rs_encode(field, 6, 2, 3, &[2, 5], &mut c).unwrap();
    let mut out = [0_u32; 6];
    for e in 0..6 {
        for v in 1..7 {
            let mut w = c;
            w[e] = (w[e] + v) % 7;
            assert_eq!(rs_decode_erasures(field, 6, 2, 3, &w, &[], &mut out), Ok(1));
            assert_eq!(out, c);
            let other = [(e + 1) % 6, (e + 3) % 6];
            let mut w2 = w;
            for &o in &other {
                w2[o] = (w2[o] + 1) % 7;
            }
            // One error and two erasures: 2 + 2 = 4.
            assert_eq!(
                rs_decode_erasures(field, 6, 2, 3, &w2, &other, &mut out),
                Ok(3)
            );
            assert_eq!(out, c);
        }
    }
}

#[test]
fn min_poly_needs_room_for_m_plus_one_coefficients() {
    let f = gf9();
    let mut short = [0_u32; 2];
    assert!(matches!(
        f.min_poly(&[0, 1], &mut short),
        Err(Error::BufferTooSmall { .. })
    ));
    let mut one = [0_u32; 1];
    assert!(f.min_poly(&[0, 1], &mut one).is_err());
    let mut exact = [0_u32; 3];
    assert_eq!(f.min_poly(&[0, 1], &mut exact), Ok(3));
}
