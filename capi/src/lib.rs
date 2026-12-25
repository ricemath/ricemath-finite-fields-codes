//! Stateless C boundary with caller-owned outputs and error details.
#![cfg_attr(not(feature = "std"), no_std)]
#[cfg(test)]
extern crate std;
use core::ffi::c_char;
use ricemath_finite_fields_codes::{
    BinaryDecoded, Error, Factor, Fp, bch, bch_decode, bounds, factor, hamming, irreducible, ntt,
    poly, reed_muller, reed_solomon, rs_decode, rs_gf2m, sqfree, weights,
};
#[cfg(test)]
use std::{format, string::ToString, vec::Vec};
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_FINITEFIELDSCODES_OK: i32 = 0;
/// Core `Error::InvalidInput`.
pub const RM_FINITEFIELDSCODES_INVALID_INPUT: i32 = 1;
/// Core `Error::BufferTooSmall`.
pub const RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL: i32 = 2;
/// Core `Error::NoInverse`.
pub const RM_FINITEFIELDSCODES_NO_INVERSE: i32 = 3;
/// Core `Error::NoValue`.
pub const RM_FINITEFIELDSCODES_NO_VALUE: i32 = 4;
/// Core `Error::Overflow`.
pub const RM_FINITEFIELDSCODES_OVERFLOW: i32 = 5;
/// Core `Error::DecodingFailure`.
pub const RM_FINITEFIELDSCODES_DECODING_FAILURE: i32 = 6;
/// Required pointer is null.
pub const RM_FINITEFIELDSCODES_NULL_POINTER: i32 = 7;
/// Internal panic.
pub const RM_FINITEFIELDSCODES_PANIC: i32 = 8;
/// Unrecognized core error.
pub const RM_FINITEFIELDSCODES_UNKNOWN_ERROR: i32 = 9;
/// Expected integer is present.
pub const RM_FINITEFIELDSCODES_DETAIL_EXPECTED: u32 = 1;
/// Found integer is present.
pub const RM_FINITEFIELDSCODES_DETAIL_FOUND: u32 = 2;
/// Index is present.
pub const RM_FINITEFIELDSCODES_DETAIL_INDEX: u32 = 4;
/// Expected floating value is present.
pub const RM_FINITEFIELDSCODES_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Found floating value is present.
pub const RM_FINITEFIELDSCODES_DETAIL_FOUND_VALUE: u32 = 16;
/// Optional caller-owned diagnostic; unset fields are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFinitefieldscodesErrorDetail {
    /// Full return code.
    pub code: i32,
    /// Presence bits for numeric fields.
    pub set: u32,
    /// Required integer or buffer length.
    pub expected: u64,
    /// Observed integer.
    pub found: u64,
    /// Offending index.
    pub index: u64,
    /// Expected floating value.
    pub expected_value: f64,
    /// Observed floating value.
    pub found_value: f64,
    /// Null-terminated core argument name.
    pub field: [c_char; 32],
    /// Null-terminated explanation.
    pub reason: [c_char; 128],
}
impl Default for RmFinitefieldscodesErrorDetail {
    fn default() -> Self {
        Self {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }
}
#[derive(Debug)]
enum Reason {
    Text(&'static str),
    Needed(usize),
}
/// Stateless error prepared for a C caller.
#[derive(Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: Reason,
}
fn positioned(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}
/// Map a core error to a kind and optional C parameter position.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    fault_of(e, params).code
}
/// Preserve the core field and reason while mapping its parameter position.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (kind, field, reason) = match *e {
        Error::InvalidInput { name, reason } => (1, name, Reason::Text(reason)),
        Error::BufferTooSmall { name, needed } => (2, name, Reason::Needed(needed)),
        Error::NoInverse => (3, "", Reason::Text("no inverse")),
        Error::NoValue { reason } => (4, "", Reason::Text(reason)),
        Error::Overflow { reason } => (5, "", Reason::Text(reason)),
        Error::DecodingFailure => (
            6,
            "",
            Reason::Text("no codeword within the correction radius"),
        ),
        _ => (9, "", Reason::Text("unknown error")),
    };
    let position = params
        .iter()
        .position(|names| !field.is_empty() && names.contains(&field));
    Fault {
        code: positioned(kind, position),
        field,
        reason,
    }
}
fn text<const N: usize>(dst: &mut [c_char; N], src: &str) {
    let mut end = src.len().min(N.saturating_sub(1));
    while !src.is_char_boundary(end) {
        end = end.saturating_sub(1);
    }
    for (to, from) in dst.iter_mut().zip(src.bytes().take(end)) {
        *to = c_char::from_ne_bytes([from]);
    }
}
impl Fault {
    /// Build a zero-padded detail with UTF-8 text cut at character boundaries.
    #[must_use]
    pub fn detail(&self) -> RmFinitefieldscodesErrorDetail {
        let mut d = RmFinitefieldscodesErrorDetail {
            code: self.code,
            ..Default::default()
        };
        text(&mut d.field, self.field);
        let reason = match self.reason {
            Reason::Text(reason) => reason,
            Reason::Needed(needed) => {
                if let Ok(value) = u64::try_from(needed) {
                    d.expected = value;
                    d.set = RM_FINITEFIELDSCODES_DETAIL_EXPECTED;
                }
                "output buffer is too small"
            }
        };
        text(&mut d.reason, reason);
        d
    }
}
fn run<T>(
    nulls: &[(&'static str, bool)],
    body: impl FnOnce() -> Result<T, Fault>,
) -> Result<T, Fault> {
    if let Some((position, (field, _))) = nulls.iter().enumerate().find(|(_, (_, null))| *null) {
        return Err(Fault {
            code: positioned(7, Some(position)),
            field,
            reason: Reason::Text("the pointer is null"),
        });
    }
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(body)).unwrap_or_else(|_| {
            Err(Fault {
                code: RM_FINITEFIELDSCODES_PANIC,
                field: "",
                reason: Reason::Text("the library had an internal error"),
            })
        })
    }
    #[cfg(not(feature = "std"))]
    {
        body()
    }
}
unsafe fn put<T>(out: *mut T, result: Result<T, Fault>) -> Result<(), Fault> {
    let value = result?;
    // SAFETY: the caller checked out and guarantees writable aligned storage.
    unsafe {
        out.write(value);
    }
    Ok(())
}
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmFinitefieldscodesErrorDetail) -> i32 {
    let d = result.err().map(|fault| fault.detail()).unwrap_or_default();
    let code = d.code;
    if !detail.is_null() {
        // SAFETY: the caller guarantees writable aligned storage for non-null detail.
        unsafe {
            detail.write(d);
        }
    }
    code
}
/// C argument rules: `f64` is `double`; integers keep their width (`u64` is `uint64_t`,
/// `i64` is `int64_t`, `usize` is `size_t`, `u32` is `uint32_t`); `bool` is `int32_t` 0 or 1.
/// A slice is a pointer and a `size_t` length (an empty slice is a non-null pointer with
/// length 0). A result struct is a `#[repr(C)]` mirror with a `From` of the core struct.
/// An `Option` result is the value and an `int32_t` flag. A `Vec` result is a caller
/// buffer, its capacity and a written count. A callback is a C function pointer with a
/// `void *ctx`. An enum without data is an `int32_t` code.
macro_rules! abi {
    (u32) => { u32 };
    (u16) => { u16 };
    (u64) => { u64 };
    (usize) => { usize };
    (out_u32) => { *mut u32 };
    (in_u32) => { *const u32 };
    (buf) => { *mut u32 };
    (out_usize) => { *mut usize };
    (out_flag) => { *mut i32 };
    (out_u64) => { *mut u64 };
    (out_u128) => { *mut RmFinitefieldscodesU128 };
    (in_i32) => { *const i32 };
    (buf_u64) => { *mut u64 };
    (out_qr) => { *mut RmFinitefieldscodesQrGenerators };
    (in_usize) => { *const usize };
    (in_u64) => { *const u64 };
    (out_factor) => { *mut RmFinitefieldscodesFactor };
    (out_i128) => { *mut RmFinitefieldscodesI128 };
    (out_dec) => { *mut RmFinitefieldscodesBinaryDecoded };
    (out_u16) => { *mut u16 };
    (in_u16) => { *const u16 };
    (buf_u16) => { *mut u16 };
    (in_u8) => { *const u8 };
    (buf_u8) => { *mut u8 };
}
/// A 128-bit unsigned value as two 64-bit halves (`value = hi * 2^64 + lo`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RmFinitefieldscodesU128 {
    /// Low 64 bits.
    pub lo: u64,
    /// High 64 bits.
    pub hi: u64,
}
impl From<u128> for RmFinitefieldscodesU128 {
    fn from(v: u128) -> Self {
        Self {
            lo: u64::try_from(v & u128::from(u64::MAX)).unwrap_or_default(),
            hi: u64::try_from(v >> 64).unwrap_or_default(),
        }
    }
}
/// The two generator polynomials of a binary quadratic-residue code (bit masks).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RmFinitefieldscodesQrGenerators {
    /// First generator.
    pub g1: u64,
    /// Second generator.
    pub g2: u64,
}
/// Result of a binary decode.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RmFinitefieldscodesBinaryDecoded {
    /// The chosen codeword.
    pub codeword: u64,
    /// The message of that codeword.
    pub message: u64,
    /// Number of differing coordinates.
    pub errors: u32,
}
impl From<BinaryDecoded> for RmFinitefieldscodesBinaryDecoded {
    fn from(d: BinaryDecoded) -> Self {
        Self {
            codeword: d.codeword,
            message: d.message,
            errors: d.errors,
        }
    }
}
/// Signed 128-bit integer: `hi * 2^64 + lo`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RmFinitefieldscodesI128 {
    /// Low unsigned half.
    pub lo: u64,
    /// High signed half.
    pub hi: i64,
}
impl From<i128> for RmFinitefieldscodesI128 {
    fn from(v: i128) -> Self {
        Self {
            lo: u64::try_from(u128::from_ne_bytes(v.to_ne_bytes()) & u128::from(u64::MAX))
                .unwrap_or_default(),
            hi: i64::try_from(v >> 64).unwrap_or_default(),
        }
    }
}
/// One monic factor, with an exponent or irreducible degree label.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmFinitefieldscodesFactor {
    /// Exponent, or the degree label for distinct-degree factorization.
    pub multiplicity: u32,
    /// Number of coefficients.
    pub len: usize,
    /// Coefficients, lowest first, padded with zeros.
    pub coeffs: [u32; 65],
}
impl From<Factor> for RmFinitefieldscodesFactor {
    fn from(f: Factor) -> Self {
        Self {
            multiplicity: f.multiplicity,
            len: f.len,
            coeffs: f.coeffs,
        }
    }
}
macro_rules! null {
    ($p:ident, u16) => {
        false
    };
    ($p:ident, u32) => {
        false
    };
    ($p:ident, u64) => {
        false
    };
    ($p:ident, usize) => {
        false
    };
    ($p:ident, $kind:ident) => {
        $p.is_null()
    };
}
fn fp(p: u32, params: &[&[&str]]) -> Result<Fp, Fault> {
    Fp::new(p).map_err(|e| fault_of(&e, params))
}
// Private helpers for exports only: `run` has already rejected null pointers.
fn ins<'a>(p: *const u32, n: usize) -> &'a [u32] {
    // SAFETY: `run` checked p; the C contract guarantees n readable aligned elements.
    unsafe { core::slice::from_raw_parts(p, n) }
}
fn outs<'a>(p: *mut u32, n: usize) -> &'a mut [u32] {
    // SAFETY: `run` checked p; the C contract guarantees n writable aligned elements.
    unsafe { core::slice::from_raw_parts_mut(p, n) }
}
/// Write a written count after a core result.
unsafe fn count(
    len: *mut usize,
    result: Result<usize, Error>,
    params: &[&[&str]],
) -> Result<(), Fault> {
    // SAFETY: run checked len and the caller guarantees writable storage.
    unsafe { put(len, result.map_err(|e| fault_of(&e, params))) }
}
macro_rules! names {
    (field, u32) => {
        &["field", "p"]
    };
    ($p:ident, $kind:ident) => {
        &[stringify!($p)]
    };
}
macro_rules! export {
    ($doc:literal, $name:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned and valid for their documented outputs.
        /// Outputs and optional detail must be distinct writable objects for the call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($p: abi!($kind),)* detail: *mut RmFinitefieldscodesErrorDetail) -> i32 {
            let result = run(&[$((stringify!($p), null!($p, $kind))),*], || {
                let params: &[&[&str]] = &[$(names!($p, $kind)),*];
                $body(params)
            });
            // SAFETY: the caller guarantees validity of optional detail.
            unsafe { finish(result, detail) }
        }
    };
}
/// Return the low-byte error kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_finitefieldscodes_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return a static null-terminated error kind name.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_finitefieldscodes_error_kind_name(code: i32) -> *const c_char {
    match rm_finitefieldscodes_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"buffer_too_small",
        3 => c"no_inverse",
        4 => c"no_value",
        5 => c"overflow",
        6 => c"decoding_failure",
        7 => c"null_pointer",
        8 => c"panic",
        9 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
