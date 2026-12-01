//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` and compares
//! by equality: every value is an exact integer, so there is no tolerance. A function under
//! test is a closure `|row| -> Result<String, Error>` that reads its arguments from the
//! [`Row`] (by name: [`Row::u32`], [`Row::u64`], [`Row::usize`], [`Row::list`],
//! [`Row::list64`], [`Row::field`]) and returns the result in the text form of the column `out`
//! (helpers [`value`], [`out_list`], [`list`], [`factors`], [`decoded`]). An error row expects
//! `Err` with the text of [`error_text`] (`InvalidInput:<name>`, `NoInverse`, `NoValue`,
//! `Overflow`, `DecodingFailure`). The helper collects every failed row and panics at the end
//! with the text `failed rows` and the list. `tests/replay_guard.rs` proves that it rejects
//! wrong results.
//!
//! Examples: `|r| Ok(common::value(r.field().mul(r.u32("a"), r.u32("b"))))`;
//! `|r| { let mut out = vec![0; 200]; let n = poly::mul(r.field(), &r.list("a"), &r.list("b"),
//! &mut out)?; Ok(common::out_list(&out[..n])) }`.
//!
//! Each test file includes this module with `#[cfg(test)] mod common;`. The test
//! `common_helpers_are_used` below names every helper, so no helper is dead code in a test file
//! that uses only some of them.

use core::fmt::Display;
use core::str::FromStr;
use std::fs;
use std::path::PathBuf;

use ricemath_finite_fields_codes::{BinaryDecoded, Error, Factor, Fp};

/// The column names of `values.tsv`, in order.
pub(crate) const COLUMNS: [&str; 6] = ["function", "case", "args", "error", "out", "routes"];

/// One data row of `values.tsv`.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    pub(crate) function: String,
    pub(crate) case: String,
    pub(crate) args: Vec<(String, String)>,
    pub(crate) error: String,
    pub(crate) out: String,
    pub(crate) routes: String,
}

impl Row {
    /// The text of the argument `name`.
    pub(crate) fn arg(&self, name: &str) -> &str {
        self.args.iter().find(|(k, _)| k == name).map_or_else(
            || panic!("{}: no argument {name}", self.function),
            |(_, v)| v.as_str(),
        )
    }

    /// The argument `name` as `u32`.
    pub(crate) fn u32(&self, name: &str) -> u32 {
        parse(self.arg(name))
    }

    /// The argument `name` as `u64`.
    pub(crate) fn u64(&self, name: &str) -> u64 {
        parse(self.arg(name))
    }

    /// The argument `name` as `usize`.
    pub(crate) fn usize(&self, name: &str) -> usize {
        parse(self.arg(name))
    }

    /// The list argument `name` (`[a,b,...]`) as `u32` values.
    pub(crate) fn list(&self, name: &str) -> Vec<u32> {
        parse_list(self.arg(name))
    }

    /// The list argument `name` as `u64` values.
    pub(crate) fn list64(&self, name: &str) -> Vec<u64> {
        parse_list(self.arg(name))
    }

    /// The field GF(p) of the argument `p` (the fixtures give only primes here).
    pub(crate) fn field(&self) -> Fp {
        Fp::new(self.u32("p")).unwrap_or_else(|e| panic!("{}: p: {e}", self.function))
    }
}

fn parse<T: FromStr>(text: &str) -> T
where
    T::Err: Display,
{
    text.parse()
        .unwrap_or_else(|e| panic!("bad integer {text:?}: {e}"))
}

fn parse_list<T: FromStr>(text: &str) -> Vec<T>
where
    T::Err: Display,
{
    let inner = text
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .unwrap_or_else(|| panic!("not a list: {text:?}"));
    if inner.is_empty() {
        return Vec::new();
    }
    inner.split(',').map(parse).collect()
}

/// All data rows of `tests/fixtures/values.tsv` (the header lines `#` are skipped; the column
/// line is checked).
pub(crate) fn all_rows() -> Vec<Row> {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "fixtures",
        "values.tsv",
    ]
    .iter()
    .collect();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    assert_eq!(columns, COLUMNS, "values.tsv: column line");
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), COLUMNS.len(), "values.tsv: bad row {l:?}");
            let args = if f[2] == "-" {
                Vec::new()
            } else {
                f[2].split(';')
                    .map(|kv| {
                        let (k, v) = kv
                            .split_once('=')
                            .unwrap_or_else(|| panic!("bad argument {kv:?}"));
                        (k.to_string(), v.to_string())
                    })
                    .collect()
            };
            Row {
                function: f[0].to_string(),
                case: f[1].to_string(),
                args,
                error: f[3].to_string(),
                out: f[4].to_string(),
                routes: f[5].to_string(),
            }
        })
        .collect()
}

