//! Native results of the fixture rows through `call`, one `R` line per row, for the replay under Node.
//!
//! Stdout: tab-separated `R`, function number, case, arguments (16 hex digits of `to_bits`, comma
//! separated, `-` for none), results (same form), status, detail field (`-` for none); the last
//! line is `END <count>`. A row without an error must give a result, a row with an error the error
//! of its column; anything else, and any `BadCall`, is a failure (stderr, exit 1).
use core::fmt::Write as _;
use ricemath_finite_fields_codes_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::Write as _;

const FILES: [&str; 8] = [
    include_str!("../../tests/fixtures/values.tsv"),
    include_str!("../../tests/data/ext_minpoly.tsv"),
    include_str!("../../tests/data/poly_counts.tsv"),
    include_str!("../../tests/data/qr_codes.tsv"),
    include_str!("../../tests/data/rm1_ml.tsv"),
    include_str!("../../tests/data/rs_erasures.tsv"),
    include_str!("../../tests/data/ntt.tsv"),
    include_str!("../../tests/data/ntt_more.tsv"),
];

/// Argument slots by function name, in call order: `n` u32, `n:q` u64, `#n` length of list `n`,
/// `n...` list of u32, `n...q` list of u64, `n...s` list of signed 32-bit values.
const LAYOUTS: [(&str, &str); 68] = [
    ("is_prime", "n"),
    ("rs_generator", "p n k alpha"),
    ("rs_encode", "p n k alpha message..."),
    ("rs_syndromes", "p n k alpha word..."),
    ("rs_decode", "p n k alpha word..."),
    (
        "rs_decode_erasures",
        "p n k alpha #word word... erasures...",
    ),
    ("squarefree_factorization", "p f..."),
    ("distinct_degree_factorization", "p f..."),
    ("equal_degree_factorization", "p d f..."),
    ("factor", "p f..."),
    ("weight_distribution", "p n k generator..."),
    ("krawtchouk", "q n j x"),
    ("macwilliams", "q n k a...q"),
    ("poly_degree", "a..."),
    ("poly_add", "p #a a... b..."),
    ("poly_sub", "p #a a... b..."),
    ("poly_mul", "p #a a... b..."),
    ("poly_rem", "p #a a... b..."),
    ("poly_gcd", "p #a a... b..."),
    ("poly_monic", "p a..."),
    ("poly_derivative", "p a..."),
    ("poly_scale", "p c a..."),
    ("poly_div_rem", "p #a a... b..."),
    ("poly_eval", "p x a..."),
    ("poly_mul_mod", "p #a #b a... b... m..."),
    ("poly_pow_mod", "p #a e:q a... m..."),
    ("bch_generator", "m prim t"),
    ("bch_dimension", "m prim t"),
    ("bch_encode", "m prim t message:q"),
    ("bch_syndromes", "m prim t word:q"),
    ("qr_generators", "n"),
    ("cyclic_encode", "n g:q message:q"),
    ("bch_decode", "m prim t word:q"),
    ("sphere_volume", "q n r"),
    ("singleton_bound", "q n d"),
    ("hamming_bound", "q n d"),
    ("gilbert_varshamov_bound", "q n d"),
    ("plotkin_bound", "n d"),
    ("griesmer_length", "q k d:q"),
    ("hamming_encode", "r message:q"),
    ("hamming_syndrome", "r word:q"),
    ("hamming_decode", "r word:q"),
    ("extended_hamming_encode", "r message:q"),
    ("extended_hamming_decode", "r word:q"),
    ("is_irreducible", "p f..."),
    ("order_of_x", "p f..."),
    ("is_primitive", "p f..."),
    ("first_irreducible", "p m"),
    ("first_primitive", "p m"),
    ("count_irreducible", "p m"),
    ("count_primitive", "p m"),
    ("rm_dimension", "r m"),
    ("rm_generator", "r m"),
    ("rm_encode", "r m message:q"),
    ("rm_decode", "r m word:q"),
    ("rm1_decode_ml", "m word:q"),
    ("rm1_decode_soft", "m soft...s"),
    ("ntt", "p root data..."),
    ("intt", "p root data..."),
    ("convolve_mod", "p #a a... b..."),
    ("ntt_root", "p n"),
    ("convolve_cyclic_mod", "p #a a... b..."),
    ("gf2m_add", "m polynomial a b"),
    ("gf2m_mul", "m polynomial a b"),
    ("gf2m_pow", "m polynomial a e:q"),
    ("gf2m_inv", "m polynomial a"),
    ("gf2m_fill_tables", "m polynomial"),
    ("gf2m_mul_tables", "m polynomial a b #exp exp... log..."),
];

type Fail<T> = Result<T, String>;

fn number<T: core::str::FromStr>(text: &str) -> Fail<T> {
    text.parse().map_err(|_| format!("bad integer {text:?}"))
}

fn items(text: &str) -> Fail<Vec<&str>> {
    let inner = text
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .ok_or_else(|| format!("not a list: {text:?}"))?;
    Ok(if inner.is_empty() {
        Vec::new()
    } else {
        inner.split(',').collect()
    })
}

/// One list value as a slot: kind `q` is the 64-bit pattern, `s` a signed value, else a `u32`.
fn slot(kind: &str, text: &str) -> Fail<f64> {
    Ok(match kind {
        "q" => f64::from_bits(number(text)?),
        "s" => f64::from(number::<i32>(text)?),
        _ => f64::from(number::<u32>(text)?),
    })
}

