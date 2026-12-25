//! WebAssembly module: a plain C ABI with one numbered call export; argument and result lists are `f64`.
use core::{cell::RefCell, ffi::CStr};
use ricemath_finite_fields_codes::{
    Error, Factor, Fp, bch, bch_decode, bounds, factor, hamming, irreducible, is_prime, ntt, poly,
    reed_muller, reed_solomon, rs_decode, rs_gf2m, sqfree, weights,
};
use ricemath_finite_fields_codes_capi::{
    Fault as CFault, RmFinitefieldscodesErrorDetail as Detail, fault_of,
    rm_finitefieldscodes_error_kind_name, rm_finitefieldscodes_version,
};
/// Status of a call that the module itself refuses (wrong count, number or value).
pub const RM_FINITEFIELDSCODES_WASM_BAD_CALL: i32 = 100;
const MAX_ARGS: usize = 16_777_216;
macro_rules! names { ($($n:literal),*) => {
    /// Function names indexed by call number.
    pub const FUNCTION_NAMES: [&CStr; 75] = [$($n),*];
}; }
names! {
    c"is_prime", c"rs_generator", c"rs_encode", c"rs_syndromes", c"rs_decode",
    c"rs_decode_erasures", c"squarefree_factorization", c"distinct_degree_factorization", c"equal_degree_factorization", c"factor",
    c"weight_distribution", c"krawtchouk", c"macwilliams", c"poly_degree", c"poly_add",
    c"poly_sub", c"poly_mul", c"poly_rem", c"poly_gcd", c"poly_monic",
    c"poly_derivative", c"poly_scale", c"poly_div_rem", c"poly_eval", c"poly_mul_mod",
    c"poly_pow_mod", c"bch_generator", c"bch_dimension", c"bch_encode", c"bch_syndromes",
    c"qr_generators", c"cyclic_encode", c"bch_decode", c"sphere_volume", c"singleton_bound",
    c"hamming_bound", c"gilbert_varshamov_bound", c"plotkin_bound", c"griesmer_length", c"hamming_encode",
    c"hamming_syndrome", c"hamming_decode", c"extended_hamming_encode", c"extended_hamming_decode", c"is_irreducible",
    c"order_of_x", c"is_primitive", c"first_irreducible", c"first_primitive", c"count_irreducible",
    c"count_primitive", c"rm_dimension", c"rm_generator", c"rm_encode", c"rm_decode",
    c"rm1_decode_ml", c"rm1_decode_soft", c"ntt", c"intt", c"convolve_mod", c"ntt_root", c"convolve_cyclic_mod",
    c"gf2m_add", c"gf2m_mul", c"gf2m_pow", c"gf2m_inv", c"gf2m_fill_tables",
    c"gf2m_mul_tables", c"rs2m_generator", c"rs2m_encode", c"rs2m_syndromes", c"rs2m_decode",
    c"rs2m_encode_bytes", c"rs2m_syndromes_bytes", c"rs2m_decode_bytes"
}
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
    r.map_err(|e| {
        let params: Vec<Vec<&str>> = names
            .split_whitespace()
            .map(|n| n.split(',').collect())
            .collect();
        let refs: Vec<&[&str]> = params.iter().map(Vec::as_slice).collect();
        Fault::Core(fault_of(&e, &refs))
    })
}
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
struct Cur<'a>(core::slice::Iter<'a, f64>);
impl Cur<'_> {
    fn u32(&mut self) -> Result<u32, Fault> {
        to_u32(self.0.next().copied().ok_or(BAD)?).ok_or(BAD)
    }
    fn u64(&mut self) -> Result<u64, Fault> {
        Ok(self.0.next().ok_or(BAD)?.to_bits())
    }
    fn u16(&mut self) -> Result<u16, Fault> {
        u16::try_from(self.u32()?).map_err(|_| BAD)
    }
    fn len(&mut self) -> Result<usize, Fault> {
        usize::try_from(self.u32()?).map_err(|_| BAD)
    }
    fn words(&mut self, n: Option<usize>) -> Result<Vec<u64>, Fault> {
        let tail = self.0.as_slice();
        let (h, t) = tail.split_at_checked(n.unwrap_or(tail.len())).ok_or(BAD)?;
        self.0 = t.iter();
        Ok(h.iter().map(|x| x.to_bits()).collect())
    }
    fn indices(&mut self) -> Result<Vec<usize>, Fault> {
        self.poly(None)?
            .into_iter()
            .map(|x| usize::try_from(x).map_err(|_| BAD))
            .collect()
    }
    fn soft(&mut self) -> Result<Vec<i32>, Fault> {
        self.0
            .by_ref()
            .map(|x| {
                let b = x.to_bits();
                let magnitude = to_u32(f64::from_bits(b & !(1_u64 << 63))).ok_or(BAD)?;
                let v = i64::from(magnitude);
                i32::try_from(if b >> 63 == 0 { v } else { -v }).map_err(|_| BAD)
            })
            .collect()
    }
    fn sym(&mut self) -> Result<u16, Fault> {
        u16::try_from(self.u32()?).map_err(|_| BAD)
    }
    fn syms(&mut self, n: Option<usize>) -> Result<Vec<u16>, Fault> {
        self.poly(n)?
            .into_iter()
            .map(|x| u16::try_from(x).map_err(|_| BAD))
            .collect()
    }
    fn bytes(&mut self, n: Option<usize>) -> Result<Vec<u8>, Fault> {
        self.poly(n)?
            .into_iter()
            .map(|x| u8::try_from(x).map_err(|_| BAD))
            .collect()
    }
    fn poly(&mut self, n: Option<usize>) -> Result<Vec<u32>, Fault> {
        let tail = self.0.as_slice();
        let (h, t) = tail.split_at_checked(n.unwrap_or(tail.len())).ok_or(BAD)?;
        self.0 = t.iter();
        h.iter().map(|&x| to_u32(x).ok_or(BAD)).collect()
    }
}
// Copy `data` into `out` and transform it there; returns the length written.
fn transform_into(
    out: &mut [u32],
    data: &[u32],
    f: impl FnOnce(&mut [u32]) -> Result<(), Error>,
) -> Result<usize, Error> {
    let room = out.get_mut(..data.len()).ok_or(Error::BufferTooSmall {
        name: "out",
        needed: data.len(),
    })?;
    room.copy_from_slice(data);
    f(room)?;
    Ok(data.len())
}
// Symbols of GF(2^m) are 16 bits: a list value above 65535 is a bad call.
fn symbols(name: &'static str, v: &[u32]) -> Result<Vec<u16>, Error> {
    v.iter()
        .map(|&x| {
            u16::try_from(x).map_err(|_| Error::InvalidInput {
                name,
                reason: "symbol above 65535",
            })
        })
        .collect()
}
// The exponent table, then the logarithm table, of GF(2^m).
fn tables_result(m: usize, polynomial: u32) -> Result<Vec<f64>, Error> {
    let f = Gf2m::new(m, polynomial)?;
    let overflow = || Error::Overflow {
        reason: "table length does not fit",
    };
    let n = 1_usize
        .checked_shl(u32::try_from(m).map_err(|_| overflow())?)
        .ok_or_else(overflow)?;
    let (mut exp, mut log) = (vec![0_u16; n], vec![0_u16; n]);
    f.fill_tables(&mut exp, &mut log)?;
    Ok(exp
        .iter()
        .chain(log.iter())
        .map(|&x| f64::from(x))
        .collect())
}
fn word_result(f: impl FnOnce(&mut [u64]) -> Result<usize, Error>) -> Result<Vec<f64>, Error> {
    let mut out = [0; 65];
    let n = f(&mut out)?;
    Ok(out.iter().take(n).copied().map(f64::from_bits).collect())
}
fn factor_result(f: impl FnOnce(&mut [Factor]) -> Result<usize, Error>) -> Result<Vec<f64>, Error> {
    let mut out = vec![Factor::EMPTY; 64];
    let n = f(&mut out)?;
    let mut slots = Vec::new();
    for entry in out.iter().take(n) {
        slots.extend([
            f64::from(entry.multiplicity),
            f64::from(u32::try_from(entry.len).unwrap_or(0)),
        ]);
        put(&mut slots, entry.poly());
    }
    Ok(slots)
}
// GF(2^m) helpers: the module owns the buffers, so each call sizes them from the code parameters
// (capped at the largest word that a field of at most 2^16 symbols can have).
fn cap(n: usize) -> usize {
    n.min(1 << 16)
}
fn with_field<T>(
    m: usize,
    polynomial: u32,
    f: impl FnOnce(rs_gf2m::Gf2m) -> Result<T, Error>,
) -> Result<T, Error> {
    f(rs_gf2m::Gf2m::new(m, polynomial)?)
}
fn slots16(v: &[u16]) -> Vec<f64> {
    v.iter().map(|&x| f64::from(x)).collect()
}
fn slots8(v: &[u8]) -> Vec<f64> {
    v.iter().map(|&x| f64::from(x)).collect()
}
fn errors_then(errors: usize, word: Vec<f64>) -> Vec<f64> {
    let mut out = vec![f64::from(u32::try_from(errors).unwrap_or(0))];
    out.extend(word);
    out
}
// The result is the length of `exp` (`2^m - 1`), then `exp`, then `log` (`2^m` entries).
fn tables(f: rs_gf2m::Gf2m) -> Result<Vec<f64>, Error> {
    let mut exp = vec![0_u16; f.order()];
    let mut log = vec![0_u16; f.order() + 1];
    f.fill_tables(&mut exp, &mut log)?;
    let mut out = vec![f64::from(u32::try_from(exp.len()).unwrap_or(0))];
    out.extend(slots16(&exp));
    out.extend(slots16(&log));
    Ok(out)
}
trait Slots {
    fn emit(self, out: &mut Vec<f64>);
}
macro_rules! slots {
    ($($ty:ty => $v:ident: $slots:expr;)*) => { $(
        impl Slots for $ty { fn emit(self, out: &mut Vec<f64>) { let $v = self; out.extend($slots); } }
    )* };
}
slots! {
    bool => v: [f64::from(u32::from(v))];
    Vec<f64> => v: v;
    i128 => v: { let bits = u128::from_ne_bytes(v.to_ne_bytes()); [f64::from_bits(u64::try_from(bits >> 64).unwrap_or(0)), f64::from_bits(u64::try_from(bits & u128::from(u64::MAX)).unwrap_or(0))] };
    u32 => v: [f64::from(v)];
    u64 => v: [f64::from_bits(v)];
    u128 => v: [f64::from_bits(u64::try_from(v >> 64).unwrap_or(0)), f64::from_bits(u64::try_from(v & u128::from(u64::MAX)).unwrap_or(0))];
    Option<usize> => v: [f64::from(u32::try_from(v.unwrap_or(0)).unwrap_or(0)), f64::from(u32::from(v.is_some()))];
    (u64, u64) => v: [f64::from_bits(v.0), f64::from_bits(v.1)];
    ricemath_finite_fields_codes::BinaryDecoded => d: [f64::from_bits(d.codeword), f64::from_bits(d.message), f64::from(d.errors)];
}
// Polynomial lengths refer to the scratch buffers; scalar and record outputs use Slots.
macro_rules! encode {
    (poly, $v:expr, $o:ident, $a:ident, $b:ident) => {
        put($o, $a.get(..$v).unwrap_or_default())
    };
    (decoded, $v:expr, $o:ident, $a:ident, $b:ident) => {{
        let (errors, n) = $v;
        $o.push(f64::from(u32::try_from(errors).unwrap_or(0)));
        put($o, $a.get(..n).unwrap_or_default());
    }};
    (division, $v:expr, $o:ident, $a:ident, $b:ident) => {{
        let (qn, rn) = $v;
        $o.push(f64::from(u32::try_from(qn).unwrap_or(u32::MAX)));
        put($o, $a.get(..qn).unwrap_or_default());
        put($o, $b.get(..rn).unwrap_or_default());
    }};
    (scalar, $v:expr, $o:ident, $a:ident, $b:ident) => {
        $v.emit($o)
    };
}
macro_rules! routes {
    ($function:ident, $c:ident, $out:ident, $o:ident, $r:ident; $($id:literal: $names:literal; [$($arg:ident: $reader:ident($($p:expr),*)),*] => $kind:ident($expr:expr);)*) => {
        match $function { $($id => {
            $(let $arg = $c.$reader($($p),*)?;)*
            if !$c.0.as_slice().is_empty() { return Err(Fault::BadCall("too many values")); }
            let value = lift($expr, $names)?;
            encode!($kind, value, $out, $o, $r);
            Ok(())
        },)* _ => Err(Fault::BadCall("unknown function number")) }
    };
}
// The `rs_gf2m` functions (numbers 62 to 74); the results are slot lists, so no buffer is shared.
fn call_gf2m(function: u32, mut c: Cur<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (_o, _r): ([u32; 0], [u32; 0]) = ([], []);
    routes! { function, c, out, _o, _r;
        62: "m,polynomial a b out"; [m:len(), p:u32(), a:sym(), b:sym()] => scalar(with_field(m, p, |f| f.add(a, b).map(u32::from)));
        63: "m,polynomial a b out"; [m:len(), p:u32(), a:sym(), b:sym()] => scalar(with_field(m, p, |f| f.mul(a, b).map(u32::from)));
        64: "m,polynomial a e out"; [m:len(), p:u32(), a:sym(), e:u64()] => scalar(with_field(m, p, |f| f.pow(a, e).map(u32::from)));
        65: "m,polynomial a out"; [m:len(), p:u32(), a:sym()] => scalar(with_field(m, p, |f| f.inv(a).map(u32::from)));
        66: "m,polynomial exp log"; [m:len(), p:u32()] => scalar(with_field(m, p, tables));
        67: "m,polynomial a b exp,exp_len log,log_len out"; [m:len(), p:u32(), a:sym(), b:sym(), ne:len(), exp:syms(Some(ne)), log:syms(None)] => scalar(with_field(m, p, |f| f.mul_tables(&exp, &log, a, b).map(u32::from)));
        68: "m,polynomial parity first_root out out_cap out_len"; [m:len(), p:u32(), parity:len(), first_root:len()] => scalar(with_field(m, p, |f| {
            let mut g = vec![0_u16; cap(parity) + 1];
            let n = rs_gf2m::rs2m_generator(f, parity, first_root, &mut g)?;
            Ok(slots16(g.get(..n).unwrap_or_default()))
        }));
        69: "m,polynomial n k first_root message,message_len out out_cap scratch scratch_cap"; [m:len(), p:u32(), n:len(), k:len(), first_root:len(), message:syms(None)] => scalar(with_field(m, p, |f| {
            let (mut w, mut s) = (vec![0_u16; cap(n)], vec![0_u16; 2 * cap(n - k.min(n)) + 1]);
            rs_gf2m::rs2m_encode(f, n, k, first_root, &message, &mut w, &mut s)?;
            Ok(slots16(&w))
        }));
        70: "m,polynomial n k first_root word,word_len out out_cap"; [m:len(), p:u32(), n:len(), k:len(), first_root:len(), word:syms(None)] => scalar(with_field(m, p, |f| {
            let mut o = vec![0_u16; cap(n - k.min(n))];
            rs_gf2m::rs2m_syndromes(f, n, k, first_root, &word, &mut o)?;
            Ok(slots16(&o))
        }));
        71: "m,polynomial n k first_root word,word_len erasures,erasures_len out out_cap scratch scratch_cap out_errors"; [m:len(), p:u32(), n:len(), k:len(), first_root:len(), wn:len(), word:syms(Some(wn)), erasures:indices()] => scalar(with_field(m, p, |f| {
            let (mut w, mut s) = (vec![0_u16; cap(n)], vec![0_u16; 8 * (cap(n - k.min(n)) + 1)]);
            let errors = rs_gf2m::rs2m_decode(f, n, k, first_root, &word, &erasures, &mut w, &mut s)?;
            Ok(errors_then(errors, slots16(&w)))
        }));
        72: "m,polynomial n k first_root message,message_len out out_cap scratch scratch_cap"; [m:len(), p:u32(), n:len(), k:len(), first_root:len(), message:bytes(None)] => scalar(with_field(m, p, |f| {
            let (mut w, mut s) = (vec![0_u8; cap(n)], vec![0_u16; 2 * cap(n - k.min(n)) + 1]);
            rs_gf2m::rs2m_encode_bytes(f, n, k, first_root, &message, &mut w, &mut s)?;
            Ok(slots8(&w))
        }));
        73: "m,polynomial n k first_root word,word_len out out_cap"; [m:len(), p:u32(), n:len(), k:len(), first_root:len(), word:bytes(None)] => scalar(with_field(m, p, |f| {
            let mut o = vec![0_u16; cap(n - k.min(n))];
            rs_gf2m::rs2m_syndromes_bytes(f, n, k, first_root, &word, &mut o)?;
            Ok(slots16(&o))
        }));
        74: "m,polynomial n k first_root word,word_len erasures,erasures_len out out_cap scratch scratch_cap out_errors"; [m:len(), p:u32(), n:len(), k:len(), first_root:len(), wn:len(), word:bytes(Some(wn)), erasures:indices()] => scalar(with_field(m, p, |f| {
            let (mut w, mut s) = (vec![0_u8; cap(n)], vec![0_u16; 8 * (cap(n - k.min(n)) + 1)]);
            let errors = rs_gf2m::rs2m_decode_bytes(f, n, k, first_root, &word, &erasures, &mut w, &mut s)?;
            Ok(errors_then(errors, slots8(&w)))
        }));
    }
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
    let mut c = Cur(args.iter());
    let (mut o, mut r) = ([0; 129], [0; 129]);
    if (62..75).contains(&function) {
        return call_gf2m(function, c, out);
    }
    routes! { function, c, out, o, r;
        0: "n"; [n:u32()] => scalar(Ok(u32::from(is_prime(n))));
        1: "field,p n k alpha out out_cap out_len"; [p:u32(), n:len(), k:len(), alpha:u32()] => poly(reed_solomon::rs_generator(lift(Fp::new(p), "field,p")?, n, k, alpha, &mut o));
        2: "field,p n k alpha message message_len out out_cap"; [p:u32(), n:len(), k:len(), alpha:u32(), message:poly(None)] => poly(reed_solomon::rs_encode(lift(Fp::new(p), "field,p")?, n, k, alpha, &message, &mut o).map(|()| n));
        3: "field,p n k alpha word word_len out out_cap"; [p:u32(), n:len(), k:len(), alpha:u32(), word:poly(None)] => poly(reed_solomon::rs_syndromes(lift(Fp::new(p), "field,p")?, n, k, alpha, &word, &mut o).map(|()| n - k));
        4: "field,p n k alpha word word_len out out_cap out_errors"; [p:u32(), n:len(), k:len(), alpha:u32(), word:poly(None)] => decoded(rs_decode(lift(Fp::new(p), "field,p")?, n, k, alpha, &word, &mut o).map(|errors| (errors, n)));
        5: "field,p n k alpha word word_len erasures erasures_len out out_cap out_errors"; [p:u32(), n:len(), k:len(), alpha:u32(), wn:len(), word:poly(Some(wn)), erasures:indices()] => decoded(rs_decode::rs_decode_erasures(lift(Fp::new(p), "field,p")?, n, k, alpha, &word, &erasures, &mut o).map(|errors| (errors, n)));
        6: "field,p f f_len out out_cap out_len"; [p:u32(), f:poly(None)] => scalar(factor_result(|o| sqfree::squarefree_factorization(Fp::new(p)?, &f, o)));
        7: "field,p f f_len out out_cap out_len"; [p:u32(), f:poly(None)] => scalar(factor_result(|o| sqfree::distinct_degree_factorization(Fp::new(p)?, &f, o)));
        8: "field,p f f_len d out out_cap out_len"; [p:u32(), d:len(), f:poly(None)] => scalar(factor_result(|o| factor::equal_degree_factorization(Fp::new(p)?, &f, d, o)));
        9: "field,p f f_len out out_cap out_len"; [p:u32(), f:poly(None)] => scalar(factor_result(|o| factor(Fp::new(p)?, &f, o)));
        10: "field,p n k generator generator_len out out_cap"; [p:u32(), n:len(), k:len(), generator:poly(None)] => scalar(word_result(|o| weights::weight_distribution(Fp::new(p)?, n, k, &generator, o).map(|()| n + 1)));
        11: "q n j x out"; [q:u32(), n:u32(), j:u32(), x:u32()] => scalar(weights::krawtchouk(q, n, j, x));
        12: "q n k a a_len out out_cap"; [q:u32(), n:len(), k:u32(), a:words(None)] => scalar(word_result(|o| weights::macwilliams(q, n, k, &a, o).map(|()| n + 1)));
        13: "a a_len"; [a:poly(None)] => scalar(Ok(poly::degree(&a)));
        14: "field,p a a_len b b_len out out_cap out_len"; [p:u32(), n:len(), a:poly(Some(n)), b:poly(None)] => poly(poly::add(lift(Fp::new(p), "field,p")?, &a, &b, &mut o));
        15: "field,p a a_len b b_len out out_cap out_len"; [p:u32(), n:len(), a:poly(Some(n)), b:poly(None)] => poly(poly::sub(lift(Fp::new(p), "field,p")?, &a, &b, &mut o));
        16: "field,p a a_len b b_len out out_cap out_len"; [p:u32(), n:len(), a:poly(Some(n)), b:poly(None)] => poly(poly::mul(lift(Fp::new(p), "field,p")?, &a, &b, &mut o));
        17: "field,p a a_len b b_len out out_cap out_len"; [p:u32(), n:len(), a:poly(Some(n)), b:poly(None)] => poly(poly::rem(lift(Fp::new(p), "field,p")?, &a, &b, &mut o));
        18: "field,p a a_len b b_len out out_cap out_len"; [p:u32(), n:len(), a:poly(Some(n)), b:poly(None)] => poly(poly::gcd(lift(Fp::new(p), "field,p")?, &a, &b, &mut o));
        19: "field,p a a_len out out_cap out_len"; [p:u32(), a:poly(None)] => poly(poly::monic(lift(Fp::new(p), "field,p")?, &a, &mut o));
        20: "field,p a a_len out out_cap out_len"; [p:u32(), a:poly(None)] => poly(poly::derivative(lift(Fp::new(p), "field,p")?, &a, &mut o));
        21: "field,p a a_len c out out_cap out_len"; [p:u32(), k:u32(), a:poly(None)] => poly(poly::scale(lift(Fp::new(p), "field,p")?, &a, k, &mut o));
        22: "field,p a a_len b b_len q q_cap q_len r r_cap r_len"; [p:u32(), n:len(), a:poly(Some(n)), b:poly(None)] => division(poly::div_rem(lift(Fp::new(p), "field,p")?, &a, &b, &mut o, &mut r));
        23: "field,p a a_len x out"; [p:u32(), x:u32(), a:poly(None)] => scalar(poly::eval(lift(Fp::new(p), "field,p")?, &a, x));
        24: "field,p a a_len b b_len m m_len out out_cap out_len"; [p:u32(), na:len(), nb:len(), a:poly(Some(na)), b:poly(Some(nb)), m:poly(None)] => poly(poly::mul_mod(lift(Fp::new(p), "field,p")?, &a, &b, &m, &mut o));
        25: "field,p a a_len e m m_len out out_cap out_len"; [p:u32(), n:len(), e:u64(), a:poly(Some(n)), m:poly(None)] => poly(poly::pow_mod(lift(Fp::new(p), "field,p")?, &a, e, &m, &mut o));
        26: "m prim t out"; [m:u32(), prim:u32(), t:u32()] => scalar(bch::bch_generator(m, prim, t));
        27: "m prim t out"; [m:u32(), prim:u32(), t:u32()] => scalar(bch::bch_dimension(m, prim, t));
        28: "m prim t message out"; [m:u32(), prim:u32(), t:u32(), msg:u64()] => scalar(bch::bch_encode(m, prim, t, msg));
        29: "m prim t word out out_cap"; [m:u32(), prim:u32(), t:u32(), word:u64()] => poly(bch::bch_syndromes(m, prim, t, word, &mut o).map(|()| usize::try_from(t).unwrap_or(0) * 2));
        30: "n out"; [n:u32()] => scalar(bch::qr_generators(n));
        31: "n g message out"; [n:u32(), g:u64(), msg:u64()] => scalar(bch::cyclic_encode(n, g, msg));
        32: "m prim t word out"; [m:u32(), prim:u32(), t:u32(), word:u64()] => scalar(bch_decode(m, prim, t, word));
        33: "q n r out"; [q:u32(), n:u32(), r:u32()] => scalar(bounds::sphere_volume(q, n, r));
        34: "q n d out"; [q:u32(), n:u32(), d:u32()] => scalar(bounds::singleton_bound(q, n, d));
        35: "q n d out"; [q:u32(), n:u32(), d:u32()] => scalar(bounds::hamming_bound(q, n, d));
        36: "q n d out"; [q:u32(), n:u32(), d:u32()] => scalar(bounds::gilbert_varshamov_bound(q, n, d));
        37: "n d out"; [n:u32(), d:u32()] => scalar(bounds::plotkin_bound(n, d));
        38: "q k d out"; [q:u32(), k:u32(), d:u64()] => scalar(bounds::griesmer_length(q, k, d));
        39: "r message out"; [r:u32(), message:u64()] => scalar(hamming::hamming_encode(r, message));
        40: "r word out"; [r:u32(), word:u64()] => scalar(hamming::hamming_syndrome(r, word));
        41: "r word out"; [r:u32(), word:u64()] => scalar(hamming::hamming_decode(r, word));
        42: "r message out"; [r:u32(), message:u64()] => scalar(hamming::extended_hamming_encode(r, message));
        43: "r word out"; [r:u32(), word:u64()] => scalar(hamming::extended_hamming_decode(r, word));
        44: "field,p f f_len out"; [p:u32(), f:poly(None)] => scalar(irreducible::is_irreducible(lift(Fp::new(p), "field,p")?, &f));
        45: "field,p f f_len out"; [p:u32(), f:poly(None)] => scalar(irreducible::order_of_x(lift(Fp::new(p), "field,p")?, &f));
        46: "field,p f f_len out"; [p:u32(), f:poly(None)] => scalar(irreducible::is_primitive(lift(Fp::new(p), "field,p")?, &f));
        47: "field,p m out out_cap out_len"; [p:u32(), m:len()] => poly(irreducible::first_irreducible(lift(Fp::new(p), "field,p")?, m, &mut o));
        48: "field,p m out out_cap out_len"; [p:u32(), m:len()] => poly(irreducible::first_primitive(lift(Fp::new(p), "field,p")?, m, &mut o));
        49: "field,p m out"; [p:u32(), m:len()] => scalar(irreducible::count_irreducible(lift(Fp::new(p), "field,p")?, m));
        50: "field,p m out"; [p:u32(), m:len()] => scalar(irreducible::count_primitive(lift(Fp::new(p), "field,p")?, m));
        51: "r m out"; [r:u32(), m:u32()] => scalar(reed_muller::rm_dimension(r, m));
        52: "r m rows rows_cap rows_len"; [r:u32(), m:u32()] => scalar(word_result(|o| reed_muller::rm_generator(r, m, o)));
        53: "r m message out"; [r:u32(), m:u32(), message:u64()] => scalar(reed_muller::rm_encode(r, m, message));
        54: "r m word out"; [r:u32(), m:u32(), word:u64()] => scalar(reed_muller::rm_decode(r, m, word));
        55: "m word out"; [m:u32(), word:u64()] => scalar(reed_muller::rm1_decode_ml(m, word));
        56: "m soft soft_len out"; [m:u32(), soft:soft()] => scalar(reed_muller::rm1_decode_soft(m, &soft));
        57: "field,p data data_len root out out_cap out_len"; [p:u32(), root:u32(), data:poly(None)] => poly(transform_into(&mut o, &data, |w| ntt::ntt(Fp::new(p)?, w, root)));
        58: "field,p data data_len root out out_cap out_len"; [p:u32(), root:u32(), data:poly(None)] => poly(transform_into(&mut o, &data, |w| ntt::intt(Fp::new(p)?, w, root)));
        59: "field,p a a_len b b_len out out_cap scratch scratch_cap out_len"; [p:u32(), na:len(), a:poly(Some(na)), b:poly(None)] => poly(ntt::convolve_mod(lift(Fp::new(p), "field,p")?, &a, &b, &mut o, &mut r));
        60: "field,p n out"; [p:u32(), n:len()] => scalar(ntt::ntt_root(lift(Fp::new(p), "field,p")?, n));
        61: "field,p a a_len b b_len out out_cap scratch scratch_cap out_len"; [p:u32(), na:len(), a:poly(Some(na)), b:poly(None)] => poly(ntt::convolve_cyclic_mod(lift(Fp::new(p), "field,p")?, &a, &b, &mut o, &mut r).map(|()| a.len()));
    }
}
/// The GF(2^m) function numbers, called by [`call`].
fn call_gf2m(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let mut c = Cur(args.iter());
    let (_o, _r) = ([0_u64; 0], [0_u64; 0]);
    routes! {
        function, c, out, _o, _r;
        62: "m polynomial a b out"; [m:len(), pl:u32(), a:u16(), b:u16()] => scalar(Gf2m::new(m, pl).and_then(|f| f.add(a, b)).map(u32::from));
        63: "m polynomial a b out"; [m:len(), pl:u32(), a:u16(), b:u16()] => scalar(Gf2m::new(m, pl).and_then(|f| f.mul(a, b)).map(u32::from));
        64: "m polynomial a e out"; [m:len(), pl:u32(), a:u16(), e:u64()] => scalar(Gf2m::new(m, pl).and_then(|f| f.pow(a, e)).map(u32::from));
        65: "m polynomial a out"; [m:len(), pl:u32(), a:u16()] => scalar(Gf2m::new(m, pl).and_then(|f| f.inv(a)).map(u32::from));
        66: "m polynomial exp exp_cap log log_cap"; [m:len(), pl:u32()] => scalar(tables_result(m, pl));
        67: "m polynomial exp exp_len log log_len a b out"; [m:len(), pl:u32(), a:u16(), b:u16(), ne:len(), exp:poly(Some(ne)), log:poly(None)] => scalar(Gf2m::new(m, pl).and_then(|f| f.mul_tables(&symbols("exp", &exp)?, &symbols("log", &log)?, a, b)).map(u32::from));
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
macro_rules! accessors {
    ($($doc:literal $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty $body:block)*) => { $(
        #[doc = $doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret $body
    )* };
}
accessors! {
    "Make room for `count` argument values; returns the address of the list, or 0 above the limit." rm_finitefieldscodes_wasm_args(count: u32) -> u32 { let Ok(n) = usize::try_from(count) else { return 0; }; if n > MAX_ARGS { return 0; } STATE.with_borrow_mut(|s| { s.args.clear(); s.args.resize(n, 0.0); addr(s.args.as_ptr()) }) }
    "Call function number `function` on the argument list; returns the status (0, a C code or 100)." rm_finitefieldscodes_wasm_call(function: u32) -> i32 { STATE.with_borrow_mut(|s| { let r = call(function, &s.args, &mut s.result); s.detail = Detail::default(); match r { Ok(()) => 0, Err(Fault::Core(f)) => { s.detail = f.detail(); s.detail.code } Err(Fault::BadCall(_)) => { s.detail.code = RM_FINITEFIELDSCODES_WASM_BAD_CALL; RM_FINITEFIELDSCODES_WASM_BAD_CALL } } }) }
    "Address of the result list of the last call." rm_finitefieldscodes_wasm_result_ptr() -> u32 { STATE.with_borrow(|s| addr(s.result.as_ptr())) }
    "Number of values in the result list of the last call." rm_finitefieldscodes_wasm_result_len() -> u32 { STATE.with_borrow(|s| u32::try_from(s.result.len()).unwrap_or(u32::MAX)) }
    "Address of the detail record of the last call (the layout of the C library detail struct)." rm_finitefieldscodes_wasm_error_ptr() -> u32 { STATE.with_borrow(|s| addr(core::ptr::from_ref(&s.detail))) }
    "Number of function numbers." rm_finitefieldscodes_wasm_function_count() -> u32 { u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0) }
    "Address of the null-terminated name of a function number, or 0." rm_finitefieldscodes_wasm_function_name(function: u32) -> u32 { usize::try_from(function).ok().and_then(|i| FUNCTION_NAMES.get(i)).map_or(0, |n| addr(n.as_ptr())) }
    "Address of the null-terminated name of a status (`bad_call` for 100)." rm_finitefieldscodes_wasm_status_name(status: i32) -> u32 { addr(if status == RM_FINITEFIELDSCODES_WASM_BAD_CALL { c"bad_call".as_ptr() } else { rm_finitefieldscodes_error_kind_name(status) }) }
    "Address of the null-terminated version text." rm_finitefieldscodes_wasm_version() -> u32 { addr(rm_finitefieldscodes_version()) }
}
#[cfg(test)]
mod tests {
    use super::*;
    const A: [u32; 3] = [1, 0, 1];
    const B: [u32; 2] = [1, 1];
    fn fl(parts: &[&[u32]]) -> Vec<f64> {
        parts.concat().into_iter().map(f64::from).collect()
    }
    fn tr(f: impl FnOnce(&mut [u32]) -> Result<usize, Error>) -> Vec<f64> {
        let mut o = [0; 129];
        let n = f(&mut o);
        assert!(n.is_ok());
        fl(&[o.get(..n.unwrap_or(0)).unwrap_or_default()])
    }
    fn bits(x: u64) -> f64 {
        f64::from_bits(x)
    }
    fn wide(v: Result<u128, Error>) -> Vec<f64> {
        assert!(v.is_ok());
        let v = v.unwrap_or(0);
        vec![
            bits(u64::try_from(v >> 64).unwrap_or(0)),
            bits(u64::try_from(v & u128::from(u64::MAX)).unwrap_or(0)),
        ]
    }
    fn same(id: u32, args: &[f64], want: &[f64]) {
        let mut got = Vec::new();
        assert!(call(id, args, &mut got).is_ok(), "function {id}");
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&got), bits(want), "function {id}");
    }
    macro_rules! checks { ($($id:expr; $args:expr => $want:expr;)*) => { $(same($id, $args, $want);)* }; }
    #[test]
    fn all_27_functions_give_core_bits() {
        let Ok(f) = Fp::new(5) else { return };
        let ab = fl(&[&[5, 3], &A, &B]);
        macro_rules! binary { ($($id:literal: $f:ident),*) => { checks! { $( $id; &ab => &tr(|o| poly::$f(f, &A, &B, o)); )* } }; }
        binary! { 14: add, 15: sub, 16: mul, 17: rem, 18: gcd }
        let (mut q, mut r) = ([0; 129], [0; 129]);
        let (qn, rn) = poly::div_rem(f, &A, &B, &mut q, &mut r).unwrap_or((0, 0));
        let mut qr = vec![f64::from(u32::try_from(qn).unwrap_or(0))];
        qr.extend(fl(&[
            q.get(..qn).unwrap_or_default(),
            r.get(..rn).unwrap_or_default(),
        ]));
        let m = [2, 1, 1];
        let pow = [fl(&[&[5, 2]]), vec![bits(6)], fl(&[&B, &m])].concat();
        let p = [4.0, 19.0, 2.0];
        let with = |w| [p.to_vec(), vec![bits(w)]].concat();
        let (g1, g2) = bch::qr_generators(7).unwrap_or((0, 0));
        let Ok(d) = bch_decode(4, 19, 2, 21) else {
            return;
        };
        let degree = poly::degree(&A);
        checks! {
            0; &[7.0] => &[f64::from(u32::from(is_prime(7)))];
            13; &fl(&[&A]) => &[f64::from(u32::try_from(degree.unwrap_or(0)).unwrap_or(0)), f64::from(u32::from(degree.is_some()))];
            13; &[] => &[0.0, 0.0];
            19; &fl(&[&[5], &A]) => &tr(|o| poly::monic(f, &A, o));
            20; &fl(&[&[5], &A]) => &tr(|o| poly::derivative(f, &A, o));
            21; &fl(&[&[5, 3], &A]) => &tr(|o| poly::scale(f, &A, 3, o));
            22; &ab => &qr;
            23; &fl(&[&[5, 2], &A]) => &[f64::from(poly::eval(f, &A, 2).unwrap_or(9))];
            24; &fl(&[&[5, 3, 2], &A, &B, &m]) => &tr(|o| poly::mul_mod(f, &A, &B, &m, o));
            25; &pow => &tr(|o| poly::pow_mod(f, &B, 6, &m, o));
            26; &p => &[bits(bch::bch_generator(4, 19, 2).unwrap_or(0))];
            27; &p => &[f64::from(bch::bch_dimension(4, 19, 2).unwrap_or(0))];
            28; &with(5) => &[bits(bch::bch_encode(4, 19, 2, 5).unwrap_or(0))];
            29; &with(21) => &tr(|o| bch::bch_syndromes(4, 19, 2, 21, o).map(|()| 4));
            30; &[7.0] => &[bits(g1), bits(g2)];
            31; &[7.0, bits(g1), bits(3)] => &[bits(bch::cyclic_encode(7, g1, 3).unwrap_or(0))];
            32; &with(21) => &[bits(d.codeword), bits(d.message), f64::from(d.errors)];
            33; &[2.0, 7.0, 3.0] => &wide(bounds::sphere_volume(2, 7, 3));
            34; &[2.0, 7.0, 3.0] => &wide(bounds::singleton_bound(2, 7, 3));
            35; &[2.0, 7.0, 3.0] => &wide(bounds::hamming_bound(2, 7, 3));
            36; &[2.0, 7.0, 3.0] => &wide(bounds::gilbert_varshamov_bound(2, 7, 3));
            37; &[7.0, 4.0] => &wide(bounds::plotkin_bound(7, 4));
            38; &[2.0, 4.0, bits(3)] => &[bits(bounds::griesmer_length(2, 4, 3).unwrap_or(0))];
        }
    }
    fn value<T: Slots>(v: Result<T, Error>) -> Vec<f64> {
        assert!(v.is_ok());
        let mut out = Vec::new();
        if let Ok(v) = v {
            v.emit(&mut out);
        }
        out
    }
    fn factor_bits(f: impl FnOnce(&mut [Factor]) -> Result<usize, Error>) -> Vec<f64> {
        let mut entries = vec![Factor::EMPTY; 64];
        let n = f(&mut entries).unwrap_or(0);
        let mut out = Vec::new();
        for entry in entries.iter().take(n) {
            out.extend([
                f64::from(entry.multiplicity),
                f64::from(u32::try_from(entry.len).unwrap_or(0)),
            ]);
            out.extend(entry.poly().iter().copied().map(f64::from));
        }
        out
    }
    #[test]
    fn remaining_30_functions_give_core_bits() {
        use ricemath_finite_fields_codes::{
            factor, hamming, irreducible, reed_muller, reed_solomon, rs_decode, sqfree, weights,
        };
        let Ok(f) = Fp::new(7) else { return };
        let Ok(binary) = Fp::new(2) else { return };
        let message = [2, 4];
        let mut word = [0; 6];
        assert!(reed_solomon::rs_encode(f, 6, 2, 3, &message, &mut word).is_ok());
        let mut damaged = word;
        if let Some(x) = damaged.first_mut() {
            *x = (*x + 1) % 7;
        }
        let rs_args = |w: &[u32]| fl(&[&[7, 6, 2, 3], w]);
        let decode = |erasures: bool| {
            let mut out = [0; 6];
            let n = if erasures {
                rs_decode::rs_decode_erasures(f, 6, 2, 3, &damaged, &[0], &mut out)
            } else {
                rs_decode(f, 6, 2, 3, &damaged, &mut out)
            };
            [
                vec![f64::from(u32::try_from(n.unwrap_or(0)).unwrap_or(0))],
                fl(&[&out]),
            ]
            .concat()
        };
        let mut rows = [0; 64];
        let n = reed_muller::rm_generator(1, 3, &mut rows).unwrap_or(0);
        let rows = rows.iter().take(n).copied().map(bits).collect::<Vec<_>>();
        let soft = [-(1 << 20), 2, 3, 4, 5, 6, 7, 1 << 20];
        let soft_args = [vec![3.0], soft.iter().copied().map(f64::from).collect()].concat();
        let mut counts = [0; 4];
        assert!(weights::weight_distribution(binary, 3, 1, &[1, 1, 1], &mut counts).is_ok());
        let mut dual = [0; 4];
        assert!(weights::macwilliams(2, 3, 1, &counts, &mut dual).is_ok());
        let mac_args = [
            vec![2.0, 3.0, 1.0],
            counts.iter().copied().map(bits).collect(),
        ]
        .concat();
        checks! {
            1; &[7.0, 6.0, 2.0, 3.0] => &tr(|o| reed_solomon::rs_generator(f, 6, 2, 3, o));
            2; &rs_args(&message) => &fl(&[&word]);
            3; &rs_args(&damaged) => &tr(|o| reed_solomon::rs_syndromes(f, 6, 2, 3, &damaged, o).map(|()| 4));
            4; &rs_args(&damaged) => &decode(false);
            5; &fl(&[&[7, 6, 2, 3, 6], &damaged, &[0]]) => &decode(true);
            6; &[2.0, 1.0, 0.0, 1.0] => &factor_bits(|o| sqfree::squarefree_factorization(binary, &[1, 0, 1], o));
            7; &[2.0, 0.0, 1.0, 1.0] => &factor_bits(|o| sqfree::distinct_degree_factorization(binary, &[0, 1, 1], o));
            8; &[2.0, 1.0, 0.0, 1.0, 1.0] => &factor_bits(|o| factor::equal_degree_factorization(binary, &[0, 1, 1], 1, o));
            9; &[2.0, 0.0, 1.0, 0.0, 1.0] => &factor_bits(|o| factor(binary, &[0, 1, 0, 1], o));
            10; &[2.0, 3.0, 1.0, 1.0, 1.0, 1.0] => &counts.iter().copied().map(bits).collect::<Vec<_>>();
            11; &[2.0, 7.0, 1.0, 6.0] => &wide(weights::krawtchouk(2, 7, 1, 6).map(|v| u128::from_ne_bytes(v.to_ne_bytes())));
            12; &mac_args => &dual.iter().copied().map(bits).collect::<Vec<_>>();
            39; &[3.0, bits(5)] => &value(hamming::hamming_encode(3, 5));
            40; &[3.0, bits(21)] => &value(hamming::hamming_syndrome(3, 21));
            41; &[3.0, bits(21)] => &value(hamming::hamming_decode(3, 21));
            42; &[3.0, bits(5)] => &value(hamming::extended_hamming_encode(3, 5));
            43; &[3.0, bits(0)] => &value(hamming::extended_hamming_decode(3, 0));
            44; &[2.0, 1.0, 1.0, 1.0] => &[f64::from(u32::from(irreducible::is_irreducible(binary, &[1, 1, 1]).unwrap_or(false)))];
            45; &[2.0, 1.0, 1.0, 1.0] => &value(irreducible::order_of_x(binary, &[1, 1, 1]));
            46; &[2.0, 1.0, 1.0, 1.0] => &[f64::from(u32::from(irreducible::is_primitive(binary, &[1, 1, 1]).unwrap_or(false)))];
            47; &[2.0, 3.0] => &tr(|o| irreducible::first_irreducible(binary, 3, o));
            48; &[2.0, 3.0] => &tr(|o| irreducible::first_primitive(binary, 3, o));
            49; &[2.0, 3.0] => &wide(irreducible::count_irreducible(binary, 3));
            50; &[2.0, 3.0] => &value(irreducible::count_primitive(binary, 3));
            51; &[1.0, 3.0] => &value(reed_muller::rm_dimension(1, 3));
            52; &[1.0, 3.0] => &rows;
            53; &[1.0, 3.0, bits(5)] => &value(reed_muller::rm_encode(1, 3, 5));
            54; &[1.0, 3.0, bits(1)] => &value(reed_muller::rm_decode(1, 3, 1));
            55; &[3.0, bits(1)] => &value(reed_muller::rm1_decode_ml(3, 1));
            56; &soft_args => &value(reed_muller::rm1_decode_soft(3, &soft));
        }
    }
    #[test]
    fn core_errors_preserve_c_codes_and_details() {
        macro_rules! fault { ($($id:expr; $args:expr => $err:expr, $params:expr;)*) => { $(
            assert!($err.is_err());
            let want = fault_of(&$err.err().unwrap_or(Error::NoInverse), $params).detail();
            STATE.with_borrow_mut(|s| s.args = $args);
            assert_eq!(rm_finitefieldscodes_wasm_call($id), want.code);
            STATE.with_borrow(|s| assert_eq!(s.detail, want));
        )* }; }
        fault! {
            14; vec![4.0, 1.0, 1.0, 1.0] => Fp::new(4), &[&["field", "p"]];
            27; vec![4.0, 19.0, 100.0] => bch::bch_dimension(4, 19, 100), &[&["m"], &["prim"], &["t"], &["out"]];
            32; vec![1.0, 3.0, 1.0, bits(0)] => bch_decode(1, 3, 1, 0), &[&["m"], &["prim"], &["t"], &["word"], &["out"]];
            33; vec![1.0, 7.0, 3.0] => bounds::sphere_volume(1, 7, 3), &[&["q"], &["n"], &["r"], &["out"]];
        }
    }
    #[test]
    fn remaining_modules_preserve_c_errors() {
        use ricemath_finite_fields_codes::{
            factor, hamming, irreducible, reed_muller, reed_solomon, rs_decode, sqfree, weights,
        };
        let Ok(f) = Fp::new(2) else { return };
        let mut o = [0; 65];
        let mut factors = vec![Factor::EMPTY; 64];
        macro_rules! error {
            ($id:expr, $args:expr, $err:expr, $names:literal) => {{
                let err = $err;
                assert!(err.is_err());
                let Err(Fault::Core(want)) = lift(err, $names) else {
                    return;
                };
                STATE.with_borrow_mut(|s| {
                    s.args = $args;
                    s.result = vec![1.0];
                });
                assert_eq!(rm_finitefieldscodes_wasm_call($id), want.detail().code);
                STATE.with_borrow(|s| {
                    assert_eq!(s.detail, want.detail());
                    assert!(s.result.is_empty());
                });
            }};
        }
        error!(
            39,
            vec![1.0, bits(0)],
            hamming::hamming_encode(1, 0),
            "r message out"
        );
        error!(
            44,
            vec![2.0, 2.0],
            irreducible::is_irreducible(f, &[2]),
            "field,p f f_len out"
        );
        error!(
            51,
            vec![0.0, 0.0],
            reed_muller::rm_dimension(0, 0),
            "r m out"
        );
        error!(
            1,
            vec![2.0, 0.0, 0.0, 1.0],
            reed_solomon::rs_generator(f, 0, 0, 1, &mut o),
            "field,p n k alpha out out_cap out_len"
        );
        error!(
            4,
            vec![2.0, 0.0, 0.0, 1.0],
            rs_decode(f, 0, 0, 1, &[], &mut o),
            "field,p n k alpha word word_len out out_cap out_errors"
        );
        error!(
            6,
            vec![2.0, 0.0],
            sqfree::squarefree_factorization(f, &[0], &mut factors),
            "field,p f f_len out out_cap out_len"
        );
        error!(
            9,
            vec![2.0, 0.0],
            factor(f, &[0], &mut factors),
            "field,p f f_len out out_cap out_len"
        );
        error!(
            11,
            vec![1.0, 7.0, 1.0, 0.0],
            weights::krawtchouk(1, 7, 1, 0),
            "q n j x out"
        );
    }
    #[test]
    fn wrong_calls_give_100_and_empty_results() {
        macro_rules! bad { ($($id:expr => $args:expr;)*) => { $(
            STATE.with_borrow_mut(|s| { s.args = $args; s.result = vec![1.0]; });
            assert_eq!(rm_finitefieldscodes_wasm_call($id), 100);
            assert_eq!(rm_finitefieldscodes_wasm_result_len(), 0);
        )* }; }
        for (id, args) in [
            (14, vec![5.0]),
            (0, vec![]),
            (0, vec![7.0, 1.0]),
            (999, vec![]),
            (6, vec![]),
            (39, vec![3.0]),
            (51, vec![1.0, 3.0, 0.0]),
            (5, vec![7.0, 6.0, 2.0, 3.0, 7.0]),
            (56, vec![3.0, 1.5]),
            (56, vec![3.0, 2_147_483_648.0]),
            (13, vec![1.5]),
            (0, vec![-1.0]),
            (27, vec![4.0, 19.0, 2.0, 0.0]),
        ] {
            bad! { id => args; }
        }
        assert_eq!(rm_finitefieldscodes_wasm_args(16_777_217), 0);
    }
    #[test]
    fn function_names_follow_c_exports() {
        let src = include_str!("../../capi/src/lib.rs");
        let mut last = 0;
        for name in FUNCTION_NAMES {
            let key = format!("rm_finitefieldscodes_{},", name.to_str().unwrap_or("?"));
            let at = src.find(&key);
            assert!(at.is_some_and(|i| i >= last), "{key}");
            last = at.unwrap_or(0);
        }
        let exports: usize = ["export!(\"", "poly1!(\n", "poly2!(\n", "bound3!(\n"]
            .iter()
            .map(|s| src.matches(s).count())
            .sum();
        // The Gf2m and Reed-Solomon over GF(2^m) exports have the numbers from 62.
        let later: usize = ["rm_finitefieldscodes_gf2m_", "rm_finitefieldscodes_rs2m_"]
            .iter()
            .map(|s| src.matches(s).count())
            .sum();
        assert_eq!(exports - later, 62);
        assert_eq!(FUNCTION_NAMES.len(), 75);
        assert_eq!(rm_finitefieldscodes_wasm_function_count(), 75);
    }
}
