//! Replay of every row of `tests/data/rs_gf2m.tsv` across the C boundary, and invalid inputs.
#![cfg(test)]
use core::mem::MaybeUninit;
use core::ptr::null_mut;
use ricemath_finite_fields_codes_capi::*;

type Detail = RmFinitefieldscodesErrorDetail;
/// Field and code size of one row: m, polynomial, first root, n, k.
type Spec = (usize, u32, usize, usize, usize);

fn list(text: &str) -> Vec<u16> {
    if text == "-" {
        return Vec::new();
    }
    text.split(',')
        .map(|x| x.parse().unwrap_or(u16::MAX))
        .collect()
}

fn small(v: &[u16]) -> Vec<u8> {
    v.iter().map(|&x| u8::try_from(x).unwrap_or(0)).collect()
}

fn detail() -> Detail {
    // SAFETY: the detail record is plain data and an all-zero value is valid.
    unsafe { MaybeUninit::zeroed().assume_init() }
}

fn scalar(name: &str, s: Spec, a: u16, b: u64) -> (i32, u16) {
    let (mut r, mut d) = (0_u16, detail());
    let (m, p) = (s.0, s.1);
    let code = match name {
        // SAFETY: `r` and `d` are live and writable.
        "mul" => unsafe {
            rm_finitefieldscodes_gf2m_mul(
                m,
                p,
                a,
                u16::try_from(b).unwrap_or(0),
                &raw mut r,
                &raw mut d,
            )
        },
        // SAFETY: `r` and `d` are live and writable.
        "pow" => unsafe { rm_finitefieldscodes_gf2m_pow(m, p, a, b, &raw mut r, &raw mut d) },
        // SAFETY: `r` and `d` are live and writable.
        _ => unsafe { rm_finitefieldscodes_gf2m_inv(m, p, a, &raw mut r, &raw mut d) },
    };
    (code, r)
}

fn generator(s: Spec) -> (i32, Vec<u16>) {
    let (mut out, mut len, mut d) = (vec![9_u16; 300], 0_usize, detail());
    // SAFETY: every pointer and length describes a live buffer.
    let code = unsafe {
        rm_finitefieldscodes_rs2m_generator(
            s.0,
            s.1,
            s.3 - s.4,
            s.2,
            out.as_mut_ptr(),
            300,
            &raw mut len,
            &raw mut d,
        )
    };
    out.truncate(len);
    (code, out)
}

fn encode(s: Spec, msg: &[u16], bytes: bool) -> (i32, Vec<u16>) {
    let (mut out, mut d) = (vec![9_u16; 300], detail());
    let mut scratch = vec![0_u16; 8 * (s.3.saturating_sub(s.4) + 1) + 4];
    if bytes {
        let (b, mut o8) = (small(msg), vec![0_u8; s.3]);
        // SAFETY: every pointer and length describes a live buffer.
        let code = unsafe {
            rm_finitefieldscodes_rs2m_encode_bytes(
                s.0,
                s.1,
                s.3,
                s.4,
                s.2,
                b.as_ptr(),
                b.len(),
                o8.as_mut_ptr(),
                o8.len(),
                scratch.as_mut_ptr(),
                scratch.len(),
                &raw mut d,
            )
        };
        return (code, o8.iter().map(|&x| u16::from(x)).collect());
    }
    // SAFETY: every pointer and length describes a live buffer.
    let code = unsafe {
        rm_finitefieldscodes_rs2m_encode(
            s.0,
            s.1,
            s.3,
            s.4,
            s.2,
            msg.as_ptr(),
            msg.len(),
            out.as_mut_ptr(),
            300,
            scratch.as_mut_ptr(),
            scratch.len(),
            &raw mut d,
        )
    };
    out.truncate(s.3);
    (code, out)
}

fn syndromes(s: Spec, word: &[u16], bytes: bool) -> (i32, Vec<u16>) {
    let (mut out, mut d) = (vec![9_u16; 300], detail());
    let b = small(word);
    let code = if bytes {
        // SAFETY: every pointer and length describes a live buffer.
        unsafe {
            rm_finitefieldscodes_rs2m_syndromes_bytes(
                s.0,
                s.1,
                s.3,
                s.4,
                s.2,
                b.as_ptr(),
                b.len(),
                out.as_mut_ptr(),
                300,
                &raw mut d,
            )
        }
    } else {
        // SAFETY: every pointer and length describes a live buffer.
        unsafe {
            rm_finitefieldscodes_rs2m_syndromes(
                s.0,
                s.1,
                s.3,
                s.4,
                s.2,
                word.as_ptr(),
                word.len(),
                out.as_mut_ptr(),
                300,
                &raw mut d,
            )
        }
    };
    out.truncate(s.3 - s.4);
    (code, out)
}

