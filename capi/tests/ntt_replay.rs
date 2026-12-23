//! Replay of every row of tests/data/ntt.tsv across the C boundary: values, status and field name.
#![cfg(test)]
use core::mem::MaybeUninit;
use ricemath_finite_fields_codes_capi::*;

fn list(text: &str) -> Vec<u32> {
    let inner = text
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .unwrap_or("?");
    inner
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap_or(u32::MAX))
        .collect()
}

fn run(function: &str, args: &[(&str, &str)]) -> (i32, String, Vec<u32>) {
    let get = |k: &str| args.iter().find(|(n, _)| *n == k).map_or("?", |(_, v)| *v);
    let p: u32 = get("p").parse().unwrap_or_default();
    // SAFETY: the detail record is plain data and an all-zero value is valid.
    let mut detail: RmFinitefieldscodesErrorDetail = unsafe { MaybeUninit::zeroed().assume_init() };
    let mut len = 0_usize;
    let (code, out) = if function == "ntt::convolve_mod" {
        let (a, b) = (list(get("a")), list(get("b")));
        let n = (a.len() + b.len()).next_power_of_two();
        let (mut out, mut scratch) = (vec![0_u32; n], vec![0_u32; n]);
        // SAFETY: every pointer and length describes a live buffer; out_len and detail are writable.
        let code = unsafe {
            rm_finitefieldscodes_convolve_mod(
                p,
                a.as_ptr(),
                a.len(),
                b.as_ptr(),
                b.len(),
                out.as_mut_ptr(),
                out.len(),
                scratch.as_mut_ptr(),
                scratch.len(),
                &raw mut len,
                &raw mut detail,
            )
        };
        (code, out)
    } else {
        let (data, root) = (list(get("data")), get("root").parse().unwrap_or_default());
        let mut out = vec![0_u32; data.len().max(1)];
        let f = if function == "ntt::ntt" {
            rm_finitefieldscodes_ntt
        } else {
            rm_finitefieldscodes_intt
        };
        // SAFETY: every pointer and length describes a live buffer; out_len and detail are writable.
        let code = unsafe {
            f(
                p,
                data.as_ptr(),
                data.len(),
                root,
                out.as_mut_ptr(),
                out.len(),
                &raw mut len,
                &raw mut detail,
            )
        };
        (code, out)
    };
    let bytes: Vec<u8> = detail
        .field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    let mut out = out;
    out.truncate(len);
    (code, String::from_utf8_lossy(&bytes).into_owned(), out)
}

#[test]
fn replay_every_row() {
    let mut counts = std::collections::BTreeMap::new();
    let mut lines = include_str!("../../tests/data/ntt.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\tcase\targs\terror\tout\troutes")
    );
    for line in lines {
        let c: Vec<&str> = line.split('\t').collect();
        let args: Vec<(&str, &str)> = c[2]
            .split(';')
            .map(|kv| kv.split_once('=').unwrap_or(("?", "?")))
            .collect();
        let (code, field, out) = run(c[0], &args);
        let (error, shown) = if code == 0 {
            ("-".to_string(), format!("out={out:?}").replace(' ', ""))
        } else {
            assert_eq!(code & 0xff, 1, "{} [{}]", c[0], c[1]);
            (format!("InvalidInput:{field}"), "-".to_string())
        };
        assert_eq!(
            (error.as_str(), shown.as_str()),
            (c[3], c[4]),
            "{} [{}]",
            c[0],
            c[1]
        );
        *counts.entry(c[0]).or_insert(0) += 1;
    }
    for f in ["ntt::ntt", "ntt::intt", "ntt::convolve_mod"] {
        assert!(counts.get(f).copied().unwrap_or(0) > 20, "{f}");
    }
}
