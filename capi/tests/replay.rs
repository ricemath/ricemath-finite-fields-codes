//! Replay generated rows across the C boundary and compare concurrent calls with serial results.
#![cfg(test)]
use core::{fmt::Debug, str::FromStr};
use ricemath_finite_fields_codes::{self as math, Error, Factor, Fp};
use ricemath_finite_fields_codes_capi::*;
type Detail = RmFinitefieldscodesErrorDetail;
#[derive(Debug)]
struct Row<'a> {
    function: &'a str,
    case: &'a str,
    args: &'a str,
}
impl Row<'_> {
    fn arg(&self, key: &str) -> Option<&str> {
        self.args.split(';').find_map(|s| {
            let (k, v) = s.split_once('=')?;
            (k == key).then_some(v)
        })
    }
    fn num<T: FromStr>(&self, key: &str) -> T
    where
        T::Err: Debug,
    {
        self.arg(key).unwrap().parse().unwrap()
    }
    fn list<T: FromStr>(&self, key: &str) -> Vec<T>
    where
        T::Err: Debug,
    {
        self.arg(key)
            .unwrap()
            .strip_prefix('[')
            .unwrap()
            .strip_suffix(']')
            .unwrap()
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().unwrap())
            .collect()
    }
    fn room(&self) -> usize {
        self.arg("room").map_or(135, |s| s.parse().unwrap())
    }
}
fn fixtures() -> Vec<(&'static str, Vec<Row<'static>>)> {
    [
        ("values", include_str!("../../tests/fixtures/values.tsv")),
        (
            "ext_minpoly",
            include_str!("../../tests/data/ext_minpoly.tsv"),
        ),
        (
            "poly_counts",
            include_str!("../../tests/data/poly_counts.tsv"),
        ),
        ("qr_codes", include_str!("../../tests/data/qr_codes.tsv")),
        ("rm1_ml", include_str!("../../tests/data/rm1_ml.tsv")),
        (
            "rs_erasures",
            include_str!("../../tests/data/rs_erasures.tsv"),
        ),
    ]
    .into_iter()
    .map(|(name, text)| {
        let mut lines = text.lines().filter(|s| !s.starts_with('#'));
        assert_eq!(
            lines.next(),
            Some("function\tcase\targs\terror\tout\troutes")
        );
        (
            name,
            lines
                .map(|line| {
                    let c: Vec<_> = line.split('\t').collect();
                    assert_eq!(c.len(), 6);
                    Row {
                        function: c[0],
                        case: c[1],
                        args: c[2],
                    }
                })
                .collect(),
        )
    })
    .collect()
}
// One-based C positions include slice lengths; unknown names fail instead of losing the position.
fn expected(error: &Error, positions: &[(&str, i32)]) -> (i32, &'static str) {
    let (kind, name) = match *error {
        Error::InvalidInput { name, .. } => (1, name),
        Error::BufferTooSmall { name, .. } => (2, name),
        Error::NoInverse => (3, ""),
        Error::NoValue { .. } => (4, ""),
        Error::Overflow { .. } => (5, ""),
        Error::DecodingFailure => (6, ""),
        _ => panic!("unmapped core error: {error:?}"),
    };
    let position = if name.is_empty() {
        0
    } else {
        positions
            .iter()
            .find(|(n, _)| *n == name)
            .unwrap_or_else(|| panic!("unmapped core field: {name}"))
            .1
    };
    (kind + 256 * position, name)
}
#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    code: i32,
    bits: String,
    difference: Option<String>,
}
fn compare<T: Debug + PartialEq>(
    result: &Result<T, Error>,
    code: i32,
    actual: &T,
    untouched: &T,
    detail: &Detail,
    positions: &[(&str, i32)],
) -> Outcome {
    let field: Vec<u8> = detail
        .field
        .iter()
        .take_while(|&&c| c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    let good = match result {
        Ok(want) => code == 0 && actual == want && *detail == Detail::default(),
        Err(e) => {
            let (want, name) = expected(e, positions);
            code == want && detail.code == want && actual == untouched && field == name.as_bytes()
        }
    };
    Outcome {
        code,
        bits: format!("{actual:?}"),
        difference: (!good)
            .then(|| format!("core={result:?}; C code={code}, out={actual:?}, detail={detail:?}")),
    }
}
trait Marker {
    fn marker() -> Self;
}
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
// Independent field conversions: do not reuse the C wrapper's From implementations.
trait Mirror<T> {
    fn mirror(self) -> T;
}
macro_rules! mirrors {
    ($($from:ty => $to:ty, |$v:ident| $value:expr;)*) => { $(impl Mirror<$to> for $from { fn mirror(self) -> $to { let $v = self; $value } })* };
}
mirrors! {
    u32 => u32, |v| v; u64 => u64, |v| v;
    bool => u32, |v| u32::from(v); bool => i32, |v| i32::from(v);
    u128 => RmFinitefieldscodesU128, |v| { let b = v.to_le_bytes(); RmFinitefieldscodesU128 { lo: u64::from_le_bytes(b[..8].try_into().unwrap()), hi: u64::from_le_bytes(b[8..].try_into().unwrap()) } };
    i128 => RmFinitefieldscodesI128, |v| { let b = v.to_le_bytes(); RmFinitefieldscodesI128 { lo: u64::from_le_bytes(b[..8].try_into().unwrap()), hi: i64::from_le_bytes(b[8..].try_into().unwrap()) } };
    math::BinaryDecoded => RmFinitefieldscodesBinaryDecoded, |v| RmFinitefieldscodesBinaryDecoded { codeword: v.codeword, message: v.message, errors: v.errors };
    (u64,u64) => RmFinitefieldscodesQrGenerators, |v| RmFinitefieldscodesQrGenerators { g1: v.0, g2: v.1 };
    Factor => RmFinitefieldscodesFactor, |v| RmFinitefieldscodesFactor { multiplicity: v.multiplicity, len: v.len, coeffs: v.coeffs };
}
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
macro_rules! dirty_detail {
    () => {
        Detail {
            code: 99,
            set: 99,
            field: [1; 32],
            reason: [1; 128],
            ..Default::default()
        }
    };
}
macro_rules! invoke {
    (prime $ty:ty, $f:path, $c:ident, $r:ident, $pos:expr; [$($core:expr,)*] [$($abi:expr,)*]) => {{
        let mut out = 99_u32; let mut detail = dirty_detail!();
        let result = Ok(u32::from($f($($core,)*)));
        // SAFETY: outputs are aligned, writable and distinct; inputs are scalar values.
        let code = unsafe { $c($($abi,)* &raw mut out, &raw mut detail) };
        compare(&result,code,&out,&99,&detail,$pos)
    }};
    (degree $ty:ty, $f:path, $c:ident, $r:ident, $pos:expr; [$($core:expr,)*] [$($abi:expr,)*]) => {{
        let (mut out,mut found,mut detail) = (99_usize,99_i32,dirty_detail!());
        let want = $f($($core,)*);
        let result = Ok((want.unwrap_or(0),i32::from(want.is_some())));
        // SAFETY: slice inputs and distinct output objects live through the call.
        let code = unsafe { $c($($abi,)* &raw mut out, &raw mut found, &raw mut detail) };
        compare(&result,code,&(out,found),&(99,99),&detail,$pos)
    }};
    (factors $ty:ty, $f:path, $c:ident, $r:ident, $pos:expr; [$($core:expr,)*] [$($abi:expr,)*]) => {{
        let marker = Factor { multiplicity: 99, len: 1, coeffs: [99;65] };
        let mut core = vec![marker; $r.room()];
        let mut out: Vec<RmFinitefieldscodesFactor> = core.iter().copied().map(Mirror::mirror).collect();
        let before = (99_usize,out.clone()); let (mut len,mut detail) = (99,dirty_detail!());
        let run = || { let n = $f($($core,)* &mut core)?;
            Ok((n,core.into_iter().map(Mirror::mirror).collect())) }; let result = run();
        // SAFETY: buffers have their declared lengths; count and detail are separate objects.
        let code = unsafe { $c($($abi,)* out.as_mut_ptr(),out.len(),&raw mut len,&raw mut detail) };
        compare(&result,code,&(len,out),&before,&detail,$pos)
    }};
    (division $ty:ty, $f:path, $c:ident, $r:ident, $pos:expr; [$($core:expr,)*] [$($abi:expr,)*]) => {{
        let (mut q,mut rem) = (vec![99_u32;$r.room()],vec![99_u32;$r.room()]);
        let (mut cq,mut cr) = (q.clone(),rem.clone());
        let before = ((99_usize,99_usize),q.clone(),rem.clone());
        let (mut qn,mut rn,mut detail) = (99,99,dirty_detail!());
        let run = || { let lengths = $f($($core,)* &mut cq,&mut cr)?; Ok((lengths,cq,cr)) }; let result = run();
        // SAFETY: all four inputs/outputs are separate valid buffers; lengths and detail are writable.
        let code = unsafe { $c($($abi,)* q.as_mut_ptr(),q.len(),&raw mut qn,rem.as_mut_ptr(),rem.len(),&raw mut rn,&raw mut detail) };
        compare(&result,code,&((qn,rn),q,rem),&before,&detail,$pos)
    }};
    (scalar $ty:ty, $f:path, $c:ident, $r:ident, $pos:expr; [$($core:expr,)*] [$($abi:expr,)*]) => {{
        let mut out = <$ty>::marker(); let before = out; let mut detail = dirty_detail!();
        let run = || -> Result<$ty, Error> { $f($($core,)*).map(Mirror::mirror) }; let result = run();
        // SAFETY: inputs live through the call; outputs are aligned, writable and distinct.
        let code = unsafe { $c($($abi,)* &raw mut out, &raw mut detail) };
        compare(&result,code,&out,&before,&detail,$pos)
    }};
    (buffer $ty:ty, $f:path, $c:ident, $r:ident, $pos:expr; [$($core:expr,)*] [$($abi:expr,)*]) => {{
        let mut out = vec![<$ty>::marker(); $r.room()]; let before = out.clone();
        let mut core = before.clone(); let mut detail = dirty_detail!();
        let run = || { $f($($core,)* &mut core)?; Ok(core) }; let result = run();
        // SAFETY: inputs and separate output buffers have their declared lengths.
        let code = unsafe { $c($($abi,)* out.as_mut_ptr(), out.len(), &raw mut detail) };
        compare(&result,code,&out,&before,&detail,$pos)
    }};
    (length $ty:ty, $f:path, $c:ident, $r:ident, $pos:expr; [$($core:expr,)*] [$($abi:expr,)*]) => {{
        let mut out = vec![<$ty>::marker(); $r.room()]; let before = (99_usize,out.clone());
        let mut core = out.clone(); let (mut len,mut detail) = (99,dirty_detail!());
        let run = || { let n = $f($($core,)* &mut core)?; Ok((n,core)) }; let result = run();
        // SAFETY: all buffers and the distinct count/detail objects are valid for the call.
        let code = unsafe { $c($($abi,)* out.as_mut_ptr(), out.len(), &raw mut len, &raw mut detail) };
        compare(&result,code,&(len,out),&before,&detail,$pos)
    }};
}
#[test]
fn replay_exported_fixtures() {
    let mut failures = Vec::new();
    let mut total = 0;
    for (file, rows) in fixtures() {
        let (mut used, mut skipped) = (0, 0);
        for row in rows {
            if let Some(outcome) = replay_row(&row) {
                used += 1;
                if let Some(difference) = outcome.difference {
                    failures.push(format!("{} [{}]: {difference}", row.function, row.case));
                }
            } else {
                skipped += 1;
            }
        }
        println!(
            "{file}: replayed={used}, skipped={skipped}, total={}",
            used + skipped
        );
        total += used;
    }
    assert!(total > 0, "no exported fixture rows replayed");
    assert!(
        failures.is_empty(),
        "{} differences:\n{}",
        failures.len(),
        failures.into_iter().take(20).collect::<Vec<_>>().join("\n")
    );
}
// The sole binding table: fixture name, core path, C symbol, output shape, inputs and error positions.
macro_rules! functions {
    ($(($module:ident::$f:ident, $c:ident, $kind:ident $ty:ty, [$($args:tt)*], $pos:expr);)*) => {
        fn replay_row(row: &Row<'_>) -> Option<Outcome> {
            match row.function {
                $(concat!(stringify!($module),"::",stringify!($f)) => Some(calls!(math::$module::$f,$c,row,$kind $ty,$pos; [] []; $($args)*)),)*
                _ => None,
            }
        }
    };
}
functions! {
    (field::is_prime, rm_finitefieldscodes_is_prime, prime u32, [n:u32,], &[]);
    (poly::degree, rm_finitefieldscodes_poly_degree, degree usize, [a:list u32,], &[]);
    (poly::add, rm_finitefieldscodes_poly_add, length u32, [p:field,a:list u32,b:list u32,], &[("p",1),("a",2),("b",4),("out",6)]);
    (poly::sub, rm_finitefieldscodes_poly_sub, length u32, [p:field,a:list u32,b:list u32,], &[("p",1),("a",2),("b",4),("out",6)]);
    (poly::mul, rm_finitefieldscodes_poly_mul, length u32, [p:field,a:list u32,b:list u32,], &[("p",1),("a",2),("b",4),("out",6)]);
    (poly::rem, rm_finitefieldscodes_poly_rem, length u32, [p:field,a:list u32,b:list u32,], &[("p",1),("a",2),("b",4),("out",6)]);
    (poly::gcd, rm_finitefieldscodes_poly_gcd, length u32, [p:field,a:list u32,b:list u32,], &[("p",1),("a",2),("b",4),("out",6)]);
    (poly::monic, rm_finitefieldscodes_poly_monic, length u32, [p:field,a:list u32,], &[("p",1),("a",2),("out",4)]);
    (poly::derivative, rm_finitefieldscodes_poly_derivative, length u32, [p:field,a:list u32,], &[("p",1),("a",2),("out",4)]);
    (poly::scale, rm_finitefieldscodes_poly_scale, length u32, [p:field,a:list u32,c:u32,], &[("p",1),("a",2),("c",4),("out",5)]);
    (poly::eval, rm_finitefieldscodes_poly_eval, scalar u32, [p:field,a:list u32,x:u32,], &[("p",1),("a",2),("x",4)]);
    (poly::div_rem, rm_finitefieldscodes_poly_div_rem, division u32, [p:field,a:list u32,b:list u32,], &[("p",1),("a",2),("b",4),("q",6),("r",9)]);
    (poly::mul_mod, rm_finitefieldscodes_poly_mul_mod, length u32, [p:field,a:list u32,b:list u32,m:list u32,], &[("p",1),("a",2),("b",4),("m",6),("out",8)]);
    (poly::pow_mod, rm_finitefieldscodes_poly_pow_mod, length u32, [p:field,a:list u32,e:u64,m:list u32,], &[("p",1),("a",2),("e",4),("m",5),("out",7)]);
    (irreducible::is_irreducible, rm_finitefieldscodes_is_irreducible, scalar i32, [p:field,f:list u32,], &[("p",1),("f",2)]);
    (irreducible::is_primitive, rm_finitefieldscodes_is_primitive, scalar i32, [p:field,f:list u32,], &[("p",1),("f",2)]);
    (irreducible::order_of_x, rm_finitefieldscodes_order_of_x, scalar u64, [p:field,f:list u32,], &[("p",1),("f",2)]);
    (irreducible::first_irreducible, rm_finitefieldscodes_first_irreducible, length u32, [p:field,m:usize,], &[("p",1),("m",2),("out",3)]);
    (irreducible::first_primitive, rm_finitefieldscodes_first_primitive, length u32, [p:field,m:usize,], &[("p",1),("m",2),("out",3)]);
    (irreducible::count_irreducible, rm_finitefieldscodes_count_irreducible, scalar RmFinitefieldscodesU128, [p:field,m:usize,], &[("p",1),("m",2)]);
    (irreducible::count_primitive, rm_finitefieldscodes_count_primitive, scalar u64, [p:field,m:usize,], &[("p",1),("m",2)]);
    (sqfree::squarefree_factorization, rm_finitefieldscodes_squarefree_factorization, factors u32, [p:field,f:list u32,], &[("p",1),("f",2),("out",4)]);
    (sqfree::distinct_degree_factorization, rm_finitefieldscodes_distinct_degree_factorization, factors u32, [p:field,f:list u32,], &[("p",1),("f",2),("out",4)]);
    (factor::equal_degree_factorization, rm_finitefieldscodes_equal_degree_factorization, factors u32, [p:field,f:list u32,d:usize,], &[("p",1),("f",2),("d",4),("out",5)]);
    (factor::factor, rm_finitefieldscodes_factor, factors u32, [p:field,f:list u32,], &[("p",1),("f",2),("out",4)]);
    (hamming::hamming_encode, rm_finitefieldscodes_hamming_encode, scalar u64, [r:u32,message:u64,], &[("r",1),("message",2)]);
    (hamming::hamming_syndrome, rm_finitefieldscodes_hamming_syndrome, scalar u32, [r:u32,word:u64,], &[("r",1),("word",2)]);
    (hamming::hamming_decode, rm_finitefieldscodes_hamming_decode, scalar RmFinitefieldscodesBinaryDecoded, [r:u32,word:u64,], &[("r",1),("word",2)]);
    (hamming::extended_hamming_encode, rm_finitefieldscodes_extended_hamming_encode, scalar u64, [r:u32,message:u64,], &[("r",1),("message",2)]);
    (hamming::extended_hamming_decode, rm_finitefieldscodes_extended_hamming_decode, scalar RmFinitefieldscodesBinaryDecoded, [r:u32,word:u64,], &[("r",1),("word",2)]);
    (reed_muller::rm_dimension, rm_finitefieldscodes_rm_dimension, scalar u32, [r:u32,m:u32,], &[("r",1),("m",2)]);
    (reed_muller::rm_generator, rm_finitefieldscodes_rm_generator, length u64, [r:u32,m:u32,], &[("r",1),("m",2),("rows",3)]);
    (reed_muller::rm_encode, rm_finitefieldscodes_rm_encode, scalar u64, [r:u32,m:u32,message:u64,], &[("r",1),("m",2),("message",3)]);
    (reed_muller::rm_decode, rm_finitefieldscodes_rm_decode, scalar RmFinitefieldscodesBinaryDecoded, [r:u32,m:u32,word:u64,], &[("r",1),("m",2),("word",3)]);
    (reed_muller::rm1_decode_ml, rm_finitefieldscodes_rm1_decode_ml, scalar RmFinitefieldscodesBinaryDecoded, [m:u32,word:u64,], &[("m",1),("word",2)]);
    (reed_muller::rm1_decode_soft, rm_finitefieldscodes_rm1_decode_soft, scalar RmFinitefieldscodesBinaryDecoded, [m:u32,soft:list i32,], &[("m",1),("soft",2)]);
    (weights::weight_distribution, rm_finitefieldscodes_weight_distribution, buffer u64, [p:field,n:usize,k:usize,generator:list u32,], &[("p",1),("n",2),("k",3),("generator",4),("out",6)]);
    (weights::krawtchouk, rm_finitefieldscodes_krawtchouk, scalar RmFinitefieldscodesI128, [q:u32,n:u32,j:u32,x:u32,], &[("q",1),("n",2),("j",3),("x",4)]);
    (weights::macwilliams, rm_finitefieldscodes_macwilliams, buffer u64, [q:u32,n:usize,k:u32,a:list u64,], &[("q",1),("n",2),("k",3),("a",4),("out",6)]);
    (bounds::sphere_volume, rm_finitefieldscodes_sphere_volume, scalar RmFinitefieldscodesU128, [q:u32,n:u32,r:u32,], &[("q",1),("n",2),("r",3)]);
    (bounds::singleton_bound, rm_finitefieldscodes_singleton_bound, scalar RmFinitefieldscodesU128, [q:u32,n:u32,d:u32,], &[("q",1),("n",2),("d",3)]);
    (bounds::hamming_bound, rm_finitefieldscodes_hamming_bound, scalar RmFinitefieldscodesU128, [q:u32,n:u32,d:u32,], &[("q",1),("n",2),("d",3)]);
    (bounds::gilbert_varshamov_bound, rm_finitefieldscodes_gilbert_varshamov_bound, scalar RmFinitefieldscodesU128, [q:u32,n:u32,d:u32,], &[("q",1),("n",2),("d",3)]);
    (bounds::plotkin_bound, rm_finitefieldscodes_plotkin_bound, scalar RmFinitefieldscodesU128, [n:u32,d:u32,], &[("n",1),("d",2)]);
    (bounds::griesmer_length, rm_finitefieldscodes_griesmer_length, scalar u64, [q:u32,k:u32,d:u64,], &[("q",1),("k",2),("d",3)]);
    (reed_solomon::rs_generator, rm_finitefieldscodes_rs_generator, length u32, [p:field,n:usize,k:usize,alpha:u32,], &[("p",1),("n",2),("k",3),("alpha",4),("out",5)]);
    (reed_solomon::rs_encode, rm_finitefieldscodes_rs_encode, buffer u32, [p:field,n:usize,k:usize,alpha:u32,message:list u32,], &[("p",1),("n",2),("k",3),("alpha",4),("message",5),("out",7)]);
    (reed_solomon::rs_syndromes, rm_finitefieldscodes_rs_syndromes, buffer u32, [p:field,n:usize,k:usize,alpha:u32,word:list u32,], &[("p",1),("n",2),("k",3),("alpha",4),("word",5),("out",7)]);
    (rs_decode::rs_decode, rm_finitefieldscodes_rs_decode, length u32, [p:field,n:usize,k:usize,alpha:u32,word:list u32,], &[("p",1),("n",2),("k",3),("alpha",4),("word",5),("out",7)]);
    (rs_decode::rs_decode_erasures, rm_finitefieldscodes_rs_decode_erasures, length u32, [p:field,n:usize,k:usize,alpha:u32,word:list u32,erasures:list usize,], &[("p",1),("n",2),("k",3),("alpha",4),("word",5),("erasures",7),("out",9)]);
    (bch::bch_generator, rm_finitefieldscodes_bch_generator, scalar u64, [m:u32,prim:u32,t:u32,], &[("m",1),("prim",2),("t",3)]);
    (bch::bch_dimension, rm_finitefieldscodes_bch_dimension, scalar u32, [m:u32,prim:u32,t:u32,], &[("m",1),("prim",2),("t",3)]);
    (bch::bch_encode, rm_finitefieldscodes_bch_encode, scalar u64, [m:u32,prim:u32,t:u32,message:u64,], &[("m",1),("prim",2),("t",3),("message",4)]);
    (bch::bch_syndromes, rm_finitefieldscodes_bch_syndromes, buffer u32, [m:u32,prim:u32,t:u32,word:u64,], &[("m",1),("prim",2),("t",3),("word",4),("out",5)]);
    (bch::qr_generators, rm_finitefieldscodes_qr_generators, scalar RmFinitefieldscodesQrGenerators, [n:u32,], &[("n",1)]);
    (bch::cyclic_encode, rm_finitefieldscodes_cyclic_encode, scalar u64, [n:u32,g:u64,message:u64,], &[("n",1),("g",2),("message",3)]);
    (bch_decode::bch_decode, rm_finitefieldscodes_bch_decode, scalar RmFinitefieldscodesBinaryDecoded, [m:u32,prim:u32,t:u32,word:u64,], &[("m",1),("prim",2),("t",3),("word",4)]);
}
#[test]
fn threads_match_serial() {
    let functions = [
        "poly::add",
        "hamming::extended_hamming_decode",
        "weights::krawtchouk",
        "rs_decode::rs_decode_erasures",
    ];
    let rows: Vec<_> = fixtures()
        .into_iter()
        .flat_map(|(_, r)| r)
        .filter(|r| functions.contains(&r.function))
        .collect();
    for function in functions {
        assert!(rows.iter().any(|r| r.function == function));
    }
    let serial: Vec<_> = rows.iter().map(|r| replay_row(r).unwrap()).collect();
    assert!(serial.iter().all(|o| o.difference.is_none()));
    std::thread::scope(|scope| {
        for start in 0..4 {
            let (rows, serial) = (&rows, &serial);
            scope.spawn(move || {
                for repeat in 0..3 {
                    for offset in 0..rows.len() {
                        let i = (start + repeat + offset) % rows.len();
                        assert_eq!(
                            replay_row(&rows[i]).as_ref(),
                            Some(&serial[i]),
                            "{} [{}]",
                            rows[i].function,
                            rows[i].case
                        );
                    }
                }
            });
        }
    });
}
