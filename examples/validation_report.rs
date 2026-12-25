//! Deterministic exact fixture validation, grouped by function and oracle routes.
use core::fmt::Write as _;
use ricemath_finite_fields_codes::rs_gf2m::{
    Gf2m, rs2m_decode, rs2m_decode_bytes, rs2m_encode, rs2m_encode_bytes, rs2m_generator,
    rs2m_syndromes, rs2m_syndromes_bytes,
};
use ricemath_finite_fields_codes::{self as ff, Error, ExtField, Factor, Fp, ntt, poly};
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::process::ExitCode;

// The report reads fixtures independently of the assertion-based test harness.
struct Row {
    function: String,
    case: String,
    args: Vec<(String, String)>,
    error: String,
    out: String,
    routes: String,
}

impl Row {
    fn arg(&self, name: &str) -> Result<&str, Error> {
        self.args
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
            .ok_or_else(invalid_fixture)
    }

    fn u32(&self, name: &str) -> Result<u32, Error> {
        parse(self.arg(name)?)
    }

    fn u64(&self, name: &str) -> Result<u64, Error> {
        parse(self.arg(name)?)
    }

    fn usize(&self, name: &str) -> Result<usize, Error> {
        parse(self.arg(name)?)
    }

    fn list(&self, name: &str) -> Result<Vec<u32>, Error> {
        parse_list(self.arg(name)?)
    }

    fn list64(&self, name: &str) -> Result<Vec<u64>, Error> {
        parse_list(self.arg(name)?)
    }

    fn field(&self) -> Result<Fp, Error> {
        Fp::new(self.u32("p")?)
    }
}

fn invalid_fixture() -> Error {
    Error::InvalidInput {
        name: "fixture",
        reason: "malformed fixture data",
    }
}

fn parse<T: core::str::FromStr>(text: &str) -> Result<T, Error> {
    text.parse().map_err(|_| invalid_fixture())
}

fn parse_list<T: core::str::FromStr>(text: &str) -> Result<Vec<T>, Error> {
    let inner = text
        .strip_prefix('[')
        .and_then(|text| text.strip_suffix(']'))
        .ok_or_else(invalid_fixture)?;
    if inner.is_empty() {
        return Ok(Vec::new());
    }
    inner.split(',').map(parse).collect()
}

fn parse_rows(text: &str) -> Result<Vec<Row>, Error> {
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    if lines.next() != Some("function\tcase\targs\terror\tout\troutes") {
        return Err(invalid_fixture());
    }
    lines
        .map(|line| {
            let columns: Vec<&str> = line.split('\t').collect();
            let [function, case, args, error, out, routes] = columns.as_slice() else {
                return Err(invalid_fixture());
            };
            let args = if *args == "-" {
                Vec::new()
            } else {
                args.split(';')
                    .map(|arg| {
                        let (key, value) = arg.split_once('=').ok_or_else(invalid_fixture)?;
                        Ok((key.to_owned(), value.to_owned()))
                    })
                    .collect::<Result<_, Error>>()?
            };
            Ok(Row {
                function: (*function).to_owned(),
                case: (*case).to_owned(),
                args,
                error: (*error).to_owned(),
                out: (*out).to_owned(),
                routes: (*routes).to_owned(),
            })
        })
        .collect()
}

fn error_text(error: &Error) -> String {
    match error {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::BufferTooSmall { name, .. } => format!("BufferTooSmall:{name}"),
        Error::NoInverse => "NoInverse".to_owned(),
        Error::NoValue { .. } => "NoValue".to_owned(),
        Error::Overflow { .. } => "Overflow".to_owned(),
        Error::DecodingFailure => "DecodingFailure".to_owned(),
        other => format!("{other:?}"),
    }
}

fn list<T: core::fmt::Display>(values: &[T]) -> String {
    let parts: Vec<String> = values.iter().map(ToString::to_string).collect();
    format!("[{}]", parts.join(","))
}

fn value<T: core::fmt::Display>(value: T) -> String {
    format!("value={value}")
}

fn out_list<T: core::fmt::Display>(values: &[T]) -> String {
    format!("out={}", list(values))
}

fn factors(factors: &[Factor]) -> String {
    let parts: Vec<String> = factors
        .iter()
        .map(|factor| format!("{}^{}", list(factor.poly()), factor.multiplicity))
        .collect();
    if parts.is_empty() {
        "factors=-".to_owned()
    } else {
        format!("factors={}", parts.join("|"))
    }
}

