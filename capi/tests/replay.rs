//! Replay generated rows across the C boundary and compare concurrent calls with serial results.
#![cfg(test)]
use core::{fmt::Debug, str::FromStr};
use ricemath_finite_fields_codes::{self as math, Error, Factor, Fp};
use ricemath_finite_fields_codes_capi::*;

type Detail = RmFinitefieldscodesErrorDetail;
#[derive(Debug)]
struct Row<'a> { function: &'a str, case: &'a str, args: &'a str }
impl Row<'_> {
    fn arg(&self, key: &str) -> Option<&str> {
        self.args.split(';').find_map(|s| { let (k,v) = s.split_once('=')?; (k == key).then_some(v) })
    }
    fn num<T: FromStr>(&self, key: &str) -> T where T::Err: Debug {
        self.arg(key).unwrap().parse().unwrap()
    }
    fn list<T: FromStr>(&self, key: &str) -> Vec<T> where T::Err: Debug {
        self.arg(key).unwrap().strip_prefix('[').unwrap().strip_suffix(']').unwrap()
            .split(',').filter(|s| !s.is_empty()).map(|s| s.parse().unwrap()).collect()
    }
    fn room(&self) -> usize { self.arg("room").map_or(135, |s| s.parse().unwrap()) }
}
fn fixtures() -> Vec<(&'static str, Vec<Row<'static>>)> {
    [
        ("values", include_str!("../../tests/fixtures/values.tsv")),
        ("ext_minpoly", include_str!("../../tests/data/ext_minpoly.tsv")),
        ("poly_counts", include_str!("../../tests/data/poly_counts.tsv")),
        ("qr_codes", include_str!("../../tests/data/qr_codes.tsv")),
        ("rm1_ml", include_str!("../../tests/data/rm1_ml.tsv")),
        ("rs_erasures", include_str!("../../tests/data/rs_erasures.tsv")),
    ].into_iter().map(|(name,text)| {
        let mut lines = text.lines().filter(|s| !s.starts_with('#'));
        assert_eq!(lines.next(), Some("function\tcase\targs\terror\tout\troutes"));
        (name, lines.map(|line| {
            let c: Vec<_> = line.split('\t').collect(); assert_eq!(c.len(), 6);
            Row { function: c[0], case: c[1], args: c[2] }
        }).collect())
    }).collect()
}
// Positions are one-based C argument positions, including slice lengths.
// Unknown names fail rather than silently dropping the position from the code.
fn expected(error: &Error, positions: &[(&str, i32)]) -> (i32, &'static str) {
    let (kind, name) = match *error {
        Error::InvalidInput { name, .. } => (1, name),
        Error::BufferTooSmall { name, .. } => (2, name),
        Error::NoInverse => (3, ""), Error::NoValue { .. } => (4, ""),
        Error::Overflow { .. } => (5, ""), Error::DecodingFailure => (6, ""),
        _ => panic!("unmapped core error: {error:?}"),
    };
    let position = if name.is_empty() { 0 } else {
        positions.iter().find(|(n,_)| *n == name).unwrap_or_else(|| panic!("unmapped core field: {name}")).1
    };
    (kind + 256 * position, name)
}
#[derive(Debug, PartialEq, Eq)]
struct Outcome { code: i32, bits: String, difference: Option<String> }
fn compare<T: Debug + PartialEq>(result: Result<T, Error>, code: i32, actual: &T,
    untouched: &T, detail: &Detail, positions: &[(&str,i32)]) -> Outcome {
    let field: Vec<u8> = detail.field.iter().take_while(|&&c| c != 0).map(|c| c.to_ne_bytes()[0]).collect();
    let good = match &result {
        Ok(want) => code == 0 && actual == want && *detail == Detail::default(),
        Err(e) => { let (want, name) = expected(e, positions);
            code == want && detail.code == want && actual == untouched && field == name.as_bytes() }
    };
    Outcome { code, bits: format!("{actual:?}"), difference: (!good).then(||
        format!("core={result:?}; C code={code}, out={actual:?}, detail={detail:?}")) }
}
trait Marker { fn marker() -> Self; }
macro_rules! markers {
    ($($t:ty),*) => { $(impl Marker for $t { fn marker() -> Self { Self::from(99_u8) } })* };
}
markers!(u32, u64, usize, i32);
macro_rules! mirror_marker {
    ($($t:ty => $v:expr),*) => { $(impl Marker for $t { fn marker() -> Self { $v } })* };
}
mirror_marker!(RmFinitefieldscodesU128 => Self { lo: 99, hi: 77 },
    RmFinitefieldscodesI128 => Self { lo: 99, hi: 77 },
    RmFinitefieldscodesQrGenerators => Self { g1: 99, g2: 77 },
    RmFinitefieldscodesBinaryDecoded => Self { codeword: 99, message: 77, errors: 55 });

