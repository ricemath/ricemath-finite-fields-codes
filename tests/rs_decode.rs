//! Exact replay and route P properties for bounded-distance Reed-Solomon decoding.

#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::{Error, Fp};
use ricemath_finite_fields_codes::{reed_solomon::rs_encode, rs_decode::rs_decode};

#[test]
fn replay_decode() {
    let c = common::replay("rs_decode::rs_decode", |r| {
        let n = r.usize("n");
        let mut out = [u32::MAX; 70];
        let errors = rs_decode(
            r.field(),
            n,
            r.usize("k"),
            r.u32("alpha"),
            &r.list("word"),
            &mut out,
        )?;
        assert!(out[n..].iter().all(|&x| x == 0));
        Ok(format!("{};errors={errors}", common::out_list(&out[..n])))
    });
    assert_eq!((c.rows, c.error_rows), (80, 44));
}

fn encoded(f: Fp, n: usize, k: usize, alpha: u32, message: &[u32]) -> Vec<u32> {
    let mut word = vec![0; n];
    rs_encode(f, n, k, alpha, message, &mut word).unwrap();
    word
}

fn corrected(f: Fp, word: &[u32], want: &[u32], errors: usize) {
    let mut out = [u32::MAX; 8];
    assert_eq!(rs_decode(f, 6, 2, 3, word, &mut out), Ok(errors));
    assert_eq!(&out[..6], want);
    assert_eq!(&out[6..], &[0, 0]);
}

#[test]
fn exhaustive_one_and_two_errors() {
    let f = Fp::new(7).unwrap();
    for message in [[0, 0], [1, 1], [1, 4]] {
        let code = encoded(f, 6, 2, 3, &message);
        for i in 0..6 {
            for a in 1..7 {
                let mut word = code.clone();
                word[i] = f.add(word[i], a);
                corrected(f, &word, &code, 1);
                for j in i + 1..6 {
                    for b in 1..7 {
                        word[j] = f.add(code[j], b);
                        corrected(f, &word, &code, 2);
                        word[j] = code[j];
                    }
                }
            }
        }
    }
}

#[test]
fn codewords_decode_unchanged() {
    for (p, n, k, alpha) in [(7, 6, 2, 3), (7, 6, 5, 3), (17, 16, 8, 3)] {
        let f = Fp::new(p).unwrap();
        let code = encoded(f, n, k, alpha, &vec![1; k]);
        let mut out = vec![u32::MAX; n + 2];
        assert_eq!(rs_decode(f, n, k, alpha, &code, &mut out), Ok(0));
        assert_eq!(&out[..n], code);
        assert!(out[n..].iter().all(|&x| x == 0));
    }
}

fn seeded(state: &mut u64, modulus: u32) -> u32 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1);
    u32::try_from((*state >> 32) % u64::from(modulus)).unwrap()
}

#[test]
fn seeded_radius_and_beyond() {
    let f = Fp::new(17).unwrap();
    let mut state = 19;
    for weight in [4, 5] {
        for _ in 0..50 {
            let message: Vec<_> = (0..8).map(|_| seeded(&mut state, 17)).collect();
            let code = encoded(f, 16, 8, 3, &message);
            let mut word = code.clone();
            let mut positions: Vec<usize> = (0..16).collect();
            for i in 0..weight {
                let j = i + usize::try_from(seeded(&mut state, u32::try_from(16 - i).unwrap()))
                    .unwrap();
                positions.swap(i, j);
                let pos = positions[i];
                word[pos] = f.add(word[pos], 1 + seeded(&mut state, 16));
            }
            let mut out = [u32::MAX; 18];
            match rs_decode(f, 16, 8, 3, &word, &mut out) {
                Ok(errors) => {
                    assert!(errors <= 4);
                    assert_eq!(
                        errors,
                        word.iter().zip(&out).filter(|(a, b)| a != b).count()
                    );
                    let rebuilt = encoded(f, 16, 8, 3, &out[8..16]);
                    assert_eq!(&out[..16], rebuilt);
                    assert_eq!(&out[16..], &[0, 0]);
                    if weight == 4 {
                        assert_eq!(errors, 4);
                        assert_eq!(&out[..16], code);
                    }
                }
                Err(e) => {
                    assert_eq!(weight, 5);
                    assert_eq!(e, Error::DecodingFailure);
                }
            }
        }
    }
}

#[test]
fn input_checks_in_order() {
    let f = Fp::new(7).unwrap();
    let name =
        |n, k, alpha, word: &[u32], out: &mut [u32]| match rs_decode(f, n, k, alpha, word, out)
            .unwrap_err()
        {
            Error::InvalidInput { name, .. } | Error::BufferTooSmall { name, .. } => name,
            e => panic!("unexpected error: {e}"),
        };
    for n in [0, 1, 65, usize::MAX] {
        assert_eq!(name(n, 0, 0, &[], &mut []), "n");
    }
    for k in [0, 6, 7, usize::MAX] {
        assert_eq!(name(6, k, 0, &[], &mut []), "k");
    }
    for alpha in [0, 7, 1, 2] {
        assert_eq!(name(6, 2, alpha, &[], &mut []), "alpha");
    }
    for word in [&[0; 5][..], &[0; 7], &[0, 0, 0, 0, 0, 7]] {
        assert_eq!(name(6, 2, 3, word, &mut []), "word");
    }
    assert_eq!(
        rs_decode(f, 6, 2, 3, &[0; 6], &mut [0; 5]),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 6
        })
    );
    let code = encoded(f, 6, 2, 3, &[1, 2]);
    let mut out = [0; 6];
    assert_eq!(rs_decode(f, 6, 2, 10, &code, &mut out), Ok(0));
    assert_eq!(out.as_slice(), code);
}