fn decoded(decoded: &ff::BinaryDecoded) -> String {
    format!(
        "codeword={};message={};errors={}",
        decoded.codeword, decoded.message, decoded.errors
    )
}

fn prefix<T>(out: &[T], len: usize) -> Result<&[T], Error> {
    out.get(..len).ok_or(Error::BufferTooSmall {
        name: "report",
        needed: len,
    })
}

fn field(r: &Row, name: &str) -> Result<String, Error> {
    if name == "new" {
        return Fp::new(r.u32("p")?).map(|f| format!("p={}", f.modulus()));
    }
    if name == "is_prime" {
        return Ok(value(ff::is_prime(r.u32("n")?)));
    }
    let f = r.field()?;
    Ok(match name {
        "add" => value(f.add(r.u32("a")?, r.u32("b")?)),
        "sub" => value(f.sub(r.u32("a")?, r.u32("b")?)),
        "mul" => value(f.mul(r.u32("a")?, r.u32("b")?)),
        "div" => value(f.div(r.u32("a")?, r.u32("b")?)?),
        "neg" => value(f.neg(r.u32("a")?)),
        "inv" => value(f.inv(r.u32("a")?)?),
        "order" => value(f.order(r.u32("a")?)?),
        "pow" => value(f.pow(r.u32("a")?, r.u64("e")?)),
        "primitive_root" => value(f.primitive_root()),
        _ => return Err(unknown()),
    })
}

fn extension(r: &Row, name: &str) -> Result<String, Error> {
    let f = ExtField::new(r.field()?, &r.list("modulus")?)?;
    if name == "new" {
        return Ok(format!("m={}", f.degree()));
    }
    let a = r.list("a")?;
    let mut out = [7; 40];
    match name {
        "trace" => return f.trace(&a).map(value),
        "norm" => return f.norm(&a).map(value),
        "add" => f.add(&a, &r.list("b")?, &mut out)?,
        "sub" => f.sub(&a, &r.list("b")?, &mut out)?,
        "mul" => f.mul(&a, &r.list("b")?, &mut out)?,
        "inv" => f.inv(&a, &mut out)?,
        "pow" => f.pow(&a, r.u64("e")?, &mut out)?,
        "frobenius" => f.frobenius(&a, &mut out)?,
        _ => return Err(unknown()),
    }
    Ok(out_list(prefix(&out, f.degree())?))
}

fn polynomial(r: &Row, name: &str) -> Result<String, Error> {
    let a = r.list("a")?;
    if name == "degree" {
        return Ok(poly::degree(&a).map_or_else(|| value("none"), value));
    }
    let f = r.field()?;
    let mut out = [7; 2 * ff::MAX_LEN + 3];
    let len = match name {
        "add" => poly::add(f, &a, &r.list("b")?, &mut out)?,
        "sub" => poly::sub(f, &a, &r.list("b")?, &mut out)?,
        "mul" => poly::mul(f, &a, &r.list("b")?, &mut out)?,
        "gcd" => poly::gcd(f, &a, &r.list("b")?, &mut out)?,
        "rem" => poly::rem(f, &a, &r.list("b")?, &mut out)?,
        "div_rem" => {
            let mut rem = [7; 2 * ff::MAX_LEN + 3];
            let (nq, nr) = poly::div_rem(f, &a, &r.list("b")?, &mut out, &mut rem)?;
            return Ok(format!(
                "q={};r={}",
                list(prefix(&out, nq)?),
                list(prefix(&rem, nr)?)
            ));
        }
        _ => return polynomial_unary_or_modular(r, name, f, &a),
    };
    Ok(out_list(prefix(&out, len)?))
}

fn polynomial_unary_or_modular(r: &Row, name: &str, f: Fp, a: &[u32]) -> Result<String, Error> {
    let mut out = [7; 2 * ff::MAX_LEN + 3];
    let len = match name {
        "scale" => poly::scale(f, a, r.u32("c")?, &mut out)?,
        "monic" => poly::monic(f, a, &mut out)?,
        "eval" => return poly::eval(f, a, r.u32("x")?).map(value),
        "derivative" => poly::derivative(f, a, &mut out)?,
        "mul_mod" => poly::mul_mod(f, a, &r.list("b")?, &r.list("m")?, &mut out)?,
        "pow_mod" => poly::pow_mod(f, a, r.u64("e")?, &r.list("m")?, &mut out)?,
        _ => return Err(unknown()),
    };
    Ok(out_list(prefix(&out, len)?))
}