fn decode(s: Spec, word: &[u16], er: &[usize], bytes: bool) -> (i32, Vec<u16>) {
    let (mut out, mut d, mut len) = (vec![9_u16; 300], detail(), 0_usize);
    let mut scratch = vec![0_u16; 8 * (s.3 - s.4 + 1)];
    if bytes {
        let (b, mut o8) = (small(word), vec![0_u8; s.3]);
        // SAFETY: every pointer and length describes a live buffer.
        let code = unsafe {
            rm_finitefieldscodes_rs2m_decode_bytes(
                s.0,
                s.1,
                s.3,
                s.4,
                s.2,
                b.as_ptr(),
                b.len(),
                er.as_ptr(),
                er.len(),
                o8.as_mut_ptr(),
                o8.len(),
                scratch.as_mut_ptr(),
                scratch.len(),
                &raw mut len,
                &raw mut d,
            )
        };
        return (code, o8.iter().map(|&x| u16::from(x)).collect());
    }
    // SAFETY: every pointer and length describes a live buffer.
    let code = unsafe {
        rm_finitefieldscodes_rs2m_decode(
            s.0,
            s.1,
            s.3,
            s.4,
            s.2,
            word.as_ptr(),
            word.len(),
            er.as_ptr(),
            er.len(),
            out.as_mut_ptr(),
            300,
            scratch.as_mut_ptr(),
            scratch.len(),
            &raw mut len,
            &raw mut d,
        )
    };
    out.truncate(s.3);
    (code, out)
}

fn row(c: &[&str]) {
    let num = |i: usize| c[i].parse::<usize>().unwrap_or_default();
    let s: Spec = (
        num(1),
        u32::try_from(num(2)).unwrap_or(0),
        num(3),
        num(4),
        num(5),
    );
    let want = list(c[8]);
    match c[0] {
        "mul" | "pow" | "inv" => {
            let b = c[7].parse::<u64>().unwrap_or(0);
            let (code, r) = scalar(c[0], s, c[6].parse().unwrap_or(0), b);
            assert_eq!((code, r.to_string()), (0, c[8].to_string()), "{c:?}");
        }
        "prim" => {
            let (mut r, mut d) = (0_u16, detail());
            // SAFETY: `r` and `d` are live and writable.
            let code =
                unsafe { rm_finitefieldscodes_gf2m_add(s.0, s.1, 1, 1, &raw mut r, &raw mut d) };
            assert_eq!(code == 0, c[8] == "1", "{c:?}");
        }
        "gen" => assert_eq!(generator(s), (0, want), "{c:?}"),
        "enc" => {
            assert_eq!(encode(s, &list(c[6]), false), (0, want.clone()), "{c:?}");
            if s.0 == 8 {
                assert_eq!(encode(s, &list(c[6]), true), (0, want), "{c:?}");
            }
        }
        "syn" => {
            assert_eq!(syndromes(s, &list(c[6]), false), (0, want.clone()), "{c:?}");
            if s.0 == 8 {
                assert_eq!(syndromes(s, &list(c[6]), true), (0, want), "{c:?}");
            }
        }
        _ => {
            let (w, er) = (
                list(c[6]),
                list(c[7])
                    .iter()
                    .map(|&x| usize::from(x))
                    .collect::<Vec<_>>(),
            );
            let (code, out) = decode(s, &w, &er, false);
            if c[8] == "FAIL" {
                assert_eq!(code & 255, 6, "{c:?}");
            } else {
                assert_eq!((code, out), (0, want), "{c:?}");
            }
            if s.0 == 8 {
                assert_eq!(decode(s, &w, &er, true).0, code, "{c:?}");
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
    let (mut d, mut r, mut s) = (detail(), 0_u16, 0_u16);
    // SAFETY: every pointer and length describes a live buffer; detail is writable.
    let fill = unsafe {
        rm_finitefieldscodes_gf2m_fill_tables(
            4,
            19,
            exp.as_mut_ptr(),
            16,
            log.as_mut_ptr(),
            16,
            &raw mut d,
        )
    };
    // SAFETY: every pointer and length describes a live buffer; detail is writable.
    let table = unsafe {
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
            &raw mut d,
        )
    };
    // SAFETY: `s` and `d` are live and writable.
    let plain = unsafe { rm_finitefieldscodes_gf2m_mul(4, 19, 7, 9, &raw mut s, &raw mut d) };
    let codes = [fill, table, plain];
    assert_eq!((codes, r), ([0, 0, 0], s));
}

#[test]
fn invalid_input_reports_status_and_null_is_rejected() {
    let (mut d, mut r) = (detail(), 0_u16);
    // SAFETY: pointers are live or null on purpose; detail is writable.
    let zero = unsafe { rm_finitefieldscodes_gf2m_inv(4, 19, 0, &raw mut r, &raw mut d) };
    assert_ne!(zero, 0);
    assert_eq!(d.code, zero);
    // SAFETY: the null output is rejected before use.
    let null = unsafe { rm_finitefieldscodes_gf2m_mul(4, 19, 1, 1, null_mut(), &raw mut d) };
    assert_eq!(null & 255, 7);
    // SAFETY: `r` and `d` are live and writable.
    let field = unsafe { rm_finitefieldscodes_gf2m_mul(1, 3, 1, 1, &raw mut r, &raw mut d) };
    assert_eq!(field & 255, 1);
}
