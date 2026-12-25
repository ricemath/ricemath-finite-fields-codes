//! Replay of every row of tests/data/rs_gf2m.tsv across the C boundary, and invalid inputs.
#![cfg(test)]
use core::mem::MaybeUninit;
use ricemath_finite_fields_codes_capi::*;

fn list(text: &str) -> Vec<u16> {
    if text == "-" {
        return Vec::new();
    }
    text.split(',')
        .map(|x| x.parse().unwrap_or(u16::MAX))
        .collect()
}

fn detail() -> RmFinitefieldscodesErrorDetail {
    // SAFETY: the detail record is plain data and an all-zero value is valid.
    unsafe { MaybeUninit::zeroed().assume_init() }
}

fn row(c: &[&str]) {
    let m: usize = c[1].parse().unwrap_or_default();
    let poly: u32 = c[2].parse().unwrap_or_default();
    let fr: usize = c[3].parse().unwrap_or_default();
    let (n, k): (usize, usize) = (
        c[4].parse().unwrap_or_default(),
        c[5].parse().unwrap_or_default(),
    );
    let mut d = detail();
    let mut out = vec![9_u16; 300];
    let mut scratch = vec![0_u16; 8 * (n.saturating_sub(k) + 1) + 4];
    let mut len = 0_usize;
    let want = list(c[8]);
    // SAFETY: every pointer and length describes a live buffer; counts and detail are writable.
    unsafe {
        match c[0] {
            "mul" | "pow" | "inv" => {
                let (a, mut r) = (c[6].parse::<u16>().unwrap_or_default(), 0_u16);
                let code = match c[0] {
                    "mul" => rm_finitefieldscodes_gf2m_mul(
                        m,
                        poly,
                        a,
                        c[7].parse().unwrap_or_default(),
                        &raw mut r,
                        &raw mut d,
                    ),
                    "pow" => rm_finitefieldscodes_gf2m_pow(
                        m,
                        poly,
                        a,
                        c[7].parse().unwrap_or_default(),
                        &raw mut r,
                        &raw mut d,
                    ),
                    _ => rm_finitefieldscodes_gf2m_inv(m, poly, a, &raw mut r, &raw mut d),
                };
                assert_eq!((code, r.to_string()), (0, c[8].to_string()), "{c:?}");
            }
            "prim" => {
                let code =
                    rm_finitefieldscodes_gf2m_add(m, poly, 1, 1, out.as_mut_ptr(), &raw mut d);
                assert_eq!(code == 0, c[8] == "1", "{c:?}");
            }
            "gen" => {
                let code = rm_finitefieldscodes_rs2m_generator(
                    m,
                    poly,
                    n - k,
                    fr,
                    out.as_mut_ptr(),
                    out.len(),
                    &raw mut len,
                    &raw mut d,
                );
                assert_eq!((code, &out[..len]), (0, &want[..]), "{c:?}");
            }
            "enc" => {
                let msg = list(c[6]);
                let code = rm_finitefieldscodes_rs2m_encode(
                    m,
                    poly,
                    n,
                    k,
                    fr,
                    msg.as_ptr(),
                    msg.len(),
                    out.as_mut_ptr(),
                    out.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    &raw mut d,
                );
                assert_eq!((code, &out[..n]), (0, &want[..]), "{c:?}");
                if m == 8 {
                    let (b, mut o8) = (
                        msg.iter()
                            .map(|&x| u8::try_from(x).unwrap_or(0))
                            .collect::<Vec<_>>(),
                        vec![0_u8; n],
                    );
                    let code = rm_finitefieldscodes_rs2m_encode_bytes(
                        m,
                        poly,
                        n,
                        k,
                        fr,
                        b.as_ptr(),
                        b.len(),
                        o8.as_mut_ptr(),
                        n,
                        scratch.as_mut_ptr(),
                        scratch.len(),
                        &raw mut d,
                    );
                    assert_eq!(code, 0);
                    assert!(o8.iter().zip(&want).all(|(&x, &y)| u16::from(x) == y));
                }
            }
            "syn" => {
                let w = list(c[6]);
                let code = rm_finitefieldscodes_rs2m_syndromes(
                    m,
                    poly,
                    n,
                    k,
                    fr,
                    w.as_ptr(),
                    w.len(),
                    out.as_mut_ptr(),
                    out.len(),
                    &raw mut d,
                );
                assert_eq!((code, &out[..n - k]), (0, &want[..]), "{c:?}");
                if m == 8 {
                    let (b, mut o) = (
                        w.iter()
                            .map(|&x| u8::try_from(x).unwrap_or(0))
                            .collect::<Vec<_>>(),
                        vec![0_u16; n - k],
                    );
                    let code = rm_finitefieldscodes_rs2m_syndromes_bytes(
                        m,
                        poly,
                        n,
                        k,
                        fr,
                        b.as_ptr(),
                        b.len(),
                        o.as_mut_ptr(),
                        o.len(),
                        &raw mut d,
                    );
                    assert_eq!((code, &o[..]), (0, &want[..]));
                }
            }
            _ => {
                let w = list(c[6]);
                let er: Vec<usize> = list(c[7]).iter().map(|&x| usize::from(x)).collect();
                let code = rm_finitefieldscodes_rs2m_decode(
                    m,
                    poly,
                    n,
                    k,
                    fr,
                    w.as_ptr(),
                    w.len(),
                    er.as_ptr(),
                    er.len(),
                    out.as_mut_ptr(),
                    out.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    &raw mut len,
                    &raw mut d,
                );
                if c[8] == "FAIL" {
                    assert_eq!(code & 255, 6, "{c:?}");
                } else {
                    assert_eq!((code, &out[..n]), (0, &want[..]), "{c:?}");
                }
                if m == 8 {
                    let (b, mut o8) = (
                        w.iter()
                            .map(|&x| u8::try_from(x).unwrap_or(0))
                            .collect::<Vec<_>>(),
                        vec![0_u8; n],
                    );
                    let code8 = rm_finitefieldscodes_rs2m_decode_bytes(
                        m,
                        poly,
                        n,
                        k,
                        fr,
                        b.as_ptr(),
                        b.len(),
                        er.as_ptr(),
                        er.len(),
                        o8.as_mut_ptr(),
                        n,
                        scratch.as_mut_ptr(),
                        scratch.len(),
                        &raw mut len,
                        &raw mut d,
                    );
                    assert_eq!(code8, code, "{c:?}");
                }
            }
        }
    }
}