static VERSION: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();
/// Return the static null-terminated library version.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_finitefieldscodes_version() -> *const c_char {
    VERSION.as_ptr().cast()
}
export!("Test primality of an unsigned 32-bit integer; out is 0 or 1 (dimensionless).", rm_finitefieldscodes_is_prime, (n: u32, out: out_u32), |_params| {
    // SAFETY: run checked out and the caller guarantees valid output storage.
    unsafe { put(out, Ok(u32::from(ricemath_finite_fields_codes::is_prime(n)))) }
});
// Stage mirror entries before writing any caller-owned result.
fn factor_result(
    out: *mut RmFinitefieldscodesFactor,
    cap: usize,
    params: &[&[&str]],
    body: impl FnOnce(&mut [Factor]) -> Result<usize, Error>,
) -> Result<usize, Fault> {
    let mut entries = core::array::from_fn::<_, 64, _>(|_| Factor::EMPTY);
    let len = core_ok(
        body(entries.get_mut(..cap.min(64)).unwrap_or_default()),
        params,
    )?;
    // SAFETY: run checked out; the caller guarantees cap writable distinct entries.
    let dst = unsafe { core::slice::from_raw_parts_mut(out, cap) };
    for (i, slot) in dst.iter_mut().enumerate() {
        *slot = entries.get(i).copied().unwrap_or(Factor::EMPTY).into();
    }
    Ok(len)
}
export!("RS generator coefficients, lowest first; `out_len` is their count.", rm_finitefieldscodes_rs_generator,
    (field: u32, n: usize, k: usize, alpha: u32, out: buf, out_cap: usize, out_len: out_usize), |params| {
    let field = fp(field, params)?;
    // SAFETY: run checked the writable count.
    unsafe { count(out_len, reed_solomon::rs_generator(field, n, k, alpha, outs(out, out_cap)), params) }
});
export!("`rs_encode`: writes symbols and zeros the remaining capacity.", rm_finitefieldscodes_rs_encode,
    (field: u32, n: usize, k: usize, alpha: u32, message: in_u32, message_len: usize, out: buf, out_cap: usize), |params| {
    let field = fp(field, params)?;
    core_ok(reed_solomon::rs_encode(field, n, k, alpha, ins(message, message_len), outs(out, out_cap)), params)
});
export!("`rs_syndromes`: writes symbols and zeros the remaining capacity.", rm_finitefieldscodes_rs_syndromes,
    (field: u32, n: usize, k: usize, alpha: u32, word: in_u32, word_len: usize, out: buf, out_cap: usize), |params| {
    let field = fp(field, params)?;
    core_ok(reed_solomon::rs_syndromes(field, n, k, alpha, ins(word, word_len), outs(out, out_cap)), params)
});
export!("`rs_decode`: writes symbols and zeros the remaining capacity; `out_errors` counts corrected symbols.", rm_finitefieldscodes_rs_decode,
    (field: u32, n: usize, k: usize, alpha: u32, word: in_u32, word_len: usize, out: buf, out_cap: usize, out_errors: out_usize), |params| {
    let field = fp(field, params)?;
    // SAFETY: run checked the writable error count.
    unsafe { count(out_errors, rs_decode(field, n, k, alpha, ins(word, word_len), outs(out, out_cap)), params) }
});
export!("`rs_decode_erasures`: writes symbols and zeros the remaining capacity; `out_errors` counts corrected symbols.", rm_finitefieldscodes_rs_decode_erasures,
    (field: u32, n: usize, k: usize, alpha: u32, word: in_u32, word_len: usize, erasures: in_usize, erasures_len: usize, out: buf, out_cap: usize, out_errors: out_usize), |params| {
    let field = fp(field, params)?;
    // SAFETY: run checked erasures; the caller guarantees readable aligned entries.
    let erasures = unsafe { core::slice::from_raw_parts(erasures, erasures_len) };
    // SAFETY: run checked the writable error count.
    unsafe { count(out_errors, rs_decode::rs_decode_erasures(field, n, k, alpha, ins(word, word_len), erasures, outs(out, out_cap)), params) }
});
export!("`squarefree_factorization`: writes padded factor entries; `out_len` counts entries.", rm_finitefieldscodes_squarefree_factorization,
    (field: u32, f: in_u32, f_len: usize, out: out_factor, out_cap: usize, out_len: out_usize), |params| {
    let field = fp(field, params)?;
    let len = factor_result(out, out_cap, params, |o| sqfree::squarefree_factorization(field, ins(f, f_len), o))?;
    // SAFETY: run checked the writable count.
    unsafe { put(out_len, Ok(len)) }
});
export!("`distinct_degree_factorization`: writes padded factor entries; `out_len` counts entries.", rm_finitefieldscodes_distinct_degree_factorization,
    (field: u32, f: in_u32, f_len: usize, out: out_factor, out_cap: usize, out_len: out_usize), |params| {
    let field = fp(field, params)?;
    let len = factor_result(out, out_cap, params, |o| sqfree::distinct_degree_factorization(field, ins(f, f_len), o))?;
    // SAFETY: run checked the writable count.
    unsafe { put(out_len, Ok(len)) }
});
export!("`equal_degree_factorization`: writes padded factor entries; `out_len` counts entries.", rm_finitefieldscodes_equal_degree_factorization,
    (field: u32, f: in_u32, f_len: usize, d: usize, out: out_factor, out_cap: usize, out_len: out_usize), |params| {
    let field = fp(field, params)?;
    let len = factor_result(out, out_cap, params, |o| factor::equal_degree_factorization(field, ins(f, f_len), d, o))?;
    // SAFETY: run checked the writable count.
    unsafe { put(out_len, Ok(len)) }
});
export!("factor: writes padded factor entries; `out_len` counts entries.", rm_finitefieldscodes_factor,
    (field: u32, f: in_u32, f_len: usize, out: out_factor, out_cap: usize, out_len: out_usize), |params| {
    let field = fp(field, params)?;
    let len = factor_result(out, out_cap, params, |o| factor(field, ins(f, f_len), o))?;
    // SAFETY: run checked the writable count.
    unsafe { put(out_len, Ok(len)) }
});
export!("Weight distribution; writes n+1 counts and zeros remaining capacity.", rm_finitefieldscodes_weight_distribution,
    (field: u32, n: usize, k: usize, generator: in_u32, generator_len: usize, out: buf_u64, out_cap: usize), |params| {
    let field = fp(field, params)?;
    let mut result = [0; 65];
    core_ok(weights::weight_distribution(field, n, k, ins(generator, generator_len), result.get_mut(..out_cap.min(65)).unwrap_or_default()), params)?;
    // SAFETY: run checked out; caller guarantees out_cap writable entries.
    let dst = unsafe { core::slice::from_raw_parts_mut(out, out_cap) };
    for (i, slot) in dst.iter_mut().enumerate() { *slot = result.get(i).copied().unwrap_or(0); }
    Ok(())
});
export!("Krawtchouk value in signed high and unsigned low halves.", rm_finitefieldscodes_krawtchouk,
    (q: u32, n: u32, j: u32, x: u32, out: out_i128), |params| {
    let value = core_ok(weights::krawtchouk(q, n, j, x), params)?.into();
    // SAFETY: run checked the writable result.
    unsafe { put(out, Ok(value)) }
});
export!("Dual weight distribution; writes n+1 counts and zeros remaining capacity.", rm_finitefieldscodes_macwilliams,
    (q: u32, n: usize, k: u32, a: in_u64, a_len: usize, out: buf_u64, out_cap: usize), |params| {
    // SAFETY: run checked a; caller guarantees a_len readable entries.
    let a = unsafe { core::slice::from_raw_parts(a, a_len) };
    let mut result = [0; 65];
    core_ok(weights::macwilliams(q, n, k, a, result.get_mut(..out_cap.min(65)).unwrap_or_default()), params)?;
    // SAFETY: run checked out; caller guarantees out_cap writable entries.
    let dst = unsafe { core::slice::from_raw_parts_mut(out, out_cap) };
    for (i, slot) in dst.iter_mut().enumerate() { *slot = result.get(i).copied().unwrap_or(0); }
    Ok(())
});
macro_rules! poly2 {
    ($doc:literal, $name:ident, $f:path) => {
        export!($doc, $name, (field: u32, a: in_u32, a_len: usize, b: in_u32, b_len: usize,
            out: buf, out_cap: usize, out_len: out_usize), |params| {
            let field = fp(field, params)?;
            let (a, b, o) = (ins(a, a_len), ins(b, b_len), outs(out, out_cap));
            // SAFETY: out_len was checked and is writable.
            unsafe { count(out_len, $f(field, a, b, o), params) }
        });
    };
}
macro_rules! poly1 {
    ($doc:literal, $name:ident, $f:path) => {
        export!($doc, $name, (field: u32, a: in_u32, a_len: usize,
            out: buf, out_cap: usize, out_len: out_usize), |params| {
            let field = fp(field, params)?;
            let (a, o) = (ins(a, a_len), outs(out, out_cap));
            // SAFETY: out_len was checked and is writable.
            unsafe { count(out_len, $f(field, a, o), params) }
        });
    };
}
export!("Degree of a polynomial; found is 0 for the zero polynomial (dimensionless).", rm_finitefieldscodes_poly_degree,
    (a: in_u32, a_len: usize, out: out_usize, found: out_flag), |_params| {
    let d = poly::degree(ins(a, a_len));
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, Ok(d.unwrap_or(0)))? };
    // SAFETY: run checked found and the caller guarantees writable storage.
    unsafe { put(found, Ok(i32::from(d.is_some()))) }
});
poly2!(
    "Sum of polynomials over GF(p); `out_len` is the trimmed length.",
    rm_finitefieldscodes_poly_add,
    poly::add
);
poly2!(
    "Difference of polynomials over GF(p); `out_len` is the trimmed length.",
    rm_finitefieldscodes_poly_sub,
    poly::sub
);
poly2!(
    "Product of polynomials over GF(p); `out_len` is the trimmed length.",
    rm_finitefieldscodes_poly_mul,
    poly::mul
);
poly2!(
    "Remainder of a / b over GF(p); `out_len` is the trimmed length.",
    rm_finitefieldscodes_poly_rem,
    poly::rem
);
poly2!(
    "Monic greatest common divisor over GF(p); `out_len` is the trimmed length.",
    rm_finitefieldscodes_poly_gcd,
    poly::gcd
);
poly1!(
    "Monic scaling of a polynomial over GF(p); `out_len` is the trimmed length.",
    rm_finitefieldscodes_poly_monic,
    poly::monic
);
poly1!(
    "Derivative of a polynomial over GF(p); `out_len` is the trimmed length.",
    rm_finitefieldscodes_poly_derivative,
    poly::derivative
);
export!("Scale a polynomial by a constant over GF(p); `out_len` is the trimmed length.", rm_finitefieldscodes_poly_scale,
    (field: u32, a: in_u32, a_len: usize, c: u32, out: buf, out_cap: usize, out_len: out_usize), |params| {
    let field = fp(field, params)?;
    let (a, o) = (ins(a, a_len), outs(out, out_cap));
    // SAFETY: out_len was checked and is writable.
    unsafe { count(out_len, poly::scale(field, a, c, o), params) }
});
export!("Quotient and remainder of a / b over GF(p); lengths are trimmed.", rm_finitefieldscodes_poly_div_rem,
    (field: u32, a: in_u32, a_len: usize, b: in_u32, b_len: usize,
     q: buf, q_cap: usize, q_len: out_usize, r: buf, r_cap: usize, r_len: out_usize), |params| {
    let field = fp(field, params)?;
    let (a, b, qo, ro) = (ins(a, a_len), ins(b, b_len), outs(q, q_cap), outs(r, r_cap));
    let (qn, rn) = poly::div_rem(field, a, b, qo, ro).map_err(|e| fault_of(&e, params))?;
    // SAFETY: q_len was checked and is writable.
    unsafe { put(q_len, Ok(qn))? };
    // SAFETY: r_len was checked and is writable.
    unsafe { put(r_len, Ok(rn)) }
});
export!("Evaluate a polynomial at x over GF(p).", rm_finitefieldscodes_poly_eval,
    (field: u32, a: in_u32, a_len: usize, x: u32, out: out_u32), |params| {
    let field = fp(field, params)?;
    let v = poly::eval(field, ins(a, a_len), x);
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, v.map_err(|e| fault_of(&e, params))) }
});
export!("Product a * b modulo m over GF(p); `out_len` is the trimmed length.", rm_finitefieldscodes_poly_mul_mod,
    (field: u32, a: in_u32, a_len: usize, b: in_u32, b_len: usize, m: in_u32, m_len: usize,
     out: buf, out_cap: usize, out_len: out_usize), |params| {
    let field = fp(field, params)?;
    let (a, b, m, o) = (ins(a, a_len), ins(b, b_len), ins(m, m_len), outs(out, out_cap));
    // SAFETY: out_len was checked and is writable.
    unsafe { count(out_len, poly::mul_mod(field, a, b, m, o), params) }
});
export!("Power a^e modulo m over GF(p); `out_len` is the trimmed length.", rm_finitefieldscodes_poly_pow_mod,
    (field: u32, a: in_u32, a_len: usize, e: u64, m: in_u32, m_len: usize,
     out: buf, out_cap: usize, out_len: out_usize), |params| {
    let field = fp(field, params)?;
    let (a, m, o) = (ins(a, a_len), ins(m, m_len), outs(out, out_cap));
    // SAFETY: out_len was checked and is writable.
    unsafe { count(out_len, poly::pow_mod(field, a, e, m, o), params) }
});
fn core_ok<T>(r: Result<T, Error>, params: &[&[&str]]) -> Result<T, Fault> {
    r.map_err(|e| fault_of(&e, params))
}
export!("BCH generator polynomial bit mask of the narrow-sense code over GF(2^m); out is a bit mask (dimensionless).", rm_finitefieldscodes_bch_generator,
    (m: u32, prim: u32, t: u32, out: out_u64), |params| {
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(bch::bch_generator(m, prim, t), params)) }
});
export!("BCH message length k of the narrow-sense code; out is a count (dimensionless).", rm_finitefieldscodes_bch_dimension,
    (m: u32, prim: u32, t: u32, out: out_u32), |params| {
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(bch::bch_dimension(m, prim, t), params)) }
});
export!("Systematic BCH encoding of a message bit mask; out is a codeword bit mask (dimensionless).", rm_finitefieldscodes_bch_encode,
    (m: u32, prim: u32, t: u32, message: u64, out: out_u64), |params| {
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(bch::bch_encode(m, prim, t, message), params)) }
});
export!("The 2t syndromes of a received word; the first 2t entries of out are written (dimensionless).", rm_finitefieldscodes_bch_syndromes,
    (m: u32, prim: u32, t: u32, word: u64, out: buf, out_cap: usize), |params| {
    core_ok(bch::bch_syndromes(m, prim, t, word, outs(out, out_cap)), params)
});
export!("Both generators of the binary quadratic-residue code of length n (bit masks).", rm_finitefieldscodes_qr_generators,
    (n: u32, out: out_qr), |params| {
    let (g1, g2) = core_ok(bch::qr_generators(n), params)?;
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, Ok(RmFinitefieldscodesQrGenerators { g1, g2 })) }
});
export!("Systematic encoding with a cyclic generator bit mask; out is a codeword bit mask (dimensionless).", rm_finitefieldscodes_cyclic_encode,
    (n: u32, g: u64, message: u64, out: out_u64), |params| {
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(bch::cyclic_encode(n, g, message), params)) }
});
export!("Bounded-distance BCH decoding of a received word (bit masks and a count).", rm_finitefieldscodes_bch_decode,
    (m: u32, prim: u32, t: u32, word: u64, out: out_dec), |params| {
    let d = core_ok(bch_decode(m, prim, t, word), params)?;
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, Ok(RmFinitefieldscodesBinaryDecoded::from(d))) }
});
macro_rules! bound3 {
    ($doc:literal, $name:ident, $f:path) => {
        export!($doc, $name, (q: u32, n: u32, d: u32, out: out_u128), |params| {
            let v = core_ok($f(q, n, d), params)?.into();
            // SAFETY: run checked out and the caller guarantees writable storage.
            unsafe { put(out, Ok(v)) }
        });
    };
}
export!("Volume of a Hamming ball of radius r in the space of length n over q symbols (dimensionless count).", rm_finitefieldscodes_sphere_volume,
    (q: u32, n: u32, r: u32, out: out_u128), |params| {
    let v = core_ok(bounds::sphere_volume(q, n, r), params)?.into();
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, Ok(v)) }
});
bound3!(
    "Singleton upper bound on the number of codewords (dimensionless count).",
    rm_finitefieldscodes_singleton_bound,
    bounds::singleton_bound
);
bound3!(
    "Hamming upper bound on the number of codewords (dimensionless count).",
    rm_finitefieldscodes_hamming_bound,
    bounds::hamming_bound
);
bound3!(
    "Gilbert-Varshamov lower bound on the number of codewords (dimensionless count).",
    rm_finitefieldscodes_gilbert_varshamov_bound,
    bounds::gilbert_varshamov_bound
);
export!("Binary Plotkin upper bound on the number of codewords (dimensionless count).", rm_finitefieldscodes_plotkin_bound,
    (n: u32, d: u32, out: out_u128), |params| {
    let v = core_ok(bounds::plotkin_bound(n, d), params)?.into();
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, Ok(v)) }
});
export!("Griesmer lower bound on the length of a linear code (dimensionless count).", rm_finitefieldscodes_griesmer_length,
    (q: u32, k: u32, d: u64, out: out_u64), |params| {
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(bounds::griesmer_length(q, k, d), params)) }
});
export!("Hamming codeword bit mask with parity at power-of-two positions.", rm_finitefieldscodes_hamming_encode,
    (r: u32, message: u64, out: out_u64), |params| {
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(hamming::hamming_encode(r, message), params)) }
});
export!("Hamming syndrome as an unsigned integer.", rm_finitefieldscodes_hamming_syndrome,
    (r: u32, word: u64, out: out_u32), |params| {
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(hamming::hamming_syndrome(r, word), params)) }
});
export!("Hamming decoding with codeword, message and corrected bit count.", rm_finitefieldscodes_hamming_decode,
    (r: u32, word: u64, out: out_dec), |params| {
    let result = core_ok(hamming::hamming_decode(r, word), params).map(Into::into);
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, result) }
});
export!("Extended Hamming codeword bit mask with overall parity.", rm_finitefieldscodes_extended_hamming_encode,
    (r: u32, message: u64, out: out_u64), |params| {
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(hamming::extended_hamming_encode(r, message), params)) }
});
export!("Extended Hamming decoding, detecting double errors.", rm_finitefieldscodes_extended_hamming_decode,
    (r: u32, word: u64, out: out_dec), |params| {
    let result = core_ok(hamming::extended_hamming_decode(r, word), params).map(Into::into);
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, result) }
});
export!("Test irreducibility; f is lowest-degree-first coefficients, out is 0 or 1.", rm_finitefieldscodes_is_irreducible,
    (field: u32, f: in_u32, f_len: usize, out: out_flag), |params| {
    let field = fp(field, params)?;
    let result = core_ok(irreducible::is_irreducible(field, ins(f, f_len)), params).map(i32::from);
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, result) }
});
export!("Order of x modulo f over GF(field); f is lowest-degree-first coefficients.", rm_finitefieldscodes_order_of_x,
    (field: u32, f: in_u32, f_len: usize, out: out_u64), |params| {
    let field = fp(field, params)?;
    let result = core_ok(irreducible::order_of_x(field, ins(f, f_len)), params);
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, result) }
});
export!("Test primitivity; f is lowest-degree-first coefficients, out is 0 or 1.", rm_finitefieldscodes_is_primitive,
    (field: u32, f: in_u32, f_len: usize, out: out_flag), |params| {
    let field = fp(field, params)?;
    let result = core_ok(irreducible::is_primitive(field, ins(f, f_len)), params).map(i32::from);
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, result) }
});
export!("First monic irreducible of degree m; out holds coefficients, `out_len` the written count.", rm_finitefieldscodes_first_irreducible,
    (field: u32, m: usize, out: buf, out_cap: usize, out_len: out_usize), |params| {
    let field = fp(field, params)?;
    // SAFETY: run checked out_len and the caller guarantees writable storage.
    unsafe { count(out_len, irreducible::first_irreducible(field, m, outs(out, out_cap)), params) }
});
export!("First monic primitive of degree m; out holds coefficients, `out_len` the written count.", rm_finitefieldscodes_first_primitive,
    (field: u32, m: usize, out: buf, out_cap: usize, out_len: out_usize), |params| {
    let field = fp(field, params)?;
    // SAFETY: run checked out_len and the caller guarantees writable storage.
    unsafe { count(out_len, irreducible::first_primitive(field, m, outs(out, out_cap)), params) }
});
export!("Number of monic irreducibles of degree m, as low and high 64-bit halves.", rm_finitefieldscodes_count_irreducible,
    (field: u32, m: usize, out: out_u128), |params| {
    let field = fp(field, params)?;
    let result = core_ok(irreducible::count_irreducible(field, m), params).map(Into::into);
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, result) }
});
export!("Number of monic primitive polynomials of degree m.", rm_finitefieldscodes_count_primitive,
    (field: u32, m: usize, out: out_u64), |params| {
    let field = fp(field, params)?;
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(irreducible::count_primitive(field, m), params)) }
});
export!("Dimension of the binary Reed-Muller code RM(r,m), in bits.", rm_finitefieldscodes_rm_dimension,
    (r: u32, m: u32, out: out_u32), |params| {
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(reed_muller::rm_dimension(r, m), params)) }
});
export!("Reed-Muller generator bit masks; `rows_len` is the written count, unused rows are zero.", rm_finitefieldscodes_rm_generator,
    (r: u32, m: u32, rows: buf_u64, rows_cap: usize, rows_len: out_usize), |params| {
    // SAFETY: run checked rows; the caller guarantees rows_cap writable aligned elements.
    let rows = unsafe { core::slice::from_raw_parts_mut(rows, rows_cap) };
    // SAFETY: run checked rows_len and the caller guarantees writable storage.
    unsafe { count(rows_len, reed_muller::rm_generator(r, m, rows), params) }
});
export!("Reed-Muller encoding of message bits into a codeword bit mask.", rm_finitefieldscodes_rm_encode,
    (r: u32, m: u32, message: u64, out: out_u64), |params| {
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(reed_muller::rm_encode(r, m, message), params)) }
});
export!("Reed-Muller majority decoding with codeword, message and differing bit count.", rm_finitefieldscodes_rm_decode,
    (r: u32, m: u32, word: u64, out: out_dec), |params| {
    let result = core_ok(reed_muller::rm_decode(r, m, word), params).map(Into::into);
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, result) }
});
export!("First-order Reed-Muller maximum-likelihood decoding of a word bit mask.", rm_finitefieldscodes_rm1_decode_ml,
    (m: u32, word: u64, out: out_dec), |params| {
    let result = core_ok(reed_muller::rm1_decode_ml(m, word), params).map(Into::into);
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, result) }
});
export!("First-order soft decoding; soft contains 2^m signed integer samples, positive for bit zero.", rm_finitefieldscodes_rm1_decode_soft,
    (m: u32, soft: in_i32, soft_len: usize, out: out_dec), |params| {
    // SAFETY: run checked soft; the caller guarantees soft_len readable aligned elements.
    let soft = unsafe { core::slice::from_raw_parts(soft, soft_len) };
    let result = core_ok(reed_muller::rm1_decode_soft(m, soft), params).map(Into::into);
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, result) }
});
// Copy `data` into `out` for an in-place transform; `out` must hold at least `data.len()` values.
fn stage(data: &[u32], out: &mut [u32]) -> Result<(), Error> {
    let room = out.get_mut(..data.len()).ok_or(Error::BufferTooSmall {
        name: "out",
        needed: data.len(),
    })?;
    room.copy_from_slice(data);
    Ok(())
}
export!("Number-theoretic transform of `data` over GF(p) with a primitive root of unity; `out_len` is the length of the result (a count).", rm_finitefieldscodes_ntt,
    (field: u32, data: in_u32, data_len: usize, root: u32, out: buf, out_cap: usize, out_len: out_usize), |params| {
    let field = fp(field, params)?;
    let (d, o) = (ins(data, data_len), outs(out, out_cap));
    let result = stage(d, o).and_then(|()| {
        let w = o.get_mut(..d.len()).ok_or(Error::Overflow { reason: "length does not fit" })?;
        ntt::ntt(field, w, root).map(|()| d.len())
    });
    // SAFETY: out_len was checked and is writable.
    unsafe { count(out_len, result, params) }
});
export!("Inverse number-theoretic transform of `data` over GF(p); `out_len` is the length of the result (a count).", rm_finitefieldscodes_intt,
    (field: u32, data: in_u32, data_len: usize, root: u32, out: buf, out_cap: usize, out_len: out_usize), |params| {
    let field = fp(field, params)?;
    let (d, o) = (ins(data, data_len), outs(out, out_cap));
    let result = stage(d, o).and_then(|()| {
        let w = o.get_mut(..d.len()).ok_or(Error::Overflow { reason: "length does not fit" })?;
        ntt::intt(field, w, root).map(|()| d.len())
    });
    // SAFETY: out_len was checked and is writable.
    unsafe { count(out_len, result, params) }
});
export!("Exact product of two polynomials over GF(p) by the transform; `out` and `scratch` each need the next power of two at or above the product length; `out_len` is the product length.", rm_finitefieldscodes_convolve_mod,
    (field: u32, a: in_u32, a_len: usize, b: in_u32, b_len: usize,
     out: buf, out_cap: usize, scratch: buf, scratch_cap: usize, out_len: out_usize), |params| {
    let field = fp(field, params)?;
    let (a, b, o, s) = (ins(a, a_len), ins(b, b_len), outs(out, out_cap), outs(scratch, scratch_cap));
    // SAFETY: out_len was checked and is writable.
    unsafe { count(out_len, ntt::convolve_mod(field, a, b, o, s), params) }
});
export!("Root of unity of order `n` for the transform over GF(p); `out` is a field element.", rm_finitefieldscodes_ntt_root,
    (field: u32, n: usize, out: out_u32), |params| {
    let field = fp(field, params)?;
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, ntt::ntt_root(field, n).map_err(|e| fault_of(&e, params))) }
});
export!("Cyclic convolution of two equal-length power-of-two sequences over GF(p); `out` and `scratch` each need `a_len` values; `out_len` is `a_len` (a count).", rm_finitefieldscodes_convolve_cyclic_mod,
    (field: u32, a: in_u32, a_len: usize, b: in_u32, b_len: usize,
     out: buf, out_cap: usize, scratch: buf, scratch_cap: usize, out_len: out_usize), |params| {
    let field = fp(field, params)?;
    let (a, b, o, s) = (ins(a, a_len), ins(b, b_len), outs(out, out_cap), outs(scratch, scratch_cap));
    let result = ntt::convolve_cyclic_mod(field, a, b, o, s).map(|()| a.len());
    // SAFETY: out_len was checked and is writable.
    unsafe { count(out_len, result, params) }
});
// Gf2m exports: the field is the pair (m, polynomial); symbols are `uint16_t`, byte symbols `uint8_t`.
fn gf(m: usize, polynomial: u32, params: &[&[&str]]) -> Result<rs_gf2m::Gf2m, Fault> {
    rs_gf2m::Gf2m::new(m, polynomial).map_err(|e| fault_of(&e, params))
}
fn ins16<'a>(p: *const u16, n: usize) -> &'a [u16] {
    // SAFETY: `run` checked p; the C contract guarantees n readable aligned elements.
    unsafe { core::slice::from_raw_parts(p, n) }
}
fn outs16<'a>(p: *mut u16, n: usize) -> &'a mut [u16] {
    // SAFETY: `run` checked p; the C contract guarantees n writable aligned elements.
    unsafe { core::slice::from_raw_parts_mut(p, n) }
}
fn ins8<'a>(p: *const u8, n: usize) -> &'a [u8] {
    // SAFETY: `run` checked p; the C contract guarantees n readable elements.
    unsafe { core::slice::from_raw_parts(p, n) }
}
fn outs8<'a>(p: *mut u8, n: usize) -> &'a mut [u8] {
    // SAFETY: `run` checked p; the C contract guarantees n writable elements.
    unsafe { core::slice::from_raw_parts_mut(p, n) }
}
fn ins_sz<'a>(p: *const usize, n: usize) -> &'a [usize] {
    // SAFETY: `run` checked p; the C contract guarantees n readable aligned elements.
    unsafe { core::slice::from_raw_parts(p, n) }
}
export!("Sum of two symbols of GF(2^m) (bitwise exclusive or); `out` is a symbol.", rm_finitefieldscodes_gf2m_add,
    (m: usize, polynomial: u32, a: u16, b: u16, out: out_u16), |params| {
    let f = gf(m, polynomial, params)?;
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(f.add(a, b), params)) }
});
export!("Product of two symbols of GF(2^m) modulo the field polynomial; `out` is a symbol.", rm_finitefieldscodes_gf2m_mul,
    (m: usize, polynomial: u32, a: u16, b: u16, out: out_u16), |params| {
    let f = gf(m, polynomial, params)?;
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(f.mul(a, b), params)) }
});
export!("Power `a^e` in GF(2^m); `out` is a symbol.", rm_finitefieldscodes_gf2m_pow,
    (m: usize, polynomial: u32, a: u16, e: u64, out: out_u16), |params| {
    let f = gf(m, polynomial, params)?;
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(f.pow(a, e), params)) }
});
export!("Inverse of a non-zero symbol of GF(2^m); `out` is a symbol.", rm_finitefieldscodes_gf2m_inv,
    (m: usize, polynomial: u32, a: u16, out: out_u16), |params| {
    let f = gf(m, polynomial, params)?;
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(f.inv(a), params)) }
});
export!("Fill the exponent and logarithm tables of GF(2^m); each table needs 2^m entries.", rm_finitefieldscodes_gf2m_fill_tables,
    (m: usize, polynomial: u32, exp: buf_u16, exp_cap: usize, log: buf_u16, log_cap: usize), |params| {
    let f = gf(m, polynomial, params)?;
    core_ok(f.fill_tables(outs16(exp, exp_cap), outs16(log, log_cap)), params)
});
export!("Product of two symbols by the tables of `gf2m_fill_tables`; `out` is a symbol.", rm_finitefieldscodes_gf2m_mul_tables,
    (m: usize, polynomial: u32, exp: in_u16, exp_len: usize, log: in_u16, log_len: usize, a: u16, b: u16, out: out_u16), |params| {
    let f = gf(m, polynomial, params)?;
    // SAFETY: run checked out and the caller guarantees writable storage.
    unsafe { put(out, core_ok(f.mul_tables(ins16(exp, exp_len), ins16(log, log_len), a, b), params)) }
});
export!("Generator polynomial of a Reed-Solomon code over GF(2^m), lowest power first; `out_len` is the coefficient count.", rm_finitefieldscodes_rs2m_generator,
    (m: usize, polynomial: u32, parity: usize, first_root: usize, out: buf_u16, out_cap: usize, out_len: out_usize), |params| {
    let f = gf(m, polynomial, params)?;
    // SAFETY: run checked the writable count.
    unsafe { count(out_len, rs_gf2m::rs2m_generator(f, parity, first_root, outs16(out, out_cap)), params) }
});
export!("Systematic Reed-Solomon encoding over GF(2^m); the word has n symbols, parity first; `scratch` needs 2(n-k)+1 entries.", rm_finitefieldscodes_rs2m_encode,
    (m: usize, polynomial: u32, n: usize, k: usize, first_root: usize, message: in_u16, message_len: usize, out: buf_u16, out_cap: usize, scratch: buf_u16, scratch_cap: usize), |params| {
    let f = gf(m, polynomial, params)?;
    core_ok(rs_gf2m::rs2m_encode(f, n, k, first_root, ins16(message, message_len), outs16(out, out_cap), outs16(scratch, scratch_cap)), params)
});
export!("The n-k syndromes of a word over GF(2^m).", rm_finitefieldscodes_rs2m_syndromes,
    (m: usize, polynomial: u32, n: usize, k: usize, first_root: usize, word: in_u16, word_len: usize, out: buf_u16, out_cap: usize), |params| {
    let f = gf(m, polynomial, params)?;
    core_ok(rs_gf2m::rs2m_syndromes(f, n, k, first_root, ins16(word, word_len), outs16(out, out_cap)), params)
});
export!("Reed-Solomon decoding over GF(2^m) with errors and known erasure positions; `scratch` needs 8(n-k+1) entries; `out_errors` counts corrected symbols.", rm_finitefieldscodes_rs2m_decode,
    (m: usize, polynomial: u32, n: usize, k: usize, first_root: usize, word: in_u16, word_len: usize, erasures: in_usize, erasures_len: usize, out: buf_u16, out_cap: usize, scratch: buf_u16, scratch_cap: usize, out_errors: out_usize), |params| {
    let f = gf(m, polynomial, params)?;
    // SAFETY: run checked the writable error count.
    unsafe { count(out_errors, rs_gf2m::rs2m_decode(f, n, k, first_root, ins16(word, word_len), ins_sz(erasures, erasures_len), outs16(out, out_cap), outs16(scratch, scratch_cap)), params) }
});
export!("Systematic Reed-Solomon encoding over GF(2^8) on bytes; `scratch` needs 2(n-k)+1 entries.", rm_finitefieldscodes_rs2m_encode_bytes,
    (m: usize, polynomial: u32, n: usize, k: usize, first_root: usize, message: in_u8, message_len: usize, out: buf_u8, out_cap: usize, scratch: buf_u16, scratch_cap: usize), |params| {
    let f = gf(m, polynomial, params)?;
    core_ok(rs_gf2m::rs2m_encode_bytes(f, n, k, first_root, ins8(message, message_len), outs8(out, out_cap), outs16(scratch, scratch_cap)), params)
});
export!("The n-k syndromes of a byte word over GF(2^8).", rm_finitefieldscodes_rs2m_syndromes_bytes,
    (m: usize, polynomial: u32, n: usize, k: usize, first_root: usize, word: in_u8, word_len: usize, out: buf_u16, out_cap: usize), |params| {
    let f = gf(m, polynomial, params)?;
    core_ok(rs_gf2m::rs2m_syndromes_bytes(f, n, k, first_root, ins8(word, word_len), outs16(out, out_cap)), params)
});
export!("Reed-Solomon decoding on bytes over GF(2^8) with erasure positions; `scratch` needs 8(n-k+1) entries; `out_errors` counts corrected symbols.", rm_finitefieldscodes_rs2m_decode_bytes,
    (m: usize, polynomial: u32, n: usize, k: usize, first_root: usize, word: in_u8, word_len: usize, erasures: in_usize, erasures_len: usize, out: buf_u8, out_cap: usize, scratch: buf_u16, scratch_cap: usize, out_errors: out_usize), |params| {
    let f = gf(m, polynomial, params)?;
    // SAFETY: run checked the writable error count.
    unsafe { count(out_errors, rs_gf2m::rs2m_decode_bytes(f, n, k, first_root, ins8(word, word_len), ins_sz(erasures, erasures_len), outs8(out, out_cap), outs16(scratch, scratch_cap)), params) }
});
#[cfg(test)]
mod bch_tests {
    use super::*;
    use core::{
        mem::{offset_of, size_of},
        ptr::{from_mut, null_mut},
        str::FromStr,
    };
    type Detail = RmFinitefieldscodesErrorDetail;
    type F = unsafe extern "C" fn(u32, u32, u32, *mut RmFinitefieldscodesU128, *mut Detail) -> i32;
    /// First fixture row of `function` that succeeds (or fails): (args, error, out).
    fn first(function: &str, fail: bool) -> (&'static str, &'static str, &'static str) {
        let files = [
            include_str!("../../tests/fixtures/values.tsv"),
            include_str!("../../tests/data/qr_codes.tsv"),
        ];
        files
            .iter()
            .flat_map(|f| f.lines())
            .find_map(|l| {
                let mut c = l.split('\t');
                let (name, _, args, err, out) =
                    (c.next()?, c.next()?, c.next()?, c.next()?, c.next()?);
                (name == function && (err != "-") == fail).then_some((args, err, out))
            })
            .unwrap_or_default()
    }
    fn kv<T: FromStr + Default>(s: &str, key: &str) -> T {
        s.split(';')
            .find_map(|p| p.strip_prefix(key)?.strip_prefix('='))
            .and_then(|v| v.parse().ok())
            .unwrap_or_default()
    }
    fn mpt(a: &str) -> (u32, u32, u32) {
        (kv(a, "m"), kv(a, "prim"), kv(a, "t"))
    }
    fn field_of(d: &Detail) -> Vec<u8> {
        d.field
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c.to_ne_bytes()[0])
            .collect()
    }
    fn reason_len(d: &Detail) -> usize {
        d.reason.iter().take_while(|&&c| c != 0).count()
    }
    #[test]
    fn values_match_fixtures() {
        let mut det = Detail {
            code: 99,
            ..Detail::default()
        };
        let (a, _, o) = first("bch::bch_generator", false);
        let (m, p, t) = mpt(a);
        let mut v = 0_u64;
        // SAFETY: outputs are valid and distinct.
        let c = unsafe { rm_finitefieldscodes_bch_generator(m, p, t, &raw mut v, &raw mut det) };
        assert_eq!((c, v, det), (0, kv(o, "value"), Detail::default()));
        let (a, _, o) = first("bch::bch_dimension", false);
        let (m, p, t) = mpt(a);
        let mut k = 0_u32;
        // SAFETY: outputs are valid and distinct.
        let c = unsafe { rm_finitefieldscodes_bch_dimension(m, p, t, &raw mut k, null_mut()) };
        assert_eq!((c, k), (0, kv(o, "value")));
        let (a, _, o) = first("bch::bch_encode", false);
        let (m, p, t) = mpt(a);
        let w = kv(a, "message");
        // SAFETY: outputs are valid and distinct.
        let c = unsafe { rm_finitefieldscodes_bch_encode(m, p, t, w, &raw mut v, null_mut()) };
        assert_eq!((c, v), (0, kv(o, "value")));
        let (a, _, o) = first("bch::bch_syndromes", false);
        let (m, p, t) = mpt(a);
        let w = kv(a, "word");
        let mut s = [u32::MAX; 8];
        // SAFETY: outputs are valid and distinct.
        let c = unsafe {
            rm_finitefieldscodes_bch_syndromes(m, p, t, w, s.as_mut_ptr(), 8, null_mut())
        };
        let n = usize::try_from(2 * t).unwrap_or_default();
        let list = s
            .get(..n)
            .unwrap_or_default()
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!((c, format!("out=[{list}]")), (0, o.to_string()));
    }
    #[test]
    fn qr_cyclic_decode_match_fixtures() {
        let mut v = 0_u64;
        let (a, _, o) = first("bch::qr_generators", false);
        let mut q = RmFinitefieldscodesQrGenerators::default();
        // SAFETY: outputs are valid and distinct.
        let c = unsafe { rm_finitefieldscodes_qr_generators(kv(a, "n"), &raw mut q, null_mut()) };
        assert_eq!((c, q.g1, q.g2), (0, kv(o, "g1"), kv(o, "g2")));
        let (a, _, o) = first("bch::cyclic_encode", false);
        let (n, g, w) = (kv(a, "n"), kv(a, "g"), kv(a, "message"));
        // SAFETY: outputs are valid and distinct.
        let c = unsafe { rm_finitefieldscodes_cyclic_encode(n, g, w, &raw mut v, null_mut()) };
        assert_eq!((c, v), (0, kv(o, "value")));
        let (a, _, o) = first("bch_decode::bch_decode", false);
        let (m, p, t) = mpt(a);
        let w = kv(a, "word");
        let mut dec = RmFinitefieldscodesBinaryDecoded::default();
        // SAFETY: outputs are valid and distinct.
        let c = unsafe { rm_finitefieldscodes_bch_decode(m, p, t, w, &raw mut dec, null_mut()) };
        assert_eq!(
            (c, dec.codeword, dec.message, dec.errors),
            (0, kv(o, "codeword"), kv(o, "message"), kv(o, "errors"))
        );
    }
    #[test]
    fn bounds_match_fixtures() {
        let mut v = RmFinitefieldscodesU128::default();
        let want = |o: &str| RmFinitefieldscodesU128::from(kv::<u128>(o, "value"));
        let four: [(&str, F, &str); 4] = [
            ("sphere_volume", rm_finitefieldscodes_sphere_volume, "r"),
            ("singleton_bound", rm_finitefieldscodes_singleton_bound, "d"),
            ("hamming_bound", rm_finitefieldscodes_hamming_bound, "d"),
            (
                "gilbert_varshamov_bound",
                rm_finitefieldscodes_gilbert_varshamov_bound,
                "d",
            ),
        ];
        for (name, f, key) in four {
            let (a, _, o) = first(&format!("bounds::{name}"), false);
            v = RmFinitefieldscodesU128::default();
            // SAFETY: outputs are valid and distinct.
            let c = unsafe { f(kv(a, "q"), kv(a, "n"), kv(a, key), &raw mut v, null_mut()) };
            assert_eq!((c, v), (0, want(o)));
        }
        let (a, _, o) = first("bounds::plotkin_bound", false);
        // SAFETY: outputs are valid and distinct.
        let c = unsafe {
            rm_finitefieldscodes_plotkin_bound(kv(a, "n"), kv(a, "d"), &raw mut v, null_mut())
        };
        assert_eq!((c, v), (0, want(o)));
        let (a, _, o) = first("bounds::griesmer_length", false);
        let (q, k, d) = (kv(a, "q"), kv(a, "k"), kv(a, "d"));
        let mut g = 0_u64;
        // SAFETY: outputs are valid and distinct.
        let c = unsafe { rm_finitefieldscodes_griesmer_length(q, k, d, &raw mut g, null_mut()) };
        assert_eq!((c, g), (0, kv(o, "value")));
        let big = RmFinitefieldscodesU128::from(u128::MAX);
        assert_eq!((big.lo, big.hi), (u64::MAX, u64::MAX));
    }
    #[test]
    fn error_cases_leave_output_unchanged() {
        let mut det = Detail::default();
        let (a, e, _) = first("bch::bch_generator", true);
        let (m, p, t) = mpt(a);
        let mut v = 77_u64;
        // SAFETY: outputs are valid and distinct.
        let c = unsafe { rm_finitefieldscodes_bch_generator(m, p, t, &raw mut v, &raw mut det) };
        assert_eq!(e, "InvalidInput:m");
        assert_eq!(
            (c, det.code, v, field_of(&det)),
            (257, 257, 77, b"m".to_vec())
        );
        assert!(reason_len(&det) > 0);
        let (a, e, _) = first("bch_decode::bch_decode", true);
        let (m, p, t) = mpt(a);
        let w = kv(a, "word");
        let same = RmFinitefieldscodesBinaryDecoded {
            codeword: 5,
            message: 6,
            errors: 7,
        };
        let mut dec = same;
        // SAFETY: outputs are valid and distinct.
        let c = unsafe { rm_finitefieldscodes_bch_decode(m, p, t, w, &raw mut dec, &raw mut det) };
        assert_eq!(e, "DecodingFailure");
        assert_eq!((c, det.code, field_of(&det)), (6, 6, Vec::new()));
        assert_eq!(dec, same);
        assert!(reason_len(&det) > 0);
        let (a, e, _) = first("bounds::sphere_volume", true);
        let (q, n, r) = (kv(a, "q"), kv(a, "n"), kv(a, "r"));
        let mut big = RmFinitefieldscodesU128 { lo: 1, hi: 2 };
        // SAFETY: outputs are valid and distinct.
        let c = unsafe { rm_finitefieldscodes_sphere_volume(q, n, r, &raw mut big, &raw mut det) };
        assert_eq!(e, "Overflow");
        assert_eq!(
            (c, det.code, field_of(&det), big),
            (5, 5, Vec::new(), RmFinitefieldscodesU128 { lo: 1, hi: 2 })
        );
        assert!(reason_len(&det) > 0);
    }
    // Each null `out` gives the code of its position; the name is the C argument.
    macro_rules! nul {
        ($det:ident, $f:ident, ($($a:expr),*), $pos:literal) => {{
            // SAFETY: the null output is checked before any use.
            let c = unsafe { $f($($a,)* null_mut(), from_mut(&mut $det)) };
            assert_eq!((c, $det.code, field_of(&$det)), (($pos + 1) * 256 + 7, c, b"out".to_vec()));
            // SAFETY: a null detail is allowed.
            let c2 = unsafe { $f($($a,)* null_mut(), null_mut()) };
            assert_eq!(c2, c);
        }};
    }
    #[test]
    fn null_out_bch() {
        let mut det = Detail::default();
        nul!(det, rm_finitefieldscodes_bch_generator, (0, 0, 0), 3);
        nul!(det, rm_finitefieldscodes_bch_dimension, (0, 0, 0), 3);
        nul!(det, rm_finitefieldscodes_bch_encode, (0, 0, 0, 0), 4);
        nul!(det, rm_finitefieldscodes_qr_generators, (0), 1);
        nul!(det, rm_finitefieldscodes_cyclic_encode, (0, 0, 0), 3);
        nul!(det, rm_finitefieldscodes_bch_decode, (0, 0, 0, 0), 4);
        // SAFETY: the null output is checked before any use.
        let c = unsafe {
            rm_finitefieldscodes_bch_syndromes(0, 0, 0, 0, null_mut(), 0, from_mut(&mut det))
        };
        assert_eq!(
            (c, det.code, field_of(&det)),
            (5 * 256 + 7, c, b"out".to_vec())
        );
    }
    #[test]
    fn null_out_bounds() {
        let mut det = Detail::default();
        nul!(det, rm_finitefieldscodes_sphere_volume, (0, 0, 0), 3);
        nul!(det, rm_finitefieldscodes_singleton_bound, (0, 0, 0), 3);
        nul!(det, rm_finitefieldscodes_hamming_bound, (0, 0, 0), 3);
        nul!(
            det,
            rm_finitefieldscodes_gilbert_varshamov_bound,
            (0, 0, 0),
            3
        );
        nul!(det, rm_finitefieldscodes_plotkin_bound, (0, 0), 2);
        nul!(det, rm_finitefieldscodes_griesmer_length, (0, 0, 0), 3);
    }
    #[test]
    fn result_struct_layout() {
        assert_eq!(size_of::<RmFinitefieldscodesU128>(), 16);
        assert_eq!(offset_of!(RmFinitefieldscodesU128, hi), 8);
        assert_eq!(size_of::<RmFinitefieldscodesQrGenerators>(), 16);
        assert_eq!(offset_of!(RmFinitefieldscodesQrGenerators, g2), 8);
        assert_eq!(size_of::<RmFinitefieldscodesBinaryDecoded>(), 24);
        assert_eq!(offset_of!(RmFinitefieldscodesBinaryDecoded, message), 8);
        assert_eq!(offset_of!(RmFinitefieldscodesBinaryDecoded, errors), 16);
    }
}
#[cfg(test)]
mod poly_tests {
    use super::*;
    use core::{
        mem::size_of,
        ptr::{null, null_mut},
    };
    const A: [u32; 3] = [1, 0, 1];
    const B: [u32; 2] = [1, 1];
    #[test]
    fn values_match_core() {
        assert!(Fp::new(5).is_ok());
        let Ok(f) = Fp::new(5) else { return };
        let mut o = [9_u32; 4];
        let mut n = 0_usize;
        let mut c = [0_u32; 4];
        let want = poly::add(f, &A, &B, &mut c);
        // SAFETY: all pointers are valid and distinct.
        let code = unsafe {
            rm_finitefieldscodes_poly_add(
                5,
                A.as_ptr(),
                3,
                B.as_ptr(),
                2,
                o.as_mut_ptr(),
                4,
                &raw mut n,
                null_mut(),
            )
        };
        assert_eq!((code, Ok(n)), (0, want));
        assert_eq!(o, c);
        let mut q = [0_u32; 4];
        let (mut qn, mut r, mut rn) = (0_usize, [0_u32; 4], 0_usize);
        // SAFETY: all pointers are valid and distinct.
        let code = unsafe {
            rm_finitefieldscodes_poly_div_rem(
                5,
                A.as_ptr(),
                3,
                B.as_ptr(),
                2,
                q.as_mut_ptr(),
                4,
                &raw mut qn,
                r.as_mut_ptr(),
                4,
                &raw mut rn,
                null_mut(),
            )
        };
        let (mut cq, mut cr) = ([0_u32; 4], [0_u32; 4]);
        assert_eq!(
            (code, Ok((qn, rn))),
            (0, poly::div_rem(f, &A, &B, &mut cq, &mut cr))
        );
        assert_eq!((q, r), (cq, cr));
        let (mut d, mut found) = (7_usize, 7_i32);
        // SAFETY: all pointers are valid and distinct.
        let code = unsafe {
            rm_finitefieldscodes_poly_degree(A.as_ptr(), 3, &raw mut d, &raw mut found, null_mut())
        };
        assert_eq!((code, d, found), (0, 2, 1));
        let mut v = 0_u32;
        // SAFETY: all pointers are valid and distinct.
        let code =
            unsafe { rm_finitefieldscodes_poly_eval(5, A.as_ptr(), 3, 2, &raw mut v, null_mut()) };
        assert_eq!((code, Ok(v)), (0, poly::eval(f, &A, 2)));
        let mut p = [0_u32; 4];
        // SAFETY: all pointers are valid and distinct.
        let code = unsafe {
            rm_finitefieldscodes_poly_pow_mod(
                5,
                B.as_ptr(),
                2,
                3,
                A.as_ptr(),
                3,
                p.as_mut_ptr(),
                4,
                &raw mut n,
                null_mut(),
            )
        };
        let mut cp = [0_u32; 4];
        assert_eq!((code, Ok(n)), (0, poly::pow_mod(f, &B, 3, &A, &mut cp)));
        assert_eq!(p, cp);
    }
    #[test]
    fn error_null_and_detail() {
        let mut o = [9_u32; 4];
        let mut n = 5_usize;
        let mut d = RmFinitefieldscodesErrorDetail::default();
        let zero = [0_u32; 1];
        // SAFETY: pointers are valid; the zero divisor is rejected by the core.
        let code = unsafe {
            rm_finitefieldscodes_poly_rem(
                5,
                A.as_ptr(),
                3,
                zero.as_ptr(),
                1,
                o.as_mut_ptr(),
                4,
                &raw mut n,
                &raw mut d,
            )
        };
        assert_eq!(code, 4 * 256 + 1);
        assert_eq!((o, n, d.code), ([9; 4], 5, code));
        assert_eq!(d.field[0], 98);
        // SAFETY: a null out is checked first.
        let code = unsafe {
            rm_finitefieldscodes_poly_rem(
                5,
                A.as_ptr(),
                3,
                B.as_ptr(),
                2,
                null_mut(),
                4,
                &raw mut n,
                &raw mut d,
            )
        };
        assert_eq!(code, 6 * 256 + RM_FINITEFIELDSCODES_NULL_POINTER);
        // SAFETY: a null detail is allowed.
        let code = unsafe {
            rm_finitefieldscodes_poly_mul(
                5,
                null(),
                3,
                B.as_ptr(),
                2,
                o.as_mut_ptr(),
                4,
                &raw mut n,
                null_mut(),
            )
        };
        assert_eq!(code, 2 * 256 + RM_FINITEFIELDSCODES_NULL_POINTER);
        assert_eq!((o, n), ([9; 4], 5));
        assert_eq!(size_of::<usize>(), size_of::<*mut usize>());
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use RmFinitefieldscodesErrorDetail as Detail;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    fn c_text<const N: usize>(value: &[c_char; N]) -> &[u8] {
        assert!(value.contains(&0));
        // SAFETY: the array has a terminator and is readable for its entire length.
        unsafe { CStr::from_ptr(value.as_ptr()) }.to_bytes()
    }
    #[test]
    fn fixture_values_and_success_detail() {
        for row in include_str!("../../tests/fixtures/values.tsv").lines() {
            let mut cols = row.split('\t');
            if cols.next() != Some("field::is_prime") {
                continue;
            }
            let _ = cols.next();
            let n: u32 = cols
                .next()
                .and_then(|s| s.strip_prefix("n="))
                .and_then(|s| s.parse().ok())
                .unwrap_or_default();
            let mut out = 99;
            let mut detail = fault_of(&Error::NoInverse, &[]).detail();
            // SAFETY: both outputs are valid, aligned, distinct writable objects.
            let code = unsafe { rm_finitefieldscodes_is_prime(n, &raw mut out, &raw mut detail) };
            assert_eq!(code, 0);
            assert_eq!(out, u32::from(ricemath_finite_fields_codes::is_prime(n)));
            assert_eq!(detail, Detail::default());
        }
    }
    #[test]
    fn null_output_and_optional_detail() {
        let mut detail = Detail::default();
        // SAFETY: a null output is checked before use and detail is writable.
        let code = unsafe { rm_finitefieldscodes_is_prime(2, ptr::null_mut(), &raw mut detail) };
        assert_eq!(code, RM_FINITEFIELDSCODES_NULL_POINTER + 512);
        assert_eq!(detail.code, code);
        assert_eq!(c_text(&detail.field), b"out");
        assert_eq!(c_text(&detail.reason), b"the pointer is null");
        // SAFETY: null pointers are explicitly accepted or rejected by the boundary.
        let without_detail =
            unsafe { rm_finitefieldscodes_is_prime(2, ptr::null_mut(), ptr::null_mut()) };
        assert_eq!(without_detail, code);
        let mut out = 99;
        // SAFETY: output is writable and null detail is allowed.
        let success = unsafe { rm_finitefieldscodes_is_prime(2, &raw mut out, ptr::null_mut()) };
        assert_eq!(success, 0);
        assert_eq!(out, 1);
    }
    #[test]
    fn error_mapping_and_preserved_output() {
        let e = Error::InvalidInput {
            name: "n",
            reason: "test error",
        };
        let mut out = 99_u32;
        let mut detail = Detail::default();
        // SAFETY: outputs are writable; the failed result must not touch out.
        let result = unsafe { put(&raw mut out, Err::<u32, _>(fault_of(&e, &[&["n"], &[]]))) };
        // SAFETY: detail is writable.
        assert_eq!(unsafe { finish(result, &raw mut detail) }, 257);
        assert_eq!(out, 99);
        assert_eq!(c_text(&detail.field), b"n");
        assert_eq!(c_text(&detail.reason), b"test error");
        let e = Error::BufferTooSmall {
            name: "out",
            needed: 65,
        };
        let d = fault_of(&e, &[&[], &["out"]]).detail();
        assert_eq!((d.code, d.set, d.expected), (514, 1, 65));
    }
    #[test]
    fn fixed_functions_and_diagnostic_edges() {
        assert_eq!(rm_finitefieldscodes_error_kind(519), 7);
        // SAFETY: the fixed functions return static null-terminated strings.
        let kind = unsafe { CStr::from_ptr(rm_finitefieldscodes_error_kind_name(519)) };
        assert_eq!(kind, c"null_pointer");
        // SAFETY: version points to static null-terminated bytes.
        let version = unsafe { CStr::from_ptr(rm_finitefieldscodes_version()) };
        assert_eq!(version.to_bytes(), env!("CARGO_PKG_VERSION").as_bytes());
        let mut bytes = [0; 4];
        text(&mut bytes, "éé");
        assert_eq!(c_text(&bytes), "é".as_bytes());
        let result = run(&[("first", true), ("second", true)], || Ok(()));
        let detail = result.err().map(|fault| fault.detail()).unwrap_or_default();
        assert_eq!(detail.code, 263);
        assert_eq!(c_text(&detail.field), b"first");
        for (e, kind) in [
            (Error::NoInverse, 3),
            (Error::NoValue { reason: "none" }, 4),
            (Error::Overflow { reason: "large" }, 5),
            (Error::DecodingFailure, 6),
        ] {
            assert_eq!(error_code(&e, &[]), kind);
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn caught_panic() {
        let result: Result<(), Fault> = run(&[], || std::panic::panic_any("boundary test"));
        let d = result.err().map(|fault| fault.detail()).unwrap_or_default();
        assert_eq!(d.code, RM_FINITEFIELDSCODES_PANIC);
        assert_eq!(c_text(&d.reason), b"the library had an internal error");
    }
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<Detail>(), 208);
        macro_rules! offset { ($($field:ident = $value:literal),*) => { $(assert_eq!(offset_of!(Detail, $field), $value);)* }; }
        offset!(code = 0, set = 4, expected = 8, found = 16, index = 24);
        offset!(
            expected_value = 32,
            found_value = 40,
            field = 48,
            reason = 80
        );
    }
    fn row(function: &str) -> &'static str {
        let found = [
            include_str!("../../tests/fixtures/values.tsv"),
            include_str!("../../tests/data/rm1_ml.tsv"),
            include_str!("../../tests/data/poly_counts.tsv"),
            include_str!("../../tests/data/rs_erasures.tsv"),
        ]
        .iter()
        .flat_map(|s| s.lines())
        .find_map(|line| {
            let mut cols = line.split('\t');
            let name = cols.next()?;
            let _ = cols.next()?;
            let args = cols.next()?;
            (name == function
                && cols.next()? == "-"
                && !(function == "rs_decode::rs_decode_erasures" && args.contains("erasures=[]")))
            .then_some(args)
        });
        assert!(found.is_some(), "missing fixture for {function}");
        found.unwrap_or_default()
    }
    fn arg<T: core::str::FromStr + Default>(args: &str, key: &str) -> T {
        let value = args
            .split(';')
            .find_map(|s| s.strip_prefix(key)?.strip_prefix('='))
            .and_then(|s| s.parse().ok());
        assert!(value.is_some(), "missing argument {key}");
        value.unwrap_or_default()
    }
    fn list<T: core::str::FromStr>(args: &str, key: &str) -> Vec<T> {
        args.split(';')
            .find_map(|s| s.strip_prefix(key)?.strip_prefix("=[")?.strip_suffix(']'))
            .unwrap_or_default()
            .split(',')
            .filter_map(|s| s.parse().ok())
            .collect()
    }
    macro_rules! value {
        ($c:ident; $core:path; $ty:ty; $fixture:literal; ($($key:literal),*)) => {{
            let a = row($fixture);
            let mut out = <$ty>::default();
            let mut detail = fault_of(&Error::NoInverse, &[]).detail();
            // SAFETY: outputs are valid, aligned and distinct.
            let code = unsafe { $c($(arg(a, $key),)* &raw mut out, &raw mut detail) };
            let expected = $core($(arg(a, $key)),*).map(<$ty>::from);
            assert!(expected.is_ok());
            assert_eq!((code, Ok(out), detail), (0, expected, Detail::default()));
        }};
    }
    #[test]
    fn hamming_and_rm_values_match_core() {
        value!(rm_finitefieldscodes_hamming_encode; hamming::hamming_encode; u64; "hamming::hamming_encode"; ("r", "message"));
        value!(rm_finitefieldscodes_hamming_syndrome; hamming::hamming_syndrome; u32; "hamming::hamming_syndrome"; ("r", "word"));
        value!(rm_finitefieldscodes_hamming_decode; hamming::hamming_decode; RmFinitefieldscodesBinaryDecoded; "hamming::hamming_decode"; ("r", "word"));
        value!(rm_finitefieldscodes_extended_hamming_encode; hamming::extended_hamming_encode; u64; "hamming::extended_hamming_encode"; ("r", "message"));
        value!(rm_finitefieldscodes_extended_hamming_decode; hamming::extended_hamming_decode; RmFinitefieldscodesBinaryDecoded; "hamming::extended_hamming_decode"; ("r", "word"));
        value!(rm_finitefieldscodes_rm_dimension; reed_muller::rm_dimension; u32; "reed_muller::rm_dimension"; ("r", "m"));
        value!(rm_finitefieldscodes_rm_encode; reed_muller::rm_encode; u64; "reed_muller::rm_encode"; ("r", "m", "message"));
        value!(rm_finitefieldscodes_rm_decode; reed_muller::rm_decode; RmFinitefieldscodesBinaryDecoded; "reed_muller::rm_decode"; ("r", "m", "word"));
        value!(rm_finitefieldscodes_rm1_decode_ml; reed_muller::rm1_decode_ml; RmFinitefieldscodesBinaryDecoded; "reed_muller::rm1_decode_ml"; ("m", "word"));
    }
    #[test]
    fn irreducible_values_match_core() {
        macro_rules! polynomial {
            ($name:ident, $c:ident, $ty:ty) => {{
                let a = row(concat!("irreducible::", stringify!($name)));
                let p = arg(a, "p");
                let field = Fp::new(p);
                assert!(field.is_ok());
                let Ok(field) = field else { return };
                let f = list::<u32>(a, "f");
                let mut out = <$ty>::default();
                // SAFETY: the input slice and output are valid and distinct.
                let code = unsafe { $c(p, f.as_ptr(), f.len(), &raw mut out, ptr::null_mut()) };
                assert_eq!(
                    (code, Ok(out)),
                    (0, irreducible::$name(field, &f).map(<$ty>::from))
                );
            }};
        }
        polynomial!(is_irreducible, rm_finitefieldscodes_is_irreducible, i32);
        polynomial!(order_of_x, rm_finitefieldscodes_order_of_x, u64);
        polynomial!(is_primitive, rm_finitefieldscodes_is_primitive, i32);
        macro_rules! degree {
            ($name:ident, $c:ident, $ty:ty) => {{
                let a = row(concat!("irreducible::", stringify!($name)));
                let (p, m) = (arg(a, "p"), arg(a, "m"));
                let Ok(field) = Fp::new(p) else { return };
                let mut out = <$ty>::default();
                // SAFETY: output is valid and null detail is allowed.
                let code = unsafe { $c(p, m, &raw mut out, ptr::null_mut()) };
                let expected = irreducible::$name(field, m).map(<$ty>::from);
                assert!(expected.is_ok());
                assert_eq!((code, Ok(out)), (0, expected));
            }};
        }
        degree!(
            count_irreducible,
            rm_finitefieldscodes_count_irreducible,
            RmFinitefieldscodesU128
        );
        degree!(count_primitive, rm_finitefieldscodes_count_primitive, u64);
    }
    #[test]
    fn buffers_and_soft_match_core() {
        macro_rules! search {
            ($name:ident, $c:ident) => {{
                let a = row(concat!("irreducible::", stringify!($name)));
                let (p, m) = (arg(a, "p"), arg(a, "m"));
                let Ok(field) = Fp::new(p) else { return };
                let (mut out, mut expected, mut n) = ([99; 65], [99; 65], 99);
                // SAFETY: buffer and count are writable and distinct.
                let code = unsafe {
                    $c(
                        p,
                        m,
                        out.as_mut_ptr(),
                        out.len(),
                        &raw mut n,
                        ptr::null_mut(),
                    )
                };
                let len = irreducible::$name(field, m, &mut expected);
                assert!(len.is_ok());
                assert_eq!((code, Ok(n), out), (0, len, expected));
            }};
        }
        search!(first_irreducible, rm_finitefieldscodes_first_irreducible);
        search!(first_primitive, rm_finitefieldscodes_first_primitive);
        let a = row("reed_muller::rm_generator");
        let (r, m) = (arg(a, "r"), arg(a, "m"));
        let (mut rows, mut expected, mut n) = ([99; 64], [99; 64], 99);
        // SAFETY: buffer and count are writable and distinct.
        let code = unsafe {
            rm_finitefieldscodes_rm_generator(
                r,
                m,
                rows.as_mut_ptr(),
                rows.len(),
                &raw mut n,
                ptr::null_mut(),
            )
        };
        assert_eq!(
            (code, Ok(n)),
            (0, reed_muller::rm_generator(r, m, &mut expected))
        );
        assert_eq!(rows, expected);
        let a = row("reed_muller::rm1_decode_soft");
        let m = arg(a, "m");
        let soft = list::<i32>(a, "soft");
        let mut out = RmFinitefieldscodesBinaryDecoded::default();
        // SAFETY: the input slice and output are valid and distinct.
        let code = unsafe {
            rm_finitefieldscodes_rm1_decode_soft(
                m,
                soft.as_ptr(),
                soft.len(),
                &raw mut out,
                ptr::null_mut(),
            )
        };
        let expected = reed_muller::rm1_decode_soft(m, &soft).map(Into::into);
        assert!(expected.is_ok());
        assert_eq!((code, Ok(out)), (0, expected));
    }