/// The rows of one function (`module::name`).
pub(crate) fn rows(function: &str) -> Vec<Row> {
    all_rows()
        .into_iter()
        .filter(|r| r.function == function)
        .collect()
}

/// The fixture text of an error.
pub(crate) fn error_text(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::BufferTooSmall { name, .. } => format!("BufferTooSmall:{name}"),
        Error::NoInverse => "NoInverse".to_string(),
        Error::NoValue { .. } => "NoValue".to_string(),
        Error::Overflow { .. } => "Overflow".to_string(),
        Error::DecodingFailure => "DecodingFailure".to_string(),
        other => format!("{other:?}"),
    }
}

/// `[a,b,...]`.
pub(crate) fn list<T: Display>(v: &[T]) -> String {
    let parts: Vec<String> = v.iter().map(ToString::to_string).collect();
    format!("[{}]", parts.join(","))
}

/// `value=<v>`.
pub(crate) fn value<T: Display>(v: T) -> String {
    format!("value={v}")
}

/// `out=[a,b,...]`.
pub(crate) fn out_list<T: Display>(v: &[T]) -> String {
    format!("out={}", list(v))
}

/// `factors=[..]^k|[..]^k` (`-` for no factor) of the first `count` entries.
pub(crate) fn factors(f: &[Factor], count: usize) -> String {
    let parts: Vec<String> = f[..count]
        .iter()
        .map(|x| format!("{}^{}", list(x.poly()), x.multiplicity))
        .collect();
    if parts.is_empty() {
        "factors=-".to_string()
    } else {
        format!("factors={}", parts.join("|"))
    }
}

/// `codeword=..;message=..;errors=..`.
pub(crate) fn decoded(d: &BinaryDecoded) -> String {
    format!(
        "codeword={};message={};errors={}",
        d.codeword, d.message, d.errors
    )
}

/// The counts of a replay: value rows and error rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Replay {
    pub(crate) rows: usize,
    pub(crate) error_rows: usize,
}

/// Runs `f` on every row of `function` and compares with the columns `error` and `out`.
///
/// # Panics
///
/// With `failed rows` and the list, when a row fails; when the function has no row.
pub(crate) fn replay<F>(function: &str, f: F) -> Replay
where
    F: Fn(&Row) -> Result<String, Error>,
{
    let all = rows(function);
    assert!(!all.is_empty(), "{function}: no fixture rows");
    let mut failed = Vec::new();
    let mut counts = Replay {
        rows: 0,
        error_rows: 0,
    };
    for row in &all {
        let got = match f(row) {
            Ok(text) => ("-".to_string(), text),
            Err(e) => (error_text(&e), "-".to_string()),
        };
        if row.error == "-" {
            counts.rows += 1;
        } else {
            counts.error_rows += 1;
        }
        if got.0 != row.error || got.1 != row.out {
            failed.push(format!(
                "{} [{}] args {:?}: want ({}, {}), got ({}, {})",
                row.function, row.case, row.args, row.error, row.out, got.0, got.1
            ));
        }
    }
    assert!(
        failed.is_empty(),
        "{function}: {} failed rows:\n{}",
        failed.len(),
        failed
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    counts
}

#[test]
fn common_helpers_are_used() {
    let r = &rows("field::add")[0];
    assert!(!r.case.is_empty() && !r.routes.is_empty());
    let _ = (r.u32("p"), r.u64("a"), r.usize("b"), r.field());
    let p = &rows("poly::add")[0];
    let _ = (p.list("a"), p.list64("b"));
    assert_eq!(value(3), "value=3");
    assert_eq!(out_list(&[1, 2]), "out=[1,2]");
    assert_eq!(factors(&[Factor::EMPTY], 0), "factors=-");
    let d = BinaryDecoded {
        codeword: 1,
        message: 2,
        errors: 0,
    };
    assert_eq!(decoded(&d), "codeword=1;message=2;errors=0");
    assert_eq!(error_text(&Error::NoInverse), "NoInverse");
    let c = replay("field::is_prime", |row| {
        Ok(value(ricemath_finite_fields_codes::is_prime(row.u32("n"))))
    });
    assert_eq!(c.rows + c.error_rows, rows("field::is_prime").len());
}
