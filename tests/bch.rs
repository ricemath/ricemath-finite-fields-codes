//! BCH fixture replay and independent code properties (route P).
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::Error;
use ricemath_finite_fields_codes::bch::{bch_dimension, bch_encode, bch_generator, bch_syndromes};

fn assert_replay_coverage(counts: common::Replay, minimum_rows: usize) {
    assert!(counts.rows >= minimum_rows);
    assert_eq!(counts.error_rows, 1);
}

#[test]
fn replay_coverage_accepts_denser_fixtures() {
    // Given denser fixtures, when replay succeeds, then extra rows preserve coverage.
    for (rows, minimum_rows) in [(57, 57), (328, 57), (213, 213), (1776, 213)] {
        assert_replay_coverage(
            common::Replay {
                rows,
                error_rows: 1,
            },
            minimum_rows,
        );
    }
}

#[test]
fn replay_coverage_rejects_missing_rows() {
    // Given missing coverage, when replay completes, then its count check still fails.
    for (rows, error_rows, minimum_rows) in [(56, 1, 57), (212, 1, 213), (328, 0, 57)] {
        assert!(
            std::panic::catch_unwind(|| {
                assert_replay_coverage(common::Replay { rows, error_rows }, minimum_rows);
            })
            .is_err()
        );
    }
}

#[test]
fn replay_generator() {
    let c = common::replay("bch::bch_generator", |r| {
        bch_generator(r.u32("m"), r.u32("prim"), r.u32("t")).map(common::value)
    });
    assert_eq!((c.rows, c.error_rows), (19, 7));
}

#[test]
fn replay_dimension() {
    let c = common::replay("bch::bch_dimension", |r| {
        bch_dimension(r.u32("m"), r.u32("prim"), r.u32("t")).map(common::value)
    });
    assert_eq!((c.rows, c.error_rows), (19, 7));
}

#[test]
fn replay_encode() {
    let c = common::replay("bch::bch_encode", |r| {
        bch_encode(r.u32("m"), r.u32("prim"), r.u32("t"), r.u64("message")).map(common::value)
    });
    assert_replay_coverage(c, 57);
}

#[test]
fn bch_encoding_matches_cyclic_encoding() {
    // Given each valid fixture message, both systematic encoders return identical bits.
    for row in common::rows("bch::bch_encode")
        .iter()
        .filter(|row| row.error == "-")
    {
        let (m, prim, t) = (row.u32("m"), row.u32("prim"), row.u32("t"));
        let message = row.u64("message");
        let generator = bch_generator(m, prim, t).unwrap();
        assert_eq!(
            bch_encode(m, prim, t, message),
            ricemath_finite_fields_codes::bch::cyclic_encode((1 << m) - 1, generator, message)
        );
    }
}

#[test]
fn replay_syndromes() {
    let c = common::replay("bch::bch_syndromes", |r| {
        let mut out = [u32::MAX; 20];
        let count = r.usize("t") * 2;
        bch_syndromes(
            r.u32("m"),
            r.u32("prim"),
            r.u32("t"),
            r.u64("word"),
            &mut out,
        )?;
        assert!(out[count..].iter().all(|&x| x == 0));
        Ok(common::out_list(&out[..count]))
    });
    assert_replay_coverage(c, 213);
}

fn remainder(mut a: u64, b: u64) -> u64 {
    while a != 0 && a.leading_zeros() <= b.leading_zeros() {
        a ^= b << (b.leading_zeros() - a.leading_zeros());
    }
    a
}

#[test]
fn generators_divide_and_hamming_case() {
    for r in common::rows("bch::bch_generator")
        .iter()
        .filter(|r| r.error == "-")
    {
        let (m, prim, t) = (r.u32("m"), r.u32("prim"), r.u32("t"));
        let g = bch_generator(m, prim, t).unwrap();
        assert_eq!(remainder((1_u64 << ((1 << m) - 1)) | 1, g), 0);
        if t == 1 {
            assert_eq!(g, u64::from(prim));
            assert_eq!(bch_dimension(m, prim, t), Ok((1 << m) - 1 - m));
        }
    }
    assert_eq!(bch_generator(4, 0b10011, 2), Ok(0b1_1101_0001));
    assert_eq!(bch_dimension(4, 0b10011, 2), Ok(7));
}

#[test]
fn systematic_codewords_have_zero_syndromes() {
    let mut seed = 17_u64;
    for (m, prim, t) in [
        (3, 0b1011, 1),
        (4, 0b10011, 2),
        (5, 0b10_0101, 3),
        (6, 0b100_0011, 4),
    ] {
        let n = (1 << m) - 1;
        let k = bch_dimension(m, prim, t).unwrap();
        for i in 0..20 {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let message = if i == 0 {
                0
            } else if i == 1 {
                (1 << k) - 1
            } else {
                seed & ((1 << k) - 1)
            };
            let c = bch_encode(m, prim, t, message).unwrap();
            assert_eq!(c >> (n - k), message);
            assert_eq!(c >> n, 0);
            let mut out = [u32::MAX; 20];
            bch_syndromes(m, prim, t, c, &mut out).unwrap();
            assert!(out.iter().all(|&x| x == 0));
        }
    }
}

#[test]
fn validation_order_and_output_integrity() {
    for (m, prim, t, name) in [
        (1, 0, 0, "m"),
        (7, 0, 0, "m"),
        (4, 0, 0, "prim"),
        (4, 0b11111, 0, "prim"),
        (4, 0b10011, 0, "t"),
        (4, 0b10011, u32::MAX, "t"),
    ] {
        let mut out = [99; 4];
        for result in [
            bch_generator(m, prim, t),
            bch_dimension(m, prim, t).map(u64::from),
            bch_encode(m, prim, t, u64::MAX),
            bch_syndromes(m, prim, t, u64::MAX, &mut out).map(|()| 0),
        ] {
            assert!(matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name));
        }
        assert_eq!(out, [99; 4]);
    }
    assert!(matches!(
        bch_encode(4, 19, 2, 128),
        Err(Error::InvalidInput {
            name: "message",
            ..
        })
    ));
    assert!(matches!(
        bch_syndromes(4, 19, 2, 1 << 15, &mut []),
        Err(Error::InvalidInput { name: "word", .. })
    ));
    let mut short = [99; 3];
    assert_eq!(
        bch_syndromes(4, 19, 2, 0, &mut short),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 4
        })
    );
    assert_eq!(short, [99; 3]);
    let mut exact = [99; 4];
    bch_syndromes(4, 19, 2, 1, &mut exact).unwrap();
    assert_eq!(exact, [1; 4]);
}
