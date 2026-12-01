//! Tests of the Reed-Solomon encoder and syndromes: fixture replay and route P properties.

#[cfg(test)]
mod common;

use common::{out_list, replay};
use ricemath_finite_fields_codes::reed_solomon::{rs_encode, rs_generator, rs_syndromes};
use ricemath_finite_fields_codes::{Error, Fp, poly};

fn buf() -> Vec<u32> {
    vec![7; 70]
}

fn result(out: &[u32], len: usize) -> String {
    assert!(out[len..].iter().all(|&c| c == 0), "out[len..] is not zero");
    out_list(&out[..len])
}

#[test]
fn replay_generator() {
    let c = replay("reed_solomon::rs_generator", |r| {
        let mut out = buf();
        let len = rs_generator(
            r.field(),
            r.usize("n"),
            r.usize("k"),
            r.u32("alpha"),
            &mut out,
        )?;
        Ok(result(&out, len))
    });
    assert_eq!((c.rows, c.error_rows), (9, 7));
}

#[test]
fn replay_encode() {
    let c = replay("reed_solomon::rs_encode", |r| {
        let mut out = buf();
        let n = r.usize("n");
        rs_encode(
            r.field(),
            n,
            r.usize("k"),
            r.u32("alpha"),
            &r.list("message"),
            &mut out,
        )?;
        Ok(result(&out, n))
    });
    assert_eq!((c.rows, c.error_rows), (27, 1));
}

#[test]
fn replay_syndromes() {
    let c = replay("reed_solomon::rs_syndromes", |r| {
        let mut out = buf();
        let len = r.usize("n") - r.usize("k");
        rs_syndromes(
            r.field(),
            r.usize("n"),
            r.usize("k"),
            r.u32("alpha"),
            &r.list("word"),
            &mut out,
        )?;
        Ok(result(&out, len))
    });
    assert_eq!((c.rows, c.error_rows), (123, 1));
}

/// (p, n, k, alpha)
const CODES: [(u32, usize, usize, u32); 4] =
    [(7, 6, 2, 3), (13, 12, 6, 2), (17, 16, 8, 3), (13, 6, 2, 4)];

fn seeded(state: &mut u64, p: u32) -> u32 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    u32::try_from((*state >> 33) % u64::from(p)).unwrap()
}

fn enc(f: Fp, n: usize, k: usize, a: u32, m: &[u32]) -> Vec<u32> {
    let mut out = vec![0; n];
    rs_encode(f, n, k, a, m, &mut out).unwrap();
    out
}

#[test]
fn codewords_have_zero_syndromes() {
    let mut st = 1_u64;
    for (p, n, k, a) in CODES {
        let f = Fp::new(p).unwrap();
        for _ in 0..20 {
            let m: Vec<u32> = (0..k).map(|_| seeded(&mut st, p)).collect();
            let c = enc(f, n, k, a, &m);
            assert_eq!(&c[n - k..], &m[..]);
            let mut s = vec![5; n - k];
            rs_syndromes(f, n, k, a, &c, &mut s).unwrap();
            assert!(s.iter().all(|&x| x == 0));
        }
    }
}

#[test]
fn code_is_linear() {
    let mut st = 9_u64;
    for (p, n, k, a) in CODES {
        let f = Fp::new(p).unwrap();
        for _ in 0..10 {
            let x: Vec<u32> = (0..k).map(|_| seeded(&mut st, p)).collect();
            let y: Vec<u32> = (0..k).map(|_| seeded(&mut st, p)).collect();
            let s: Vec<u32> = x.iter().zip(&y).map(|(&u, &v)| f.add(u, v)).collect();
            let want: Vec<u32> = enc(f, n, k, a, &x)
                .iter()
                .zip(enc(f, n, k, a, &y))
                .map(|(&u, v)| f.add(u, v))
                .collect();
            assert_eq!(enc(f, n, k, a, &s), want);
        }
    }
}

#[test]
fn minimum_distance_six_two_over_gf7() {
    let f = Fp::new(7).unwrap();
    let mut best = usize::MAX;
    for m0 in 0..7 {
        for m1 in 0..7 {
            if (m0, m1) == (0, 0) {
                continue;
            }
            let w = enc(f, 6, 2, 3, &[m0, m1])
                .iter()
                .filter(|&&c| c != 0)
                .count();
            best = best.min(w);
        }
    }
    assert_eq!(best, 5);
}

#[test]
fn generator_has_roots() {
    for (p, n, k, a) in CODES {
        let f = Fp::new(p).unwrap();
        let mut g = vec![0; n - k + 1];
        let len = rs_generator(f, n, k, a, &mut g).unwrap();
        assert_eq!(len, n - k + 1);
        for i in 1..=(n - k) {
            let root = f.pow(a, u64::try_from(i).unwrap());
            assert_eq!(poly::eval(f, &g, root).unwrap(), 0);
        }
    }
}

#[test]
fn input_checks_in_order() {
    let f = Fp::new(7).unwrap();
    let name = |e: Error| match e {
        Error::InvalidInput { name, .. } | Error::BufferTooSmall { name, .. } => name,
        other => panic!("{other}"),
    };
    let mut out = [0_u32; 6];
    let e = |n, k, a, m: &[u32], o: &mut [u32]| name(rs_encode(f, n, k, a, m, o).unwrap_err());
    assert_eq!(e(1, 5, 2, &[], &mut out), "n");
    assert_eq!(e(6, 0, 2, &[], &mut out), "k");
    assert_eq!(e(6, 2, 2, &[], &mut out), "alpha");
    assert_eq!(e(6, 2, 3, &[1], &mut out), "message");
    assert_eq!(e(6, 2, 3, &[1, 7], &mut out), "message");
    assert_eq!(e(6, 2, 3, &[1, 2], &mut out[..5]), "out");
    let mut s = [0_u32; 3];
    let r = rs_syndromes(f, 6, 2, 3, &[0; 6], &mut s).unwrap_err();
    assert_eq!(name(r), "out");
    let r = rs_syndromes(f, 6, 2, 3, &[0; 5], &mut s).unwrap_err();
    assert_eq!(name(r), "word");
}