    macro_rules! null_result {
        ($c:ident; ($($a:expr),*); $pos:literal; $field:literal; ($($tail:expr),*)) => {{
            let mut d = Detail::default();
            // SAFETY: null outputs are rejected before inputs are examined.
            let code = unsafe { $c($($a,)* ptr::null_mut(), $($tail,)* &raw mut d) };
            assert_eq!(code, ($pos + 1) * 256 + RM_FINITEFIELDSCODES_NULL_POINTER);
            assert_eq!((d.code, c_text(&d.field), c_text(&d.reason)), (code, $field.as_bytes(), b"the pointer is null".as_slice()));
            // SAFETY: null detail is allowed and null output is rejected.
            assert_eq!(unsafe { $c($($a,)* ptr::null_mut(), $($tail,)* ptr::null_mut()) }, code);
        }};
    }
    #[test]
    fn hamming_null_outputs_are_positioned() {
        null_result!(rm_finitefieldscodes_hamming_encode; (0, 0); 2; "out"; ());
        null_result!(rm_finitefieldscodes_hamming_syndrome; (0, 0); 2; "out"; ());
        null_result!(rm_finitefieldscodes_hamming_decode; (0, 0); 2; "out"; ());
        null_result!(rm_finitefieldscodes_extended_hamming_encode; (0, 0); 2; "out"; ());
        null_result!(rm_finitefieldscodes_extended_hamming_decode; (0, 0); 2; "out"; ());
    }
    #[test]
    fn irreducible_null_outputs_are_positioned() {
        null_result!(rm_finitefieldscodes_is_irreducible; (0, ptr::NonNull::<u32>::dangling().as_ptr(), 0); 3; "out"; ());
        null_result!(rm_finitefieldscodes_order_of_x; (0, ptr::NonNull::<u32>::dangling().as_ptr(), 0); 3; "out"; ());
        null_result!(rm_finitefieldscodes_is_primitive; (0, ptr::NonNull::<u32>::dangling().as_ptr(), 0); 3; "out"; ());
        null_result!(rm_finitefieldscodes_count_irreducible; (0, 0); 2; "out"; ());
        null_result!(rm_finitefieldscodes_count_primitive; (0, 0); 2; "out"; ());
    }
    #[test]
    fn rm_null_outputs_are_positioned() {
        null_result!(rm_finitefieldscodes_rm_dimension; (0, 0); 2; "out"; ());
        null_result!(rm_finitefieldscodes_rm_encode; (0, 0, 0); 3; "out"; ());
        null_result!(rm_finitefieldscodes_rm_decode; (0, 0, 0); 3; "out"; ());
        null_result!(rm_finitefieldscodes_rm1_decode_ml; (0, 0); 2; "out"; ());
        null_result!(rm_finitefieldscodes_rm1_decode_soft; (0, ptr::NonNull::<i32>::dangling().as_ptr(), 0); 3; "out"; ());
    }
    #[test]
    fn buffer_null_outputs_are_positioned() {
        let mut n = 99;
        null_result!(rm_finitefieldscodes_first_irreducible; (0, 0); 2; "out"; (0, &raw mut n));
        null_result!(rm_finitefieldscodes_first_primitive; (0, 0); 2; "out"; (0, &raw mut n));
        null_result!(rm_finitefieldscodes_rm_generator; (0, 0); 2; "rows"; (0, &raw mut n));
        assert_eq!(n, 99);
    }
    #[test]
    fn new_errors_preserve_outputs_and_full_details() {
        macro_rules! invalid {
            ($c:ident; ($($a:expr),*); $ty:ty; $code:expr; $field:literal; $reason:literal) => {{
                let mut out = <$ty>::from(99_u8);
                let mut d = Detail::default();
                // SAFETY: outputs are valid and distinct.
                let code = unsafe { $c($($a,)* &raw mut out, &raw mut d) };
                assert_eq!((code, out), ($code, <$ty>::from(99_u8)));
                assert_eq!((d.code, c_text(&d.field), c_text(&d.reason)), (code, $field.as_bytes(), $reason.as_bytes()));
                // SAFETY: output is valid and null detail is allowed.
                assert_eq!(unsafe { $c($($a,)* &raw mut out, ptr::null_mut()) }, code);
                assert_eq!(out, <$ty>::from(99_u8));
            }};
        }
        invalid!(rm_finitefieldscodes_hamming_encode; (1, 0); u64; 257; "r"; "must be in 2..=6");
        let f = [1_u32];
        invalid!(rm_finitefieldscodes_order_of_x; (2, f.as_ptr(), 1); u64; 513; "f"; "degree must be at least 1");
        invalid!(rm_finitefieldscodes_rm_dimension; (0, 0); u32; 513; "m"; "must be in 1..=6");
    }
    #[test]
    fn null_inputs_counts_and_small_buffers_leave_outputs() {
        let (mut out, mut n, mut d) = ([99_u32; 2], 99, Detail::default());
        null_result!(rm_finitefieldscodes_first_irreducible; (2, 1, out.as_mut_ptr(), 2); 4; "out_len"; ());
        null_result!(rm_finitefieldscodes_first_primitive; (2, 1, out.as_mut_ptr(), 2); 4; "out_len"; ());
        let mut rows = [99_u64; 2];
        null_result!(rm_finitefieldscodes_rm_generator; (0, 1, rows.as_mut_ptr(), 2); 4; "rows_len"; ());
        assert_eq!((out, rows), ([99; 2], [99; 2]));
        let mut flag = 99_i32;
        // SAFETY: input null is rejected before slice construction; outputs are valid.
        let code = unsafe {
            rm_finitefieldscodes_is_irreducible(2, ptr::null(), 0, &raw mut flag, &raw mut d)
        };
        assert_eq!((code, c_text(&d.field)), (519, b"f".as_slice()));
        // SAFETY: the buffer and count are valid; insufficient capacity is checked.
        let code = unsafe {
            rm_finitefieldscodes_first_irreducible(
                2,
                2,
                out.as_mut_ptr(),
                2,
                &raw mut n,
                &raw mut d,
            )
        };
        assert_eq!(
            (code, out, n, d.code, d.expected),
            (770, [99; 2], 99, 770, 3)
        );
        assert_eq!(
            (c_text(&d.field), c_text(&d.reason)),
            (b"out".as_slice(), b"output buffer is too small".as_slice())
        );
    }