/// The argument slots of a row, following the layout of its function.
fn arguments(layout: &str, args: &[(&str, &str)]) -> Fail<Vec<f64>> {
    let find = |name: &str| {
        args.iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| *v)
            .ok_or_else(|| format!("no argument {name}"))
    };
    let mut out = Vec::new();
    for token in layout.split(' ') {
        if let Some(name) = token.strip_prefix('#') {
            out.push(f64::from(
                u32::try_from(items(find(name)?)?.len()).map_err(|e| e.to_string())?,
            ));
        } else if let Some((name, kind)) = token.split_once("...") {
            for x in items(find(name)?)? {
                out.push(slot(kind, x)?);
            }
        } else if let Some((name, _)) = token.split_once(':') {
            out.push(slot("q", find(name)?)?);
        } else {
            out.push(slot("", find(token)?)?);
        }
    }
    Ok(out)
}

fn hex(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".to_string();
    }
    let parts: Vec<String> = values
        .iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect();
    parts.join(",")
}

/// The fixture text of the error of a C status and its detail field.
fn error_text(status: i32, field: &str) -> String {
    let kind = match status & 0xff {
        1 => "InvalidInput",
        2 => "BufferTooSmall",
        3 => "NoInverse",
        4 => "NoValue",
        5 => "Overflow",
        6 => "DecodingFailure",
        _ => "Unknown",
    };
    if field.is_empty() {
        kind.to_string()
    } else {
        format!("{kind}:{field}")
    }
}

/// The `R` line of one row.
fn row_line(file: usize, line: &str) -> Fail<Option<String>> {
    let cols: Vec<&str> = line.split('\t').collect();
    let [function, case, args, error, out, _routes] = cols.as_slice() else {
        return Err(format!("file {file}: bad row {line:?}"));
    };
    let short = function.rsplit("::").next().unwrap_or_default();
    let name = if function.starts_with("poly::") {
        format!("poly_{short}")
    } else {
        short.to_string()
    };
    // The module owns its buffers and has no capacity argument, so a too-small buffer cannot occur.
    if error.starts_with("BufferTooSmall") {
        return Ok(None);
    }
    let Some(number_of) = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_str() == Ok(name.as_str()))
    else {
        return Ok(None);
    };
    let (_, layout) = LAYOUTS.get(number_of).copied().ok_or("no layout")?;
    let pairs: Vec<(&str, &str)> = if *args == "-" {
        Vec::new()
    } else {
        args.split(';')
            .filter_map(|kv| kv.split_once('='))
            .collect()
    };
    let slots = arguments(layout, &pairs).map_err(|e| format!("{function} [{case}]: {e}"))?;
    let mut result = Vec::new();
    let (status, field) = match call(
        u32::try_from(number_of).map_err(|e| e.to_string())?,
        &slots,
        &mut result,
    ) {
        Ok(()) => (0, String::new()),
        Err(Fault::Core(f)) => {
            let d = f.detail();
            let bytes: Vec<u8> = d
                .field
                .iter()
                .take_while(|c| **c != 0)
                .map(|c| c.to_ne_bytes()[0])
                .collect();
            (d.code, String::from_utf8_lossy(&bytes).into_owned())
        }
        Err(Fault::BadCall(why)) => return Err(format!("{function} [{case}]: BadCall: {why}")),
    };
    let got = if status == 0 {
        "-".to_string()
    } else {
        error_text(status, &field)
    };
    if got != *error {
        return Err(format!(
            "{function} [{case}]: want error {error}, got {got}"
        ));
    }
    if function.starts_with("ntt::") && status == 0 {
        let parts: Vec<String> = result.iter().map(|x| format!("{x}")).collect();
        let want = format!("out=[{}]", parts.join(","));
        if want != *out {
            return Err(format!("{function} [{case}]: want {out}, got {want}"));
        }
    }
    let shown = if field.is_empty() {
        "-"
    } else {
        field.as_str()
    };
    let mut text = String::new();
    writeln!(
        text,
        "R\t{number_of}\t{case}\t{}\t{}\t{status}\t{shown}",
        hex(&slots),
        hex(&result)
    )
    .map_err(|e| e.to_string())?;
    Ok(Some(text))
}

fn run() -> Fail<String> {
    let mut text = String::new();
    let mut count = 0_usize;
    // `--before N` leaves out the rows of function numbers N and above, for the ports that do not have them yet.
    let mut args = std::env::args().skip(1);
    let before = match (args.next().as_deref(), args.next()) {
        (Some("--before"), Some(n)) => n.parse::<usize>().map_err(|e| e.to_string())?,
        (None, _) => usize::MAX,
        _ => return Err("usage: fixture_results [--before N]".to_string()),
    };
    for (file, body) in FILES.iter().enumerate() {
        let mut lines = body.lines().filter(|l| !l.starts_with('#'));
        if lines.next().is_none_or(|l| !l.starts_with("function\t")) {
            return Err(format!("file {file}: no column line"));
        }
        for line in lines {
            if let Some(r) = row_line(file, line)? {
                let number = r.split('\t').nth(1).and_then(|n| n.parse::<usize>().ok());
                if number.is_some_and(|n| n >= before) {
                    continue;
                }
                text.push_str(&r);
                count += 1;
            }
        }
    }
    writeln!(text, "END {count}").map_err(|e| e.to_string())?;
    Ok(text)
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(text) => match std::io::stdout().write_all(text.as_bytes()) {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(_) => std::process::ExitCode::FAILURE,
        },
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "fixture_results: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}
