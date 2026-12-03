//! WebAssembly module: a plain C ABI with one numbered call export; argument and result lists are `f64`.
use core::{cell::RefCell, ffi::CStr};
use ricemath_finite_fields_codes::{Error, Fp, bch, bch_decode, bounds, is_prime, poly};
use ricemath_finite_fields_codes_capi::{
    Fault as CFault, RmFinitefieldscodesErrorDetail as Detail, fault_of,
    rm_finitefieldscodes_error_kind_name, rm_finitefieldscodes_version,
};

/// Status of a call that the module itself refuses (wrong count, number or value).
pub const RM_FINITEFIELDSCODES_WASM_BAD_CALL: i32 = 100;
/// Largest argument list, in values.
const MAX_ARGS: usize = 16_777_216;
macro_rules! names { ($($n:literal),*) => {
    /    pub const FUNCTION_NAMES: [&CStr; 57] = [$($n),*];
}; }
names! { c"is_prime", c"rs_generator", c"rs_encode", c"rs_syndromes", c"rs_decode", c"rs_decode_erasures", c"squarefree_factorization", c"distinct_degree_factorization", c"equal_degree_factorization", c"factor", c"weight_distribution", c"krawtchouk", c"macwilliams", c"poly_degree", c"poly_add", c"poly_sub", c"poly_mul", c"poly_rem", c"poly_gcd", c"poly_monic", c"poly_derivative", c"poly_scale", c"poly_div_rem", c"poly_eval", c"poly_mul_mod", c"poly_pow_mod", c"bch_generator", c"bch_dimension", c"bch_encode", c"bch_syndromes", c"qr_generators", c"cyclic_encode", c"bch_decode", c"sphere_volume", c"singleton_bound", c"hamming_bound", c"gilbert_varshamov_bound", c"plotkin_bound", c"griesmer_length", c"hamming_encode", c"hamming_syndrome", c"hamming_decode", c"extended_hamming_encode", c"extended_hamming_decode", c"is_irreducible", c"order_of_x", c"is_primitive", c"first_irreducible", c"first_primitive", c"count_irreducible", c"count_primitive", c"rm_dimension", c"rm_generator", c"rm_encode", c"rm_decode", c"rm1_decode_ml", c"rm1_decode_soft" }
/// Why a call gave no result.
#[derive(Debug)]
pub enum Fault {
    /// The module refused the call: wrong count, unknown number or bad value.
    BadCall(&'static str),
    /// A core error, with the C library code and detail.
    Core(CFault),
}
const BAD: Fault = Fault::BadCall("argument is not a u32");
fn lift<T>(r: Result<T, Error>, names: &str) -> Result<T, Fault> {
    let params: Vec<Vec<&str>> = names
        .split_whitespace()
        .map(|n| {
            if n == "field" {
                vec!["field", "p"]
            } else {
                vec![n]
            }
        })
        .collect();
    r.map_err(|e| {
        Fault::Core(fault_of(
            &e,
            &params.iter().map(Vec::as_slice).collect::<Vec<_>>(),
        ))
    })
}
/// An `f64` that holds an exact integer in `0..2^32`.
fn to_u32(x: f64) -> Option<u32> {
    let b = x.to_bits();
    if b == 0 {
        return Some(0);
    }
    let e = u32::try_from((b >> 52) & 0x7ff).ok()?.checked_sub(1023)?;
    if b >> 63 != 0 || e > 31 {
        return None;
    }
    let shift = 52 - e;
    let m = (b & ((1 << 52) - 1)) | (1 << 52);
    if m & ((1_u64 << shift) - 1) != 0 {
        return None;
    }
    u32::try_from(m >> shift).ok()
}
fn put(out: &mut Vec<f64>, v: &[u32]) {
    out.extend(v.iter().map(|&x| f64::from(x)));
}
fn put_u128(out: &mut Vec<f64>, v: u128) {
    for half in [v >> 64, v & u128::from(u64::MAX)] {
        out.push(f64::from_bits(u64::try_from(half).unwrap_or(0)));
    }
}
struct Cur<'a>(&'a [f64]);
impl Cur<'_> {
    fn f(&mut self) -> Result<f64, Fault> {
        let (h, t) = self.0.split_first().ok_or(BAD)?;
        self.0 = t;
        Ok(*h)
    }
    fn u32(&mut self) -> Result<u32, Fault> {
        to_u32(self.f()?).ok_or(BAD)
    }
    fn u64(&mut self) -> Result<u64, Fault> {
        Ok(self.f()?.to_bits())
    }
    fn len(&mut self) -> Result<usize, Fault> {
        usize::try_from(self.u32()?).map_err(|_| BAD)
    }
    /// The next `n` values (or all the rest) as coefficients.
    fn poly(&mut self, n: Option<usize>) -> Result<Vec<u32>, Fault> {
        let n = n.unwrap_or(self.0.len());
        let (h, t) = self.0.split_at_checked(n).ok_or(BAD)?;
        self.0 = t;
        h.iter().map(|&x| to_u32(x).ok_or(BAD)).collect()
    }
    fn end(&self) -> Result<(), Fault> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(Fault::BadCall("too many values"))
        }
    }
}
// Each route declares its scalar readers, then its slices, then its core call.
macro_rules! encode {
    (number, $v:expr, $o:ident, $a:ident, $b:ident) => {
        $o.push(f64::from($v))
    };
    (word, $v:expr, $o:ident, $a:ident, $b:ident) => {
        $o.push(f64::from_bits($v))
    };
    (wide, $v:expr, $o:ident, $a:ident, $b:ident) => {
        put_u128($o, $v)
    };
    (poly, $v:expr, $o:ident, $a:ident, $b:ident) => {
        put($o, $a.get(..$v).unwrap_or_default())
    };
    (division, $v:expr, $o:ident, $a:ident, $b:ident) => {{
        let (qn, rn) = $v;
        $o.push(f64::from(u32::try_from(qn).unwrap_or(u32::MAX)));
        put($o, $a.get(..qn).unwrap_or_default());
        put($o, $b.get(..rn).unwrap_or_default());
    }};
    (degree, $v:expr, $o:ident, $a:ident, $b:ident) => {{
        let d = $v;
        $o.extend([
            f64::from(u32::try_from(d.unwrap_or(0)).unwrap_or(0)),
            f64::from(u32::from(d.is_some())),
        ]);
    }};
    (pair, $v:expr, $o:ident, $a:ident, $b:ident) => {{
        let (a, b) = $v;
        $o.extend([f64::from_bits(a), f64::from_bits(b)]);
    }};
    (decoded, $v:expr, $o:ident, $a:ident, $b:ident) => {{
        let d = $v;
        $o.extend([
            f64::from_bits(d.codeword),
            f64::from_bits(d.message),
            f64::from(d.errors),
        ]);
    }};
}
/// Call a function number, replacing `out` with its result slots.
///
/// # Errors
/// Returns [`Fault::BadCall`] for malformed calls, or [`Fault::Core`] for core errors.
pub fn call(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_ARGS {
        return Err(Fault::BadCall("too many values"));
    }
    let mut c = Cur(args);
    let (mut o, mut r) = ([0; 129], [0; 129]);
    macro_rules! routes {
        ($($id:literal: $names:literal; [$($arg:ident: $reader:ident($($p:expr),*)),*] => $kind:ident($expr:expr);)*) => {
            match function { $($id => {
                $(let $arg = c.$reader($($p),*)?;)*
                c.end()?;
                let value = lift($expr, $names)?;
                encode!($kind, value, out, o, r);
                Ok(())
            },)* _ => Err(Fault::BadCall("unknown function number")) }
        };
    }
    routes! {
        0: "n"; [n:u32()] => number(Ok(u32::from(is_prime(n))));
        13: "a a_len"; [a:poly(None)] => degree(Ok(poly::degree(&a)));
        14: "field a a_len b b_len out out_cap out_len"; [p:u32(), n:len(), a:poly(Some(n)), b:poly(None)] => poly(poly::add(lift(Fp::new(p), "field")?, &a, &b, &mut o));
        15: "field a a_len b b_len out out_cap out_len"; [p:u32(), n:len(), a:poly(Some(n)), b:poly(None)] => poly(poly::sub(lift(Fp::new(p), "field")?, &a, &b, &mut o));
        16: "field a a_len b b_len out out_cap out_len"; [p:u32(), n:len(), a:poly(Some(n)), b:poly(None)] => poly(poly::mul(lift(Fp::new(p), "field")?, &a, &b, &mut o));
        17: "field a a_len b b_len out out_cap out_len"; [p:u32(), n:len(), a:poly(Some(n)), b:poly(None)] => poly(poly::rem(lift(Fp::new(p), "field")?, &a, &b, &mut o));
        18: "field a a_len b b_len out out_cap out_len"; [p:u32(), n:len(), a:poly(Some(n)), b:poly(None)] => poly(poly::gcd(lift(Fp::new(p), "field")?, &a, &b, &mut o));
        19: "field a a_len out out_cap out_len"; [p:u32(), a:poly(None)] => poly(poly::monic(lift(Fp::new(p), "field")?, &a, &mut o));
        20: "field a a_len out out_cap out_len"; [p:u32(), a:poly(None)] => poly(poly::derivative(lift(Fp::new(p), "field")?, &a, &mut o));
        21: "field a a_len c out out_cap out_len"; [p:u32(), k:u32(), a:poly(None)] => poly(poly::scale(lift(Fp::new(p), "field")?, &a, k, &mut o));
        22: "field a a_len b b_len q q_cap q_len r r_cap r_len"; [p:u32(), n:len(), a:poly(Some(n)), b:poly(None)] => division(poly::div_rem(lift(Fp::new(p), "field")?, &a, &b, &mut o, &mut r));
        23: "field a a_len x out"; [p:u32(), x:u32(), a:poly(None)] => number(poly::eval(lift(Fp::new(p), "field")?, &a, x));
        24: "field a a_len b b_len m m_len out out_cap out_len"; [p:u32(), na:len(), nb:len(), a:poly(Some(na)), b:poly(Some(nb)), m:poly(None)] => poly(poly::mul_mod(lift(Fp::new(p), "field")?, &a, &b, &m, &mut o));
        25: "field a a_len e m m_len out out_cap out_len"; [p:u32(), n:len(), e:u64(), a:poly(Some(n)), m:poly(None)] => poly(poly::pow_mod(lift(Fp::new(p), "field")?, &a, e, &m, &mut o));
        26: "m prim t out"; [m:u32(), prim:u32(), t:u32()] => word(bch::bch_generator(m, prim, t));
        27: "m prim t out"; [m:u32(), prim:u32(), t:u32()] => number(bch::bch_dimension(m, prim, t));
        28: "m prim t message out"; [m:u32(), prim:u32(), t:u32(), msg:u64()] => word(bch::bch_encode(m, prim, t, msg));
        29: "m prim t word out out_cap"; [m:u32(), prim:u32(), t:u32(), word:u64()] => poly(bch::bch_syndromes(m, prim, t, word, &mut o).map(|()| usize::try_from(t).unwrap_or(0) * 2));
        30: "n out"; [n:u32()] => pair(bch::qr_generators(n));
        31: "n g message out"; [n:u32(), g:u64(), msg:u64()] => word(bch::cyclic_encode(n, g, msg));
        32: "m prim t word out"; [m:u32(), prim:u32(), t:u32(), word:u64()] => decoded(bch_decode(m, prim, t, word));
        33: "q n r out"; [q:u32(), n:u32(), r:u32()] => wide(bounds::sphere_volume(q, n, r));
        34: "q n d out"; [q:u32(), n:u32(), d:u32()] => wide(bounds::singleton_bound(q, n, d));
        35: "q n d out"; [q:u32(), n:u32(), d:u32()] => wide(bounds::hamming_bound(q, n, d));
        36: "q n d out"; [q:u32(), n:u32(), d:u32()] => wide(bounds::gilbert_varshamov_bound(q, n, d));
        37: "n d out"; [n:u32(), d:u32()] => wide(bounds::plotkin_bound(n, d));
        38: "q k d out"; [q:u32(), k:u32(), d:u64()] => word(bounds::griesmer_length(q, k, d));
    }
}
#[derive(Default)]
struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: Detail,
}
thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }
fn addr<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}
/// Make room for `count` argument values; returns the address of the list, or 0 above the limit.
#[unsafe(no_mangle)]
pub extern "C" fn rm_finitefieldscodes_wasm_args(count: u32) -> u32 {
    let Ok(n) = usize::try_from(count) else {
        return 0;
    };
    if n > MAX_ARGS {
        return 0;
    }
    STATE.with_borrow_mut(|s| {
        s.args.clear();
        s.args.resize(n, 0.0);
        addr(s.args.as_ptr())
    })
}
/// Call function number `function` on the argument list; returns the status (0, a C code or 100).
#[unsafe(no_mangle)]
pub extern "C" fn rm_finitefieldscodes_wasm_call(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        let r = call(function, &s.args, &mut s.result);
        s.detail = Detail::default();
        match r {
            Ok(()) => 0,
            Err(Fault::Core(f)) => {
                s.detail = f.detail();
                s.detail.code
            }
            Err(Fault::BadCall(_)) => {
                s.detail.code = RM_FINITEFIELDSCODES_WASM_BAD_CALL;
                RM_FINITEFIELDSCODES_WASM_BAD_CALL
            }
        }
    })
}
macro_rules! accessors {
    ($($doc:literal $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty $body:block)*) => { $(
        #[doc = $doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret $body
    )* };
}
accessors! {
    "Address of the result list of the last call." rm_finitefieldscodes_wasm_result_ptr() -> u32 { STATE.with_borrow(|s| addr(s.result.as_ptr())) }
    "Number of values in the result list of the last call." rm_finitefieldscodes_wasm_result_len() -> u32 { STATE.with_borrow(|s| u32::try_from(s.result.len()).unwrap_or(u32::MAX)) }
    "Address of the detail record of the last call (the layout of the C library detail struct)." rm_finitefieldscodes_wasm_error_ptr() -> u32 { STATE.with_borrow(|s| addr(core::ptr::from_ref(&s.detail))) }
    "Number of function numbers." rm_finitefieldscodes_wasm_function_count() -> u32 { u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0) }
    "Address of the null-terminated name of a function number, or 0." rm_finitefieldscodes_wasm_function_name(function: u32) -> u32 { let name = usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i));
    name.map_or(0, |n| addr(n.as_ptr())) }
    "Address of the null-terminated name of a status (`bad_call` for 100)." rm_finitefieldscodes_wasm_status_name(status: i32) -> u32 { if status == RM_FINITEFIELDSCODES_WASM_BAD_CALL {
        return addr(c"bad_call".as_ptr());
    }
    addr(rm_finitefieldscodes_error_kind_name(status)) }
    "Address of the null-terminated version text." rm_finitefieldscodes_wasm_version() -> u32 { addr(rm_finitefieldscodes_version()) }
}
#[cfg(test)]
mod tests {
    use super::*;

