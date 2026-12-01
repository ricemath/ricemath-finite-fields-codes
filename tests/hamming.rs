//! Replay fixtures and verify Hamming code properties.

#[cfg(test)]
mod common;

use common::{decoded, replay, value};
use ricemath_finite_fields_codes::hamming::{
    extended_hamming_decode, extended_hamming_encode, hamming_decode, hamming_encode,
    hamming_syndrome,
};
use ricemath_finite_fields_codes::{BinaryDecoded, Error};

#[test]
fn replay_hamming_fixtures() {
    let counts = [
        replay("hamming::hamming_encode", |r| {
            hamming_encode(r.u32("r"), r.u64("message")).map(value)
        }),
        replay("hamming::hamming_syndrome", |r| {
            hamming_syndrome(r.u32("r"), r.u64("word")).map(value)
        }),
        replay("hamming::hamming_decode", |r| {
            hamming_decode(r.u32("r"), r.u64("word")).map(|d| decoded(&d))
        }),
        replay("hamming::extended_hamming_encode", |r| {
            extended_hamming_encode(r.u32("r"), r.u64("message")).map(value)
        }),
        replay("hamming::extended_hamming_decode", |r| {
            extended_hamming_decode(r.u32("r"), r.u64("word")).map(|d| decoded(&d))
        }),
    ];
    let got: Vec<(usize, usize)> = counts.iter().map(|c| (c.rows, c.error_rows)).collect();
    assert_eq!(got, [(20, 3), (60, 3), (60, 3), (20, 3), (40, 23)]);
}

#[test]
fn single_errors_and_distances() {
    for r in 2..=5 {
        let k = (1_u32 << r) - 1 - r;
        let limit = 1_u64 << k;
        let step = if r == 5 { (limit / 200).max(1) } else { 1 };
        let mut message = 0;
        while message < limit {
            let c = hamming_encode(r, message).unwrap();
            assert_eq!(hamming_syndrome(r, c), Ok(0));
            for bit in 0..((1_u32 << r) - 1) {
                let d = hamming_decode(r, c ^ (1_u64 << bit)).unwrap();
                assert_eq!(
                    d,
                    BinaryDecoded {
                        codeword: c,
                        message,
                        errors: 1
                    }
                );
                let e = extended_hamming_encode(r, message).unwrap();
                assert_eq!(e.count_ones() % 2, 0);
                for a in 0..(1_u32 << r) {
                    for b in (a + 1)..(1_u32 << r) {
                        assert_eq!(
                            extended_hamming_decode(r, e ^ (1_u64 << a) ^ (1_u64 << b)),
                            Err(Error::DecodingFailure)
                        );
                    }
                }
            }
            message = message.saturating_add(step);
            if message == 0 {
                break;
            }
        }
    }
    for r in 2..=3 {
        let k = (1_u32 << r) - 1 - r;
        let mut hamming_min = u32::MAX;
        let mut extended_min = u32::MAX;
        for a in 0..(1_u64 << k) {
            let ca = hamming_encode(r, a).unwrap();
            let ea = extended_hamming_encode(r, a).unwrap();
            for b in (a + 1)..(1_u64 << k) {
                hamming_min = hamming_min.min((ca ^ hamming_encode(r, b).unwrap()).count_ones());
                extended_min =
                    extended_min.min((ea ^ extended_hamming_encode(r, b).unwrap()).count_ones());
            }
        }
        assert_eq!((hamming_min, extended_min), (3, 4));
    }
}

#[test]
fn input_ranges() {
    assert!(matches!(
        hamming_encode(1, 0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        hamming_encode(2, 2),
        Err(Error::InvalidInput {
            name: "message",
            ..
        })
    ));
    assert!(matches!(
        hamming_syndrome(2, 8),
        Err(Error::InvalidInput { name: "word", .. })
    ));
    assert!(matches!(
        extended_hamming_decode(2, 16),
        Err(Error::InvalidInput { name: "word", .. })
    ));
}