    macro_rules! call_abi {
        ($c:ident; $($a:expr),* $(,)?) => {{
            // SAFETY: these tests provide live, aligned, distinct buffers and scalar outputs.
            unsafe { $c($($a),*) }
        }};
    }
    #[test]
    fn rs_buffers_match_fixture_core() {
        macro_rules! rs {
            ($module:ident; $name:ident; $c:ident; $key:literal; $mode:ident) => {{
                let mut detail = fault_of(&Error::NoInverse, &[]).detail();
                let a = row(concat!(stringify!($module), "::", stringify!($name)));
                let (p, n, k, alpha) = (arg(a, "p"), arg(a, "n"), arg(a, "k"), arg(a, "alpha"));
                let field = Fp::new(p).expect("fixture field");
                let input = list::<u32>(a, $key);
                let erasures = list::<usize>(a, "erasures");
                let (mut out, mut expected, mut count) = ([99; 65], [99; 65], 99);
                macro_rules! call {
                    (generator) => {{
                        let code = call_abi!($c; p, n, k, alpha, out.as_mut_ptr(), 65, &raw mut count, &raw mut detail);
                        (code, reed_solomon::$name(field, n, k, alpha, &mut expected))
                    }};
                    (plain) => {{
                        let code = call_abi!($c; p, n, k, alpha, input.as_ptr(), input.len(), out.as_mut_ptr(), 65, &raw mut detail);
                        (
                            code,
                            reed_solomon::$name(field, n, k, alpha, &input, &mut expected)
                                .map(|()| 99),
                        )
                    }};
                    (decode) => {{
                        let code = call_abi!($c; p, n, k, alpha, input.as_ptr(), input.len(), out.as_mut_ptr(), 65, &raw mut count, &raw mut detail);
                        (
                            code,
                            rs_decode::$name(field, n, k, alpha, &input, &mut expected),
                        )
                    }};
                    (erasures) => {{
                        let code = call_abi!($c; p, n, k, alpha, input.as_ptr(), input.len(), erasures.as_ptr(), erasures.len(), out.as_mut_ptr(), 65, &raw mut count, &raw mut detail);
                        (
                            code,
                            rs_decode::$name(field, n, k, alpha, &input, &erasures, &mut expected),
                        )
                    }};
                }
                let _ = (&input, &erasures, &mut count);
                let (code, result) = call!($mode);
                assert!(result.is_ok());
                assert_eq!(detail, Detail::default());
                assert_eq!((code, Ok(count), out), (0, result, expected));
            }};
        }
        rs!(reed_solomon; rs_generator; rm_finitefieldscodes_rs_generator; ""; generator);
        rs!(reed_solomon; rs_encode; rm_finitefieldscodes_rs_encode; "message"; plain);
        rs!(reed_solomon; rs_syndromes; rm_finitefieldscodes_rs_syndromes; "word"; plain);
        rs!(rs_decode; rs_decode; rm_finitefieldscodes_rs_decode; "word"; decode);
        rs!(rs_decode; rs_decode_erasures; rm_finitefieldscodes_rs_decode_erasures; "word"; erasures);
    }
    #[test]
    fn factor_buffers_match_fixture_core() {
        macro_rules! factors {
            ($module:ident; $name:ident; $c:ident $(; $d:literal)?) => {{
                let mut detail = fault_of(&Error::NoInverse, &[]).detail();
                let a = row(concat!(stringify!($module), "::", stringify!($name)));
                let p = arg(a, "p");
                let f = list::<u32>(a, "f");
                let (mut out, mut expected, mut count) = (core::array::from_fn::<_, 65, _>(|_| RmFinitefieldscodesFactor::from(Factor::EMPTY)), core::array::from_fn::<_, 65, _>(|_| Factor::EMPTY), 99);
                let code = call_abi!($c; p, f.as_ptr(), f.len(), $(arg(a, $d),)? out.as_mut_ptr(), 65, &raw mut count, &raw mut detail);
                let result = $module::$name(Fp::new(p).expect("fixture field"), &f, $(arg(a, $d),)? &mut expected);
                assert!(result.is_ok());
                assert_eq!(detail, Detail::default());
                assert_eq!((code, Ok(count), out), (0, result, expected.map(Into::into)));
            }};
        }
        factors!(sqfree; squarefree_factorization; rm_finitefieldscodes_squarefree_factorization);
        factors!(sqfree; distinct_degree_factorization; rm_finitefieldscodes_distinct_degree_factorization);
        factors!(factor; equal_degree_factorization; rm_finitefieldscodes_equal_degree_factorization; "d");
        factors!(factor; factor; rm_finitefieldscodes_factor);
    }
    #[test]
    fn weights_match_fixture_core() {
        let mut detail = fault_of(&Error::NoInverse, &[]).detail();
        let a = row("weights::krawtchouk");
        let (q, n, j, x) = (arg(a, "q"), arg(a, "n"), arg(a, "j"), arg(a, "x"));
        let mut out = RmFinitefieldscodesI128::default();
        let code =
            call_abi!(rm_finitefieldscodes_krawtchouk; q, n, j, x, &raw mut out, &raw mut detail);
        assert_eq!(
            (code, Ok(out)),
            (0, weights::krawtchouk(q, n, j, x).map(Into::into))
        );
        assert_eq!(detail, Detail::default());
        for v in [i128::MIN, -1, 0, i128::MAX] {
            let mirrored = RmFinitefieldscodesI128::from(v);
            assert_eq!(
                i128::from(mirrored.hi) * (1_i128 << 64) + i128::from(mirrored.lo),
                v
            );
        }
        let mut detail = fault_of(&Error::NoInverse, &[]).detail();
        let a = row("weights::weight_distribution");
        let (p, n, k) = (arg(a, "p"), arg(a, "n"), arg(a, "k"));
        let generator = list::<u32>(a, "generator");
        let (mut out, mut expected) = ([99; 65], [99; 65]);
        let code = call_abi!(rm_finitefieldscodes_weight_distribution; p, n, k, generator.as_ptr(), generator.len(), out.as_mut_ptr(), 65, &raw mut detail);
        assert_eq!(
            (
                code,
                weights::weight_distribution(
                    Fp::new(p).expect("fixture field"),
                    n,
                    k,
                    &generator,
                    &mut expected
                )
            ),
            (0, Ok(()))
        );
        assert_eq!(out, expected);
        assert_eq!(detail, Detail::default());
        let mut detail = fault_of(&Error::NoInverse, &[]).detail();
        let a = row("weights::macwilliams");
        let (q, n, k) = (arg(a, "q"), arg(a, "n"), arg(a, "k"));
        let input = list::<u64>(a, "a");
        let code = call_abi!(rm_finitefieldscodes_macwilliams; q, n, k, input.as_ptr(), input.len(), out.as_mut_ptr(), 65, &raw mut detail);
        assert_eq!(
            (code, weights::macwilliams(q, n, k, &input, &mut expected)),
            (0, Ok(()))
        );
        assert_eq!(out, expected);
        assert_eq!(detail, Detail::default());
    }
    #[test]
    fn new_result_layouts() {
        type Signed = RmFinitefieldscodesI128;
        type Entry = RmFinitefieldscodesFactor;
        assert_eq!(size_of::<Signed>(), 16);
        assert_eq!((offset_of!(Signed, lo), offset_of!(Signed, hi)), (0, 8));
        assert_eq!(size_of::<Entry>(), 280);
        assert_eq!(offset_of!(Entry, multiplicity), 0);
        assert_eq!((offset_of!(Entry, len), offset_of!(Entry, coeffs)), (8, 16));
    }
    #[test]
    fn part5_null_outputs_are_positioned() {
        let (input, erased, mut count) = ([0_u32], [0_usize], 99);
        null_result!(rm_finitefieldscodes_rs_generator; (0, 0, 0, 0); 4; "out"; (0, &raw mut count));
        null_result!(rm_finitefieldscodes_rs_encode; (0, 0, 0, 0, input.as_ptr(), 1); 6; "out"; (0));
        null_result!(rm_finitefieldscodes_rs_syndromes; (0, 0, 0, 0, input.as_ptr(), 1); 6; "out"; (0));
        null_result!(rm_finitefieldscodes_rs_decode; (0, 0, 0, 0, input.as_ptr(), 1); 6; "out"; (0, &raw mut count));
        null_result!(rm_finitefieldscodes_rs_decode_erasures; (0, 0, 0, 0, input.as_ptr(), 1, erased.as_ptr(), 1); 8; "out"; (0, &raw mut count));
        assert_eq!(count, 99);
    }
    #[test]
    fn part5_factor_null_outputs() {
        let (input, mut count) = ([0_u32], 99);
        null_result!(rm_finitefieldscodes_squarefree_factorization; (0, input.as_ptr(), 1); 3; "out"; (0, &raw mut count));
        null_result!(rm_finitefieldscodes_distinct_degree_factorization; (0, input.as_ptr(), 1); 3; "out"; (0, &raw mut count));
        null_result!(rm_finitefieldscodes_equal_degree_factorization; (0, input.as_ptr(), 1, 0); 4; "out"; (0, &raw mut count));
        null_result!(rm_finitefieldscodes_factor; (0, input.as_ptr(), 1); 3; "out"; (0, &raw mut count));
        assert_eq!(count, 99);
    }
    #[test]
    fn part5_weight_null_outputs() {
        let (input, distribution) = ([0_u32], [0_u64]);
        null_result!(rm_finitefieldscodes_weight_distribution; (0, 0, 0, input.as_ptr(), 1); 5; "out"; (0));
        null_result!(rm_finitefieldscodes_krawtchouk; (0, 0, 0, 0); 4; "out"; ());
        null_result!(rm_finitefieldscodes_macwilliams; (0, 0, 0, distribution.as_ptr(), 1); 5; "out"; (0));
    }
    macro_rules! error {
            ($c:ident; ($($a:expr),*); $initial:expr; ($($tail:expr),*); $code:expr; $field:literal; $reason:literal) => {{
                let (mut out, mut d) = ($initial, Detail::default());
                let code = call_abi!($c; $($a,)* &raw mut out, $($tail,)* &raw mut d);
                assert_eq!((code, out), ($code, $initial));
                assert_eq!((d.code, c_text(&d.field), c_text(&d.reason)), (code, $field.as_bytes(), $reason.as_bytes()));
                // SAFETY: outputs are valid and null detail is allowed.
                assert_eq!(unsafe { $c($($a,)* &raw mut out, $($tail,)* ptr::null_mut()) }, code);
                assert_eq!(out, $initial);
            }};
        }
    #[test]
    fn part5_errors_preserve_outputs_and_details() {
        let (f, mut count) = ([0_u32], 99);
        error!(rm_finitefieldscodes_rs_generator; (4, 6, 2, 3); 99_u32; (1, &raw mut count); 257; "p"; "must be a prime");
        error!(rm_finitefieldscodes_rs_generator; (7, 0, 2, 3); 99_u32; (1, &raw mut count); 513; "n"; "must be in 2..=64");
        error!(rm_finitefieldscodes_rs_decode; (7, 0, 2, 3, f.as_ptr(), 1); 99_u32; (1, &raw mut count); 513; "n"; "must be in 2..=64");
        assert_eq!(count, 99);
    }
    #[test]
    fn part5_factor_and_weight_errors() {
        let (f, mut count) = ([0_u32], 99);
        error!(rm_finitefieldscodes_squarefree_factorization; (2, f.as_ptr(), 1); RmFinitefieldscodesFactor::from(Factor::EMPTY); (1, &raw mut count); 513; "f"; "is the zero polynomial");
        error!(rm_finitefieldscodes_factor; (2, f.as_ptr(), 1); RmFinitefieldscodesFactor::from(Factor::EMPTY); (1, &raw mut count); 513; "f"; "is the zero polynomial");
        error!(rm_finitefieldscodes_weight_distribution; (2, 0, 1, f.as_ptr(), 1); 99_u64; (1); 513; "n"; "must be in 1..=64");
        assert_eq!(count, 99);
    }
    #[test]
    fn part5_counts_and_small_buffers() {
        let (input, mut out, mut factors) = (
            [1_u32],
            [99_u32; 65],
            core::array::from_fn::<_, 65, _>(|_| RmFinitefieldscodesFactor::from(Factor::EMPTY)),
        );
        null_result!(rm_finitefieldscodes_rs_generator; (7, 6, 2, 3, out.as_mut_ptr(), 65); 6; "out_len"; ());
        null_result!(rm_finitefieldscodes_rs_decode; (7, 6, 2, 3, input.as_ptr(), 1, out.as_mut_ptr(), 65); 8; "out_errors"; ());
        null_result!(rm_finitefieldscodes_rs_decode_erasures; (7, 6, 2, 3, input.as_ptr(), 1, [0_usize].as_ptr(), 0, out.as_mut_ptr(), 65); 10; "out_errors"; ());
        null_result!(rm_finitefieldscodes_squarefree_factorization; (2, input.as_ptr(), 1, factors.as_mut_ptr(), 65); 5; "out_len"; ());
        assert_eq!(out, [99; 65]);
    }
    #[test]
    fn part5_factor_count_pointers() {
        let (input, mut factors) = ([1_u32], [RmFinitefieldscodesFactor::from(Factor::EMPTY)]);
        null_result!(rm_finitefieldscodes_distinct_degree_factorization; (2, input.as_ptr(), 1, factors.as_mut_ptr(), 1); 5; "out_len"; ());
        null_result!(rm_finitefieldscodes_equal_degree_factorization; (2, input.as_ptr(), 1, 1, factors.as_mut_ptr(), 1); 6; "out_len"; ());
        null_result!(rm_finitefieldscodes_factor; (2, input.as_ptr(), 1, factors.as_mut_ptr(), 1); 5; "out_len"; ());
        assert_eq!(factors, [RmFinitefieldscodesFactor::from(Factor::EMPTY)]);
    }
    #[test]
    fn part5_small_buffers_and_null_input() {
        let (mut out, mut count, mut d) = ([99_u32; 65], 99, Detail::default());
        let code = call_abi!(rm_finitefieldscodes_rs_generator; 7, 6, 2, 3, out.as_mut_ptr(), 0, &raw mut count, &raw mut d);
        assert_eq!((code, count, d.expected, out), (1282, 99, 5, [99; 65]));
        let code = call_abi!(rm_finitefieldscodes_rs_encode; 7, 6, 2, 3, ptr::null(), 0, out.as_mut_ptr(), 65, &raw mut d);
        assert_eq!((code, out), (1287, [99; 65]));
    }
    #[test]
    fn macwilliams_late_error_preserves_output() {
        let (a, mut out, mut expected, mut d) =
            ([0, 1, 1], [99_u64; 3], [99; 3], Detail::default());
        let error = weights::macwilliams(2, 2, 1, &a, &mut expected).expect_err("invalid dual");
        let expected = fault_of(
            &error,
            &[&["q"], &["n"], &["k"], &["a"], &[], &["out"], &[]],
        )
        .detail();
        let code = call_abi!(rm_finitefieldscodes_macwilliams; 2, 2, 1, a.as_ptr(), 3, out.as_mut_ptr(), 3, &raw mut d);
        assert_eq!((code, d, out), (expected.code, expected, [99; 3]));
    }
}