#[test]
fn replay_every_row() {
    let mut rows = 0;
    for line in include_str!("../../tests/data/rs_gf2m.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("kind"))
    {
        row(&line.split('\t').collect::<Vec<_>>());
        rows += 1;
    }
    assert!(rows > 1500, "{rows}");
}

#[test]
fn tables_agree_with_product() {
    let (mut exp, mut log) = (vec![0_u16; 16], vec![0_u16; 16]);
    let mut d = detail();
    let mut r = 0_u16;
    // SAFETY: every pointer and length describes a live buffer; detail is writable.
    unsafe {
        assert_eq!(
            rm_finitefieldscodes_gf2m_fill_tables(
                4,
                19,
                exp.as_mut_ptr(),
                16,
                log.as_mut_ptr(),
                16,
                &raw mut d
            ),
            0
        );
        assert_eq!(
            rm_finitefieldscodes_gf2m_mul_tables(
                4,
                19,
                exp.as_ptr(),
                16,
                log.as_ptr(),
                16,
                7,
                9,
                &raw mut r,
                &raw mut d
            ),
            0
        );
        let mut s = 0_u16;
        assert_eq!(
            rm_finitefieldscodes_gf2m_mul(4, 19, 7, 9, &raw mut s, &raw mut d),
            0
        );
        assert_eq!(r, s);
        assert_eq!(
            rm_finitefieldscodes_gf2m_add(4, 19, 7, 9, &raw mut s, &raw mut d),
            0
        );
        assert_eq!(s, 7 ^ 9);
    }
}

#[test]
fn invalid_input_reports_status_and_null_is_rejected() {
    let mut d = detail();
    let mut r = 0_u16;
    // SAFETY: pointers are live or null on purpose; detail is writable.
    unsafe {
        let code = rm_finitefieldscodes_gf2m_inv(4, 19, 0, &raw mut r, &raw mut d);
        assert_ne!(code, 0);
        assert_eq!(d.code, code);
        let code = rm_finitefieldscodes_gf2m_mul(4, 19, 1, 1, core::ptr::null_mut(), &raw mut d);
        assert_eq!(code & 255, 7);
        let code = rm_finitefieldscodes_gf2m_mul(1, 3, 1, 1, &raw mut r, &raw mut d);
        assert_eq!(code & 255, 1);
    }
}
