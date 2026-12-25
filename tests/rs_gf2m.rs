//! Reed-Solomon over GF(2^m): generated rows (tools/oracle/gen_rs_gf2m.py), exhaustive small
//! patterns, random mixes of errors and erasures, and invalid inputs.

use ricemath_finite_fields_codes::Error;
use ricemath_finite_fields_codes::rs_gf2m::{
    Gf2m, rs2m_decode, rs2m_decode_bytes, rs2m_encode, rs2m_encode_bytes, rs2m_generator,
    rs2m_syndromes, rs2m_syndromes_bytes,
};

type Res = Result<(), Box<dyn core::error::Error>>;

fn list(text: &str) -> Vec<u16> {
    if text == "-" {
        return Vec::new();
    }
    text.split(',')
        .map(|x| x.parse().unwrap_or(u16::MAX))
        .collect()
}

fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state >> 33
}

#[test]
fn generated_rows() -> Res {
    let mut counts = [0_usize; 8];
    for line in include_str!("data/rs_gf2m.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("kind"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 9, "{line}");
        let (m, poly) = (c[1].parse::<usize>()?, c[2].parse::<u32>()?);
        if c[0] == "prim" {
            assert_eq!(Gf2m::new(m, poly).is_ok(), c[8] == "1", "{line}");
            counts[0] += 1;
            continue;
        }
        let f = Gf2m::new(m, poly)?;
        let (fr, n, k) = (
            c[3].parse::<usize>()?,
            c[4].parse::<usize>()?,
            c[5].parse::<usize>()?,
        );
        let mut out = vec![9_u16; 70_000];
        let mut scratch = vec![0_u16; 8 * (n.saturating_sub(k) + 1) + 4];
        match c[0] {
            "mul" => {
                let (a, b) = (c[6].parse()?, c[7].parse()?);
                assert_eq!(f.mul(a, b)?.to_string(), c[8]);
                counts[1] += 1;
            }
            "inv" => {
                assert_eq!(f.inv(c[6].parse()?)?.to_string(), c[8]);
                counts[2] += 1;
            }
            "pow" => {
                assert_eq!(f.pow(c[6].parse()?, c[7].parse()?)?.to_string(), c[8]);
                counts[3] += 1;
            }
            "gen" => {
                let len = rs2m_generator(f, n - k, fr, &mut out)?;
                assert_eq!(out[..len], list(c[8])[..], "{line}");
                counts[4] += 1;
            }
            "enc" => {
                rs2m_encode(f, n, k, fr, &list(c[6]), &mut out, &mut scratch)?;
                assert_eq!(out[..n], list(c[8])[..], "{line}");
                if m == 8 {
                    let msg: Vec<u8> = list(c[6]).iter().map(|&x| x as u8).collect();
                    let mut bytes = vec![0_u8; n];
                    rs2m_encode_bytes(f, n, k, fr, &msg, &mut bytes, &mut scratch)?;
                    let want: Vec<u8> = list(c[8]).iter().map(|&x| x as u8).collect();
                    assert_eq!(bytes, want);
                }
                counts[5] += 1;
            }
            "syn" => {
                rs2m_syndromes(f, n, k, fr, &list(c[6]), &mut out)?;
                assert_eq!(out[..n - k], list(c[8])[..], "{line}");
                counts[6] += 1;
            }
            "dec" => {
                let word = list(c[6]);
                let erasures: Vec<usize> = list(c[7]).iter().map(|&x| usize::from(x)).collect();
                let got = rs2m_decode(f, n, k, fr, &word, &erasures, &mut out, &mut scratch);
                if c[8] == "FAIL" {
                    assert_eq!(got, Err(Error::DecodingFailure), "{line}");
                } else {
                    assert!(got.is_ok(), "{line}");
                    assert_eq!(out[..n], list(c[8])[..], "{line}");
                    assert!(out[n..].iter().all(|&x| x == 0));
                    if m == 8 {
                        let bw: Vec<u8> = word.iter().map(|&x| x as u8).collect();
                        let mut bo = vec![0_u8; n];
                        let r =
                            rs2m_decode_bytes(f, n, k, fr, &bw, &erasures, &mut bo, &mut scratch);
                        assert_eq!(r, got);
                        let want: Vec<u8> = list(c[8]).iter().map(|&x| x as u8).collect();
                        assert_eq!(bo, want);
                    }
                }
                counts[7] += 1;
            }
            other => panic!("unknown row kind {other}"),
        }
    }
    assert!(counts.iter().all(|&c| c > 0), "{counts:?}");
    Ok(())
}

