//! BCH decoder fixture replay and bounded-distance properties (route P).
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::Error;
use ricemath_finite_fields_codes::bch::{bch_dimension, bch_encode, bch_syndromes};
use ricemath_finite_fields_codes::bch_decode::bch_decode;

#[test]
fn replay_decode() {
    let c = common::replay("bch_decode::bch_decode", |r| {
        bch_decode(r.u32("m"), r.u32("prim"), r.u32("t"), r.u64("word"))
            .map(|d| common::decoded(&d))
    });
    assert_eq!((c.rows, c.error_rows), (179, 35));
}

fn assert_corrected(m: u32, prim: u32, t: u32, message: u64, codeword: u64, mask: u64) {
    let d = bch_decode(m, prim, t, codeword ^ mask).unwrap();
    assert_eq!(d.codeword, codeword);
    assert_eq!(d.message, message);
    assert_eq!(d.errors, mask.count_ones());
}

fn next(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    *seed
}

fn pattern(seed: &mut u64, n: u32, weight: u32) -> u64 {
    let mut mask = 0_u64;
    while mask.count_ones() < weight {
        mask |= 1_u64 << (next(seed) % u64::from(n));
    }
    mask
}

#[test]
fn exhaustive_small_code_correction() {
    let (m, prim, t) = (4, 19, 2);
    let k = bch_dimension(m, prim, t).unwrap();
    for message in [0, 1, (1 << k) - 1] {
        let c = bch_encode(m, prim, t, message).unwrap();
        assert_corrected(m, prim, t, message, c, 0);
        for i in 0..15 {
            assert_corrected(m, prim, t, message, c, 1 << i);
            for j in 0..i {
                assert_corrected(m, prim, t, message, c, (1 << i) | (1 << j));
            }
        }
    }
}

#[test]
fn seeded_larger_code_correction() {
    let (m, prim, t) = (5, 37, 3);
    let k = bch_dimension(m, prim, t).unwrap();
    let mut seed = 29;
    for message in [0, 1, (1 << k) - 1] {
        let c = bch_encode(m, prim, t, message).unwrap();
        assert_corrected(m, prim, t, message, c, 0);
        for weight in 1..=t {
            for _ in 0..300 {
                let mask = pattern(&mut seed, 31, weight);
                assert_corrected(m, prim, t, message, c, mask);
            }
        }
    }
}

#[test]
fn beyond_radius_is_bounded_or_failure() {
    let mut seed = 97;
    for (m, prim, t) in [(4, 19, 2), (5, 37, 3), (6, 67, 4)] {
        let n = (1 << m) - 1;
        let k = bch_dimension(m, prim, t).unwrap();
        for _ in 0..100 {
            let message = next(&mut seed) & ((1 << k) - 1);
            let c = bch_encode(m, prim, t, message).unwrap();
            let word = c ^ pattern(&mut seed, n, t + 1);
            match bch_decode(m, prim, t, word) {
                Ok(d) => {
                    assert!(d.errors <= t);
                    assert_eq!((word ^ d.codeword).count_ones(), d.errors);
                    assert_eq!(bch_encode(m, prim, t, d.message), Ok(d.codeword));
                    let mut syndromes = [0; 64];
                    bch_syndromes(m, prim, t, d.codeword, &mut syndromes).unwrap();
                    assert!(syndromes.iter().all(|&s| s == 0));
                }
                Err(e) => assert_eq!(e, Error::DecodingFailure),
            }
        }
    }
}

#[test]
fn validation_order_matches_syndromes() {
    for (m, prim, t, word, name) in [
        (1, 0, 0, u64::MAX, "m"),
        (7, 0, 0, u64::MAX, "m"),
        (4, 0, 0, u64::MAX, "prim"),
        (4, 31, 0, u64::MAX, "prim"),
        (4, 19, 0, u64::MAX, "t"),
        (4, 19, u32::MAX, u64::MAX, "t"),
        (4, 19, 8, u64::MAX, "t"),
        (4, 19, 2, 1 << 15, "word"),
        (6, 67, 4, 1 << 63, "word"),
    ] {
        let error = bch_decode(m, prim, t, word).unwrap_err();
        assert!(matches!(error, Error::InvalidInput { name: got, .. } if got == name));
        assert_eq!(
            error,
            bch_syndromes(m, prim, t, word, &mut [0; 64]).unwrap_err()
        );
    }
}