fn factoring(r: &Row, name: &str) -> Result<String, Error> {
    let f = r.field()?;
    let a = r.list("f")?;
    let mut fs = vec![Factor::EMPTY; 70];
    let count = match name {
        "is_irreducible" => return ff::is_irreducible(f, &a).map(value),
        "is_primitive" => return ff::is_primitive(f, &a).map(value),
        "order_of_x" => return ff::order_of_x(f, &a).map(value),
        "squarefree_factorization" => ff::squarefree_factorization(f, &a, &mut fs)?,
        "distinct_degree_factorization" => ff::distinct_degree_factorization(f, &a, &mut fs)?,
        "equal_degree_factorization" => {
            ff::equal_degree_factorization(f, &a, r.usize("d")?, &mut fs)?
        }
        "factor" => ff::factor(f, &a, &mut fs)?,
        _ => return Err(unknown()),
    };
    Ok(factors(prefix(&fs, count)?))
}

fn binary_code(r: &Row, name: &str) -> Result<String, Error> {
    let p = r.u32("r")?;
    match name {
        "hamming_encode" => ff::hamming_encode(p, r.u64("message")?).map(value),
        "extended_hamming_encode" => ff::extended_hamming_encode(p, r.u64("message")?).map(value),
        "hamming_syndrome" => ff::hamming_syndrome(p, r.u64("word")?).map(value),
        "hamming_decode" => ff::hamming_decode(p, r.u64("word")?).map(|d| decoded(&d)),
        "extended_hamming_decode" => {
            ff::extended_hamming_decode(p, r.u64("word")?).map(|d| decoded(&d))
        }
        "rm_dimension" => ff::rm_dimension(p, r.u32("m")?).map(value),
        "rm_encode" => ff::rm_encode(p, r.u32("m")?, r.u64("message")?).map(value),
        "rm_decode" => ff::rm_decode(p, r.u32("m")?, r.u64("word")?).map(|d| decoded(&d)),
        "rm_generator" => {
            let mut out = [0; 64];
            let len = ff::rm_generator(p, r.u32("m")?, &mut out)?;
            Ok(format!("rows={}", list(prefix(&out, len)?)))
        }
        _ => Err(unknown()),
    }
}

fn bch(r: &Row, name: &str) -> Result<String, Error> {
    let (m, prim, t) = (r.u32("m")?, r.u32("prim")?, r.u32("t")?);
    match name {
        "bch_generator" => ff::bch_generator(m, prim, t).map(value),
        "bch_dimension" => ff::bch_dimension(m, prim, t).map(value),
        "bch_encode" => ff::bch_encode(m, prim, t, r.u64("message")?).map(value),
        "bch_decode" => ff::bch_decode(m, prim, t, r.u64("word")?).map(|d| decoded(&d)),
        "bch_syndromes" => {
            let mut out = [0; 126];
            ff::bch_syndromes(m, prim, t, r.u64("word")?, &mut out)?;
            Ok(out_list(prefix(&out, r.usize("t")? * 2)?))
        }
        _ => Err(unknown()),
    }
}

fn reed_solomon(r: &Row, name: &str) -> Result<String, Error> {
    let (f, n, k, alpha) = (r.field()?, r.usize("n")?, r.usize("k")?, r.u32("alpha")?);
    let mut out = [7; 70];
    let len = match name {
        "rs_generator" => ff::rs_generator(f, n, k, alpha, &mut out)?,
        "rs_encode" => {
            ff::rs_encode(f, n, k, alpha, &r.list("message")?, &mut out)?;
            n
        }
        "rs_syndromes" => {
            ff::rs_syndromes(f, n, k, alpha, &r.list("word")?, &mut out)?;
            n - k
        }
        "rs_decode" => {
            let errors = ff::rs_decode(f, n, k, alpha, &r.list("word")?, &mut out)?;
            return Ok(format!("{};errors={errors}", out_list(prefix(&out, n)?)));
        }
        _ => return Err(unknown()),
    };
    Ok(out_list(prefix(&out, len)?))
}