    type P2 = fn(Fp, &[u32], &[u32], &mut [u32]) -> Result<usize, Error>;
    type P1 = fn(Fp, &[u32], &mut [u32]) -> Result<usize, Error>;
    const A: [u32; 3] = [1, 0, 1];
    const B: [u32; 2] = [1, 1];
    fn fl(parts: &[&[u32]]) -> Vec<f64> {
        parts
            .iter()
            .flat_map(|p| p.iter().map(|&x| f64::from(x)))
            .collect()
    }
    fn run(function: u32, args: &[f64]) -> (i32, Vec<f64>) {
        let mut out = Vec::new();
        let status = match call(function, args, &mut out) {
            Ok(()) => 0,
            Err(Fault::Core(f)) => f.detail().code,
            Err(Fault::BadCall(_)) => RM_FINITEFIELDSCODES_WASM_BAD_CALL,
        };
        (status, out)
    }
    fn tr(f: impl FnOnce(&mut [u32]) -> Result<usize, Error>) -> Vec<f64> {
        let mut o = [0_u32; 16];
        let k = f(&mut o).unwrap_or(0);
        o.iter().take(k).map(|&x| f64::from(x)).collect()
    }
    fn bits(x: u64) -> f64 {
        f64::from_bits(x)
    }
    fn hi_lo(v: Result<u128, Error>) -> Vec<f64> {
        let v = v.unwrap_or(0);
        vec![
            bits(u64::try_from(v >> 64).unwrap_or(0)),
            bits(u64::try_from(v & u128::from(u64::MAX)).unwrap_or(0)),
        ]
    }
    fn same(function: u32, args: &[f64], want: &[f64]) {
        let (status, got) = run(function, args);
        assert_eq!(status, 0, "function {function}");
        let g: Vec<u64> = got.iter().map(|x| x.to_bits()).collect();
        let w: Vec<u64> = want.iter().map(|x| x.to_bits()).collect();
        assert_eq!(g, w, "function {function}");
    }
    macro_rules! check {
        ($n:expr, $args:expr, $want:expr) => {
            same($n, $args, $want)
        };
    }
    #[test]
    fn poly_functions_give_core_bits() {
        let Ok(f) = Fp::new(5) else { return };
        let ab = fl(&[&[5, 3], &A, &B]);
        let calls: [(u32, P2); 5] = [
            (14, poly::add),
            (15, poly::sub),
            (16, poly::mul),
            (17, poly::rem),
            (18, poly::gcd),
        ];
        for (n, g) in calls {
            check!(n, &ab, &tr(|o| g(f, &A, &B, o)));
        }
        let calls: [(u32, P1); 2] = [(19, poly::monic), (20, poly::derivative)];
        for (n, g) in calls {
            check!(n, &fl(&[&[5], &A]), &tr(|o| g(f, &A, o)));
        }
        check!(21, &fl(&[&[5, 3], &A]), &tr(|o| poly::scale(f, &A, 3, o)));
        check!(13, &fl(&[&A]), &[2.0, 1.0]);
        check!(13, &[], &[0.0, 0.0]);
        let (mut q, mut r) = ([0_u32; 8], [0_u32; 8]);
        let (qn, rn) = poly::div_rem(f, &A, &B, &mut q, &mut r).unwrap_or((0, 0));
        let mut want = vec![f64::from(u32::try_from(qn).unwrap_or(0))];
        want.extend(q.iter().take(qn).map(|&x| f64::from(x)));
        want.extend(r.iter().take(rn).map(|&x| f64::from(x)));
        check!(22, &ab, &want);
        check!(
            23,
            &fl(&[&[5, 2], &A]),
            &[f64::from(poly::eval(f, &A, 2).unwrap_or(9))]
        );
        let m = [2_u32, 1, 1];
        check!(
            24,
            &fl(&[&[5, 3, 2], &A, &B, &m]),
            &tr(|o| poly::mul_mod(f, &A, &B, &m, o))
        );
        let mut args = fl(&[&[5, 2]]);
        args.push(bits(6));
        args.extend(fl(&[&B, &m]));
        check!(25, &args, &tr(|o| poly::pow_mod(f, &B, 6, &m, o)));
        check!(0, &[7.0], &[f64::from(u32::from(is_prime(7)))]);
    }
    #[test]
    fn bch_and_bound_functions_give_core_bits() {
        let p = fl(&[&[4, 19, 2]]);
        let with = |x: u64| [p.clone(), vec![bits(x)]].concat();
        check!(26, &p, &[bits(bch::bch_generator(4, 19, 2).unwrap_or(0))]);
        check!(
            27,
            &p,
            &[f64::from(bch::bch_dimension(4, 19, 2).unwrap_or(0))]
        );
        check!(
            28,
            &with(5),
            &[bits(bch::bch_encode(4, 19, 2, 5).unwrap_or(0))]
        );
        let mut s = [0_u32; 4];
        assert!(bch::bch_syndromes(4, 19, 2, 21, &mut s).is_ok());
        check!(29, &with(21), &fl(&[&s]));
        let (g1, g2) = bch::qr_generators(7).unwrap_or((0, 0));
        check!(30, &[7.0], &[bits(g1), bits(g2)]);
        check!(
            31,
            &[7.0, bits(g1), bits(3)],
            &[bits(bch::cyclic_encode(7, g1, 3).unwrap_or(0))]
        );
        let Ok(d) = bch_decode(4, 19, 2, 21) else {
            return;
        };
        check!(
            32,
            &with(21),
            &[bits(d.codeword), bits(d.message), f64::from(d.errors)]
        );
        let qnd = [2.0, 7.0, 3.0];
        check!(33, &qnd, &hi_lo(bounds::sphere_volume(2, 7, 3)));
        check!(34, &qnd, &hi_lo(bounds::singleton_bound(2, 7, 3)));
        check!(35, &qnd, &hi_lo(bounds::hamming_bound(2, 7, 3)));
        check!(36, &qnd, &hi_lo(bounds::gilbert_varshamov_bound(2, 7, 3)));
        check!(37, &[7.0, 4.0], &hi_lo(bounds::plotkin_bound(7, 4)));
        check!(
            38,
            &[2.0, 4.0, bits(3)],
            &[bits(bounds::griesmer_length(2, 4, 3).unwrap_or(0))]
        );
    }
    #[test]
    fn core_errors_give_the_c_code_and_field() {
        let field_of = |function: u32, args: &[f64]| {
            let mut out = Vec::new();
            let Err(Fault::Core(f)) = call(function, args, &mut out) else {
                return (0, String::new());
            };
            let d = f.detail();
            let name: Vec<u8> = d
                .field
                .iter()
                .take_while(|&&c| c != 0)
                .map(|&c| c.to_ne_bytes()[0])
                .collect();
            (d.code, String::from_utf8(name).unwrap_or_default())
        };
        assert_eq!(
            field_of(14, &fl(&[&[4, 1], &[1], &[1]])),
            (257, "p".to_string())
        );
        let (code, name) = field_of(27, &fl(&[&[4, 19, 100]]));
        assert_eq!((code & 255, name.is_empty()), (1, false));
        let (code, name) = field_of(33, &fl(&[&[1, 7, 3]]));
        assert_eq!((code & 255, name.is_empty()), (1, false));
    }
    #[test]
    fn wrong_calls_give_100_and_an_empty_result() {
        for (function, args) in [
            (14, vec![5.0]),
            (0, vec![]),
            (0, vec![7.0, 1.0]),
            (999, vec![]),
            (6, vec![]),
            (13, vec![1.5]),
            (0, vec![-1.0]),
        ] {
            let mut out = vec![1.0];
            assert!(
                matches!(call(function, &args, &mut out), Err(Fault::BadCall(_))),
                "{function}"
            );
            assert_eq!(out, []);
        }
        assert_eq!(rm_finitefieldscodes_wasm_args(16_777_217), 0);
    }
    #[test]
    fn exports_run_the_same_call() {
        // A native address may not fit in u32; only the list size matters here.
        let _ = rm_finitefieldscodes_wasm_args(1);
        STATE.with_borrow_mut(|s| s.args = vec![7.0]);
        assert_eq!(rm_finitefieldscodes_wasm_call(0), 0);
        assert_eq!(rm_finitefieldscodes_wasm_result_len(), 1);
        assert_eq!(
            rm_finitefieldscodes_wasm_call(999),
            RM_FINITEFIELDSCODES_WASM_BAD_CALL
        );
        assert_eq!(rm_finitefieldscodes_wasm_result_len(), 0);
        assert_eq!(rm_finitefieldscodes_wasm_function_count(), 57);
    }
    #[test]
    fn function_names_follow_the_c_export_lines() {
        let src = include_str!("../../capi/src/lib.rs");
        let mut last = 0;
        for name in FUNCTION_NAMES {
            let key = format!("rm_finitefieldscodes_{},", name.to_str().unwrap_or("?"));
            let at = src.find(&key);
            assert!(at.is_some_and(|i| i >= last), "{key}");
            last = at.unwrap_or(0);
        }
        let exports = src.matches("export!(\"").count()
            + src.matches("poly1!(\n").count()
            + src.matches("poly2!(\n").count()
            + src.matches("bound3!(\n").count();
        assert_eq!(exports, FUNCTION_NAMES.len());
    }
}