#[test]
fn x_is_primitive_for_0x11d() -> Res {
    let f = Gf2m::new(8, 0x11D)?;
    assert_eq!((f.m(), f.polynomial(), f.order()), (8, 0x11D, 255));
    // The powers of x visit all 255 nonzero elements before returning to 1.
    let mut seen = [false; 256];
    let mut v = 1_u16;
    for _ in 0..255 {
        assert!(!seen[usize::from(v)]);
        seen[usize::from(v)] = true;
        v = f.mul(v, 2)?;
    }
    assert_eq!(v, 1);
    assert_eq!(f.add(0x53, 0xCA)?, 0x99);
    assert!(Gf2m::new(8, 0x11B).is_err());
    let (mut exp, mut log) = (vec![0; 255], vec![0; 256]);
    f.fill_tables(&mut exp, &mut log)?;
    for a in [0_u16, 1, 2, 77, 255] {
        for b in [0_u16, 1, 3, 200, 254] {
            assert_eq!(f.mul_tables(&exp, &log, a, b), f.mul(a, b));
        }
    }
    Ok(())
}

#[test]
fn m4_all_one_and_two_errors() -> Res {
    let f = Gf2m::new(4, 0x13)?;
    for fr in [0, 1] {
        let (mut code, mut scratch, mut out) = ([0; 15], [0; 40], [0; 15]);
        let msg: Vec<u16> = (0..11).map(|i| (i * 7 + 3) % 16).collect();
        rs2m_encode(f, 15, 11, fr, &msg, &mut code, &mut scratch)?;
        for p in 0..15 {
            for a in 1..16 {
                let mut w = code;
                w[p] ^= a;
                assert_eq!(
                    rs2m_decode(f, 15, 11, fr, &w, &[], &mut out, &mut scratch),
                    Ok(1)
                );
                assert_eq!(out, code);
                for q in p + 1..15 {
                    for b in 1..16 {
                        let mut w2 = w;
                        w2[q] ^= b;
                        let r = rs2m_decode(f, 15, 11, fr, &w2, &[], &mut out, &mut scratch);
                        assert_eq!(r, Ok(2));
                        assert_eq!(out, code);
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn m8_random_mixes_and_overload() -> Res {
    let f = Gf2m::new(8, 0x11D)?;
    let mut state = 12_345_u64;
    for (n, k, fr) in [(255, 239, 1), (60, 48, 0), (30, 22, 1)] {
        let parity = n - k;
        let mut scratch = vec![0_u16; 8 * (parity + 1)];
        for round in 0..1 {
            let msg: Vec<u8> = (0..k).map(|_| (lcg(&mut state) % 256) as u8).collect();
            let mut code = vec![0_u8; n];
            rs2m_encode_bytes(f, n, k, fr, &msg, &mut code, &mut scratch)?;
            for v in 0..=parity / 2 + 1 {
                for e in 0..=parity + 1 - 2 * v.min(parity / 2 + 1) {
                    let mut places: Vec<usize> = Vec::new();
                    while places.len() < v + e {
                        let p = (lcg(&mut state) as usize) % n;
                        if !places.contains(&p) {
                            places.push(p);
                        }
                    }
                    let mut w = code.clone();
                    for &p in &places[..v] {
                        w[p] ^= 1 + (lcg(&mut state) % 255) as u8;
                    }
                    for &p in &places[v..] {
                        w[p] = (lcg(&mut state) % 256) as u8;
                    }
                    let erasures = &places[v..];
                    let mut out = vec![0_u8; n];
                    let r = rs2m_decode_bytes(f, n, k, fr, &w, erasures, &mut out, &mut scratch);
                    if 2 * v + e <= parity {
                        assert!(r.is_ok(), "n={n} v={v} e={e} round={round}");
                        assert_eq!(out, code);
                    } else if r.is_ok() {
                        // Beyond the limit: never a non-code word.
                        let mut s = vec![9_u16; parity];
                        rs2m_syndromes_bytes(f, n, k, fr, &out, &mut s)?;
                        assert!(s.iter().all(|&x| x == 0));
                    } else if e > parity {
                        assert!(matches!(
                            r,
                            Err(Error::InvalidInput {
                                name: "erasures",
                                ..
                            })
                        ));
                    } else {
                        assert_eq!(r, Err(Error::DecodingFailure));
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn failure_leaves_caller_data_alone() -> Res {
    let f = Gf2m::new(4, 0x13)?;
    let (mut code, mut scratch) = ([0; 15], [0; 40]);
    rs2m_encode(f, 15, 11, 1, &[5; 11], &mut code, &mut scratch)?;
    let mut hits = 0;
    for p in 0..13 {
        let mut w = code;
        (w[p], w[p + 1], w[p + 2]) = (w[p] ^ 1, w[p + 1] ^ 2, w[p + 2] ^ 3);
        let (before, mut out) = (w, [7; 15]);
        let r = rs2m_decode(f, 15, 11, 1, &w, &[], &mut out, &mut scratch);
        assert_eq!(w, before);
        if r.is_err() {
            hits += 1;
            assert_eq!(out, [7; 15]);
        }
    }
    assert!(hits > 0);
    Ok(())
}

#[test]
fn invalid_inputs() -> Res {
    assert!(matches!(
        Gf2m::new(1, 3),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    assert!(matches!(
        Gf2m::new(17, 0x20009),
        Err(Error::InvalidInput { name: "m", .. })
    ));
    for poly in [0x1D, 0x31D, 0x11C, 0x11B] {
        assert!(matches!(
            Gf2m::new(8, poly),
            Err(Error::InvalidInput {
                name: "polynomial",
                ..
            })
        ));
    }
    let f = Gf2m::new(4, 0x13)?;
    assert!(matches!(
        f.mul(16, 1),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        f.mul(1, 16),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        f.add(16, 1),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert_eq!(f.inv(0), Err(Error::NoInverse));
    assert!(f.inv(16).is_err() && f.pow(16, 2).is_err());
    assert!(matches!(
        f.fill_tables(&mut [0; 14], &mut [0; 16]),
        Err(Error::BufferTooSmall { name: "exp", .. })
    ));
    assert!(matches!(
        f.fill_tables(&mut [0; 15], &mut [0; 15]),
        Err(Error::BufferTooSmall { name: "log", .. })
    ));
    let mut g = [0; 8];
    for (parity, fr) in [(0, 0), (15, 0), (2, 15)] {
        assert!(rs2m_generator(f, parity, fr, &mut g).is_err());
    }
    assert!(matches!(
        rs2m_generator(f, 4, 0, &mut g[..4]),
        Err(Error::BufferTooSmall { name: "out", .. })
    ));
    let (mut c, mut s) = ([0; 16], [0; 40]);
    let bad = |r: Result<(), Error>, want: &str| {
        assert!(
            matches!(r, Err(Error::InvalidInput { name, .. }) if name == want),
            "{want}: {r:?}"
        );
    };
    bad(rs2m_encode(f, 1, 1, 1, &[0], &mut c, &mut s), "n");
    bad(rs2m_encode(f, 16, 11, 1, &[0; 11], &mut c, &mut s), "n");
    bad(rs2m_encode(f, 15, 15, 1, &[0; 15], &mut c, &mut s), "k");
    bad(rs2m_encode(f, 15, 0, 1, &[], &mut c, &mut s), "k");
    bad(
        rs2m_encode(f, 15, 11, 15, &[0; 11], &mut c, &mut s),
        "first_root",
    );
    bad(
        rs2m_encode(f, 15, 11, 1, &[0; 10], &mut c, &mut s),
        "message",
    );
    bad(
        rs2m_encode(f, 15, 11, 1, &[16; 11], &mut c, &mut s),
        "message",
    );
    assert!(matches!(
        rs2m_encode(f, 15, 11, 1, &[0; 11], &mut c[..14], &mut s),
        Err(Error::BufferTooSmall { name: "out", .. })
    ));
    assert!(matches!(
        rs2m_encode(f, 15, 11, 1, &[0; 11], &mut c, &mut s[..8]),
        Err(Error::BufferTooSmall {
            name: "scratch",
            ..
        })
    ));
    let mut syn = [0; 4];
    bad(rs2m_syndromes(f, 15, 11, 1, &[0; 14], &mut syn), "word");
    bad(rs2m_syndromes(f, 15, 11, 1, &[16; 15], &mut syn), "word");
    assert!(matches!(
        rs2m_syndromes(f, 15, 11, 1, &[0; 15], &mut syn[..3]),
        Err(Error::BufferTooSmall { name: "out", .. })
    ));
    let mut r =
        |w: &[u16], e: &[usize]| rs2m_decode(f, 15, 11, 1, w, e, &mut c, &mut s).map(|_| ());
    bad(r(&[0; 14], &[]), "word");
    bad(r(&[0; 15], &[15]), "erasures");
    bad(r(&[0; 15], &[1, 1]), "erasures");
    bad(r(&[0; 15], &[0, 1, 2, 3, 4]), "erasures");
    assert_eq!(
        rs2m_decode(f, 15, 11, 1, &[0; 15], &[], &mut c[..14], &mut s),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 15
        })
    );
    assert_eq!(
        rs2m_decode(f, 15, 11, 1, &[0; 15], &[], &mut c, &mut s[..39]),
        Err(Error::BufferTooSmall {
            name: "scratch",
            needed: 40
        })
    );
    // The byte versions need m = 8.
    let mut b = [0_u8; 15];
    assert!(matches!(
        rs2m_encode_bytes(f, 15, 11, 1, &[0; 11], &mut b, &mut s),
        Err(Error::InvalidInput { name: "field", .. })
    ));
    assert!(matches!(
        rs2m_decode_bytes(f, 15, 11, 1, &[0; 15], &[], &mut b, &mut s),
        Err(Error::InvalidInput { name: "field", .. })
    ));
    assert!(matches!(
        rs2m_syndromes_bytes(f, 15, 11, 1, &[0; 15], &mut syn),
        Err(Error::InvalidInput { name: "field", .. })
    ));
    Ok(())
}