fn enumerator(r: &Row, name: &str) -> Result<String, Error> {
    let mut out = [99; 70];
    match name {
        "weight_distribution" => ff::weight_distribution(
            r.field()?,
            r.usize("n")?,
            r.usize("k")?,
            &r.list("generator")?,
            &mut out,
        )?,
        "macwilliams" => ff::macwilliams(
            r.u32("q")?,
            r.usize("n")?,
            r.u32("k")?,
            &r.list64("a")?,
            &mut out,
        )?,
        "krawtchouk" => {
            return ff::krawtchouk(r.u32("q")?, r.u32("n")?, r.u32("j")?, r.u32("x")?).map(value);
        }
        _ => return Err(unknown()),
    }
    Ok(out_list(prefix(&out, r.usize("n")? + 1)?))
}

fn bounds(r: &Row, name: &str) -> Result<String, Error> {
    let n = r.u32("n")?;
    match name {
        "sphere_volume" => ff::sphere_volume(r.u32("q")?, n, r.u32("r")?).map(value),
        "singleton_bound" => ff::singleton_bound(r.u32("q")?, n, r.u32("d")?).map(value),
        "hamming_bound" => ff::hamming_bound(r.u32("q")?, n, r.u32("d")?).map(value),
        "gilbert_varshamov_bound" => {
            ff::gilbert_varshamov_bound(r.u32("q")?, n, r.u32("d")?).map(value)
        }
        "plotkin_bound" => ff::plotkin_bound(n, r.u32("d")?).map(value),
        _ => Err(unknown()),
    }
}

fn transform(r: &Row, name: &str) -> Result<String, Error> {
    let f = r.field()?;
    if name == "ntt_root" {
        return ntt::ntt_root(f, r.usize("n")?).map(|w| out_list(&[w]));
    }
    if name == "convolve_mod" || name == "convolve_cyclic_mod" {
        let (a, b) = (r.list("a")?, r.list("b")?);
        let n = if name == "convolve_mod" {
            (a.len() + b.len()).next_power_of_two()
        } else {
            a.len()
        };
        let (mut out, mut scratch) = (vec![0; n], vec![0; n]);
        if name == "convolve_mod" {
            let m = ntt::convolve_mod(f, &a, &b, &mut out, &mut scratch)?;
            out.truncate(m);
        } else {
            ntt::convolve_cyclic_mod(f, &a, &b, &mut out, &mut scratch)?;
        }
        return Ok(out_list(&out));
    }
    let mut data = r.list("data")?;
    let root = r.u32("root")?;
    match name {
        "ntt" => ntt::ntt(f, &mut data, root)?,
        "intt" => ntt::intt(f, &mut data, root)?,
        _ => return Err(unknown()),
    }
    Ok(out_list(&data))
}

fn unknown() -> Error {
    Error::InvalidInput {
        name: "function",
        reason: "unknown report function",
    }
}

fn evaluate(r: &Row) -> Result<String, Error> {
    let (module, name) = r.function.split_once("::").ok_or_else(unknown)?;
    match (module, name) {
        ("field", _) => field(r, name),
        ("ext", _) => extension(r, name),
        ("poly", _) => polynomial(r, name),
        ("irreducible", "first_irreducible" | "first_primitive") => {
            let mut out = [7; 70];
            let search = if name == "first_irreducible" {
                ff::first_irreducible
            } else {
                ff::first_primitive
            };
            let len = search(r.field()?, r.usize("m")?, &mut out)?;
            Ok(out_list(prefix(&out, len)?))
        }
        ("irreducible" | "sqfree" | "factor", _) => factoring(r, name),
        ("hamming" | "reed_muller", _) => binary_code(r, name),
        ("bch" | "bch_decode", _) => bch(r, name),
        ("reed_solomon" | "rs_decode", _) => reed_solomon(r, name),
        ("weights", _) => enumerator(r, name),
        ("ntt", _) => transform(r, name),
        ("bounds", "griesmer_length") => {
            ff::griesmer_length(r.u32("q")?, r.u32("k")?, r.u64("d")?).map(value)
        }
        ("bounds", _) => bounds(r, name),
        _ => Err(unknown()),
    }
}