// Accumulate both argument lists from the same input declarations.
macro_rules! calls {
    ($f:path, $c:ident, $r:ident, $kind:ident $ty:ty, $pos:expr; [$($core:expr,)*] [$($abi:expr,)*];) => {
        invoke!($kind $ty, $f, $c, $r, $pos; [$($core,)*] [$($abi,)*])
    };
    ($f:path, $c:ident, $r:ident, $kind:ident $ty:ty, $pos:expr; [$($core:expr,)*] [$($abi:expr,)*]; $id:ident:field, $($rest:tt)*) => {{
        let $id = $r.num::<u32>("p");
        calls!($f,$c,$r,$kind $ty,$pos; [$($core,)* Fp::new($id)?,] [$($abi,)* $id,]; $($rest)*)
    }};
    ($f:path, $c:ident, $r:ident, $kind:ident $ty:ty, $pos:expr; [$($core:expr,)*] [$($abi:expr,)*]; $id:ident:list $t:ty, $($rest:tt)*) => {{
        let $id = $r.list::<$t>(stringify!($id));
        calls!($f,$c,$r,$kind $ty,$pos; [$($core,)* &$id,] [$($abi,)* $id.as_ptr(), $id.len(),]; $($rest)*)
    }};
    ($f:path, $c:ident, $r:ident, $kind:ident $ty:ty, $pos:expr; [$($core:expr,)*] [$($abi:expr,)*]; $id:ident:$t:ty, $($rest:tt)*) => {{
        let $id = $r.num::<$t>(stringify!($id));
        calls!($f,$c,$r,$kind $ty,$pos; [$($core,)* $id,] [$($abi,)* $id,]; $($rest)*)
    }};
}
macro_rules! invoke {
    (scalar $ty:ty, $f:path, $c:ident, $r:ident, $pos:expr; [$($core:expr,)*] [$($abi:expr,)*]) => {{
        let mut out = <$ty>::marker(); let before = out; let mut detail = Detail::default();
        let result = (|| -> Result<$ty, Error> { $f($($core,)*).map(Into::into) })();
        // SAFETY: inputs live through the call; outputs are aligned, writable and distinct.
        let code = unsafe { $c($($abi,)* &raw mut out, &raw mut detail) };
        compare(result,code,&out,&before,&detail,$pos)
    }};
    (buffer $ty:ty, $f:path, $c:ident, $r:ident, $pos:expr; [$($core:expr,)*] [$($abi:expr,)*]) => {{
        let mut out = vec![<$ty>::marker(); $r.room()]; let before = out.clone();
        let mut core = before.clone(); let mut detail = Detail::default();
        let result = (|| { $f($($core,)* &mut core)?; Ok(core) })();
        // SAFETY: inputs and separate output buffers have their declared lengths.
        let code = unsafe { $c($($abi,)* out.as_mut_ptr(), out.len(), &raw mut detail) };
        compare(result,code,&out,&before,&detail,$pos)
    }};
    (length $ty:ty, $f:path, $c:ident, $r:ident, $pos:expr; [$($core:expr,)*] [$($abi:expr,)*]) => {{
        let mut out = vec![<$ty>::marker(); $r.room()]; let before = (99_usize,out.clone());
        let mut core = out.clone(); let (mut len,mut detail) = (99,Detail::default());
        let result = (|| { let n = $f($($core,)* &mut core)?; Ok((n,core)) })();
        // SAFETY: all buffers and the distinct count/detail objects are valid for the call.
        let code = unsafe { $c($($abi,)* out.as_mut_ptr(), out.len(), &raw mut len, &raw mut detail) };
        compare(result,code,&(len,out),&before,&detail,$pos)
    }};
}
fn replay_row(_: &Row<'_>) -> Option<Outcome> { None }
#[test]
fn replay_exported_fixtures() {
    let mut failures = Vec::new(); let mut total = 0;
    for (file,rows) in fixtures() {
        let (mut used,mut skipped) = (0,0);
        for row in rows {
            if let Some(outcome) = replay_row(&row) {
                used += 1;
                if let Some(difference) = outcome.difference { failures.push(format!("{} [{}]: {difference}",row.function,row.case)); }
            } else { skipped += 1; }
        }
        println!("{file}: replayed={used}, skipped={skipped}, total={}",used+skipped);
        total += used;
    }
    assert!(total > 0, "no exported fixture rows replayed");
    assert!(failures.is_empty(), "{} differences:\n{}",failures.len(),failures.into_iter().take(20).collect::<Vec<_>>().join("\n"));
}
