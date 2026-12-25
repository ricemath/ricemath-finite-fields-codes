//! Replay of every row of `tests/data/ntt_more.tsv` (written by `tools/oracle/gen_ntt_more.py`) through the core.
use ricemath_finite_fields_codes::{Error, Fp, ntt};

fn list(text: &str) -> Vec<u32> {
    let inner = text.trim_start_matches('[').trim_end_matches(']');
    if inner.is_empty() {
        return Vec::new();
    }
    inner.split(',').map(|x| x.parse().unwrap()).collect()
}

fn name(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        other => panic!("unexpected error {other:?}"),
    }
}

fn run(function: &str, args: &[(&str, &str)]) -> Result<Vec<u32>, Error> {
    let get = |k: &str| args.iter().find(|(n, _)| *n == k).map(|(_, v)| *v).unwrap();
    let field = Fp::new(get("p").parse().unwrap())?;
    if function == "ntt::ntt_root" {
        return Ok(vec![ntt::ntt_root(field, get("n").parse().unwrap())?]);
    }
    let (a, b) = (list(get("a")), list(get("b")));
    let (mut out, mut scratch) = (vec![0; a.len()], vec![0; a.len()]);
    ntt::convolve_cyclic_mod(field, &a, &b, &mut out, &mut scratch)?;
    Ok(out)
}

#[test]
fn replay_every_row() {
    let mut counts = std::collections::BTreeMap::new();
    let mut lines = include_str!("data/ntt_more.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\tcase\targs\terror\tout\troutes")
    );
    for line in lines {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c.len(), 6);
        let args: Vec<(&str, &str)> = c[2]
            .split(';')
            .map(|kv| kv.split_once('=').unwrap())
            .collect();
        let (error, out) = match run(c[0], &args) {
            Ok(v) => ("-".to_string(), format!("out={v:?}").replace(' ', "")),
            Err(e) => (name(&e), "-".to_string()),
        };
        assert_eq!(
            (error.as_str(), out.as_str()),
            (c[3], c[4]),
            "{} [{}]",
            c[0],
            c[1]
        );
        *counts.entry(c[0]).or_insert(0) += 1;
    }
    for f in ["ntt::ntt_root", "ntt::convolve_cyclic_mod"] {
        assert!(counts.get(f).copied().unwrap_or(0) > 20, "{f}");
    }
}