#[derive(Default)]
struct Counts {
    values: usize,
    errors: usize,
    failed: usize,
    routes: BTreeMap<String, usize>,
}

fn tally(report: &mut BTreeMap<String, Counts>, name: &str, route: &str, is_error: bool, ok: bool) {
    let c = report.entry(name.to_owned()).or_default();
    if is_error {
        c.errors += 1;
    } else {
        c.values += 1;
    }
    *c.routes.entry(route.to_owned()).or_default() += 1;
    if !ok {
        c.failed += 1;
    }
}

fn symbols(text: &str) -> Vec<u16> {
    if text == "-" {
        return Vec::new();
    }
    text.split(',')
        .map(|x| x.parse().unwrap_or(u16::MAX))
        .collect()
}

fn bytes(symbols: &[u16]) -> Vec<u8> {
    symbols
        .iter()
        .map(|&x| u8::try_from(x).unwrap_or(0))
        .collect()
}

/// The first `len` entries of `got` equal `want`.
fn same(got: &[u16], len: usize, want: &[u16]) -> bool {
    prefix(got, len).is_ok_and(|head| head == want)
}

/// One row of `tests/data/rs_gf2m.tsv`: the results are (function, is error row, matches).
fn gf2m_row(line: &str) -> Result<Vec<(&'static str, bool, bool)>, Error> {
    let columns: Vec<&str> = line.split('\t').collect();
    let [kind, m, poly, fr, n, k, a, b, result] = columns.as_slice() else {
        return Err(invalid_fixture());
    };
    if !matches!(*kind, "gen" | "enc" | "syn" | "dec") {
        return Ok(Vec::new());
    }
    let f = Gf2m::new(parse(m)?, parse(poly)?)?;
    let (fr, n, k): (usize, usize, usize) = (parse(fr)?, parse(n)?, parse(k)?);
    let parity = n.checked_sub(k).ok_or_else(invalid_fixture)?;
    let want = symbols(result);
    let word = symbols(a);
    let eight = f.m() == 8;
    let mut out = vec![9_u16; 300];
    let mut scratch = vec![0_u16; 8 * (parity + 1) + 4];
    let mut res = Vec::new();
    match *kind {
        "gen" => {
            let ok = rs2m_generator(f, parity, fr, &mut out)
                .is_ok_and(|len| same(&out, len, &want) && len == want.len());
            res.push(("rs2m_generator", false, ok));
        }
        "enc" => {
            let ok = rs2m_encode(f, n, k, fr, &word, &mut out, &mut scratch).is_ok()
                && same(&out, n, &want);
            res.push(("rs2m_encode", false, ok));
            if eight {
                let mut out8 = vec![0_u8; n];
                let ok = rs2m_encode_bytes(f, n, k, fr, &bytes(&word), &mut out8, &mut scratch)
                    .is_ok()
                    && out8 == bytes(&want);
                res.push(("rs2m_encode_bytes", false, ok));
            }
        }
        "syn" => {
            let ok =
                rs2m_syndromes(f, n, k, fr, &word, &mut out).is_ok() && same(&out, parity, &want);
            res.push(("rs2m_syndromes", false, ok));
            if eight {
                let mut out16 = vec![9_u16; parity];
                let ok = rs2m_syndromes_bytes(f, n, k, fr, &bytes(&word), &mut out16).is_ok()
                    && out16 == want;
                res.push(("rs2m_syndromes_bytes", false, ok));
            }
        }
        _ => {
            let erasures: Vec<usize> = symbols(b).iter().map(|&x| usize::from(x)).collect();
            let got = rs2m_decode(f, n, k, fr, &word, &erasures, &mut out, &mut scratch);
            let fail = *result == "FAIL";
            let ok = if fail {
                got == Err(Error::DecodingFailure)
            } else {
                got.is_ok() && same(&out, n, &want)
            };
            res.push(("rs2m_decode", fail, ok));
            if eight {
                let mut out8 = vec![0_u8; n];
                let got8 = rs2m_decode_bytes(
                    f,
                    n,
                    k,
                    fr,
                    &bytes(&word),
                    &erasures,
                    &mut out8,
                    &mut scratch,
                );
                let ok = got8 == got && (fail || out8 == bytes(&want));
                res.push(("rs2m_decode_bytes", fail, ok));
            }
        }
    }
    Ok(res)
}

fn main() -> Result<ExitCode, Box<dyn core::error::Error>> {
    let mut report: BTreeMap<String, Counts> = BTreeMap::new();
    let mut failures = Vec::new();
    for file in [
        "tests/fixtures/values.tsv",
        "tests/data/ntt.tsv",
        "tests/data/ntt_more.tsv",
    ] {
        let text = std::fs::read_to_string(format!("{}/{file}", env!("CARGO_MANIFEST_DIR")))?;
        for r in parse_rows(&text)? {
            let c = report.entry(r.function.clone()).or_default();
            if r.error == "-" {
                c.values += 1;
            } else {
                c.errors += 1;
            }
            *c.routes.entry(r.routes.clone()).or_default() += 1;
            let got = match evaluate(&r) {
                Ok(text) => ("-".to_owned(), text),
                Err(e) => (error_text(&e), "-".to_owned()),
            };
            if got != (r.error.clone(), r.out.clone()) {
                c.failed += 1;
                failures.push(format!(
                    "{} [{}] args {:?}: want ({}, {}), got ({}, {})",
                    r.function, r.case, r.args, r.error, r.out, got.0, got.1
                ));
            }
        }
    }
    let gf2m = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/rs_gf2m.tsv"
    ))?;
    for line in gf2m
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("kind"))
    {
        for (name, is_error, ok) in gf2m_row(line)? {
            tally(&mut report, &format!("rs_gf2m::{name}"), "D", is_error, ok);
            if !ok {
                failures.push(format!("rs_gf2m::{name}: row differs: {line}"));
            }
        }
    }
    let mut stdout = io::stdout().lock();
    write!(stdout, "{{")?;
    for (i, (name, c)) in report.iter().enumerate() {
        let mut routes = ["O", "O,S", "O,S,X", "O,X"]
            .map(|route| format!("\"{route}\": {}", c.routes.get(route).copied().unwrap_or(0)))
            .join(", ");
        if let Some(d) = c.routes.get("D") {
            write!(routes, ", \"D\": {d}")?;
        }
        let comma = if i + 1 == report.len() { "" } else { "," };
        write!(
            stdout,
            "\"{name}\": {{\"error_rows\": {}, \"failed_rows\": {}, \"routes\": {{{routes}}}, \"value_rows\": {}}}{comma}",
            c.errors, c.failed, c.values
        )?;
    }
    writeln!(stdout, "}}")?;
    let mut stderr = io::stderr().lock();
    for failure in &failures {
        writeln!(stderr, "{failure}")?;
    }
    Ok(if failures.is_empty() && report.len() == 81 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_fixture_text_when_parsed_then_rows_and_errors_are_preserved() {
        let text = std::fs::read_to_string("tests/fixtures/values.tsv")
            .unwrap_or_else(|error| panic!("fixture: {error}"));
        let parsed = parse_rows(&text).unwrap_or_else(|error| panic!("parse: {error}"));
        let expected = common::all_rows();
        assert_eq!(parsed.len(), expected.len());
        for (actual, expected) in parsed.iter().zip(&expected) {
            assert_eq!(actual.function, expected.function);
            assert_eq!(actual.case, expected.case);
            assert_eq!(actual.args, expected.args);
            assert_eq!(actual.error, expected.error);
            assert_eq!(actual.out, expected.out);
            assert_eq!(actual.routes, expected.routes);
            let got = evaluate(actual);
            let got = match got {
                Ok(out) => ("-".to_owned(), out),
                Err(error) => (error_text(&error), "-".to_owned()),
            };
            assert_eq!(got, (expected.error.clone(), expected.out.clone()));
        }
    }

    #[test]
    fn given_malformed_fixture_when_parsed_then_an_error_is_returned() {
        for text in [
            "",
            "bad header",
            "function\tcase\targs\terror\tout\troutes\nshort",
        ] {
            assert!(parse_rows(text).is_err());
        }
    }

    #[test]
    fn given_output_length_when_checked_then_only_valid_prefixes_are_returned() {
        let out = [1, 2];
        assert_eq!(prefix(&out, 0), Ok([].as_slice()));
        assert_eq!(prefix(&out, 2), Ok(out.as_slice()));
        assert!(matches!(
            prefix(&out, 3),
            Err(Error::BufferTooSmall { needed: 3, .. })
        ));
    }
}
