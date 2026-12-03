//! Stateless C boundary with caller-owned outputs and error details.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_finite_fields_codes::Error;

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
    let d = result.map_or_else(
        |fault| fault.detail(),
        |()| RmFinitefieldscodesErrorDetail::default(),
    );
    let code = d.code;
    if !detail.is_null() {
        // SAFETY: the caller guarantees writable aligned storage for non-null detail.
        unsafe {
            detail.write(d);
        }
    }
    code
}

macro_rules! abi { (u32) => { u32 }; (out_u32) => { *mut u32 }; }
macro_rules! null {
    ($p:ident, u32) => {
        false
    };
    ($p:ident, out_u32) => {
        $p.is_null()
    };
}
macro_rules! names {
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

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };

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
            assert_eq!(detail, RmFinitefieldscodesErrorDetail::default());
        }
    }

    #[test]
    fn null_output_and_optional_detail() {
        let mut detail = RmFinitefieldscodesErrorDetail::default();
        // SAFETY: a null output is checked before use and detail is writable.
        let code = unsafe { rm_finitefieldscodes_is_prime(2, ptr::null_mut(), &raw mut detail) };
        assert_eq!(code, RM_FINITEFIELDSCODES_NULL_POINTER + 512);
        assert_eq!(detail.code, code);
        // SAFETY: text fields are terminated within their arrays.
        assert_eq!(
            unsafe { CStr::from_ptr(detail.field.as_ptr()) }.to_bytes(),
            b"out"
        );
        // SAFETY: text fields are terminated within their arrays.
        assert_eq!(
            unsafe { CStr::from_ptr(detail.reason.as_ptr()) }.to_bytes(),
            b"the pointer is null"
        );
        // SAFETY: null pointers are explicitly accepted or rejected by the boundary.
        assert_eq!(
            unsafe { rm_finitefieldscodes_is_prime(2, ptr::null_mut(), ptr::null_mut()) },
            code
        );
        let mut out = 99;
        // SAFETY: output is writable and null detail is allowed.
        assert_eq!(
            unsafe { rm_finitefieldscodes_is_prime(2, &raw mut out, ptr::null_mut()) },
            0
        );
        assert_eq!(out, 1);
    }

    #[test]
    fn error_mapping_and_preserved_output() {
        let e = Error::InvalidInput {
            name: "n",
            reason: "test error",
        };
        let mut out = 99_u32;
        let mut detail = RmFinitefieldscodesErrorDetail::default();
        // SAFETY: outputs are writable; the failed result must not touch out.
        let result = unsafe { put(&raw mut out, Err::<u32, _>(fault_of(&e, &[&["n"], &[]]))) };
        // SAFETY: detail is writable.
        assert_eq!(unsafe { finish(result, &raw mut detail) }, 257);
        assert_eq!(out, 99);
        assert_eq!(detail, fault_of(&e, &[&["n"], &[]]).detail());
        let d = fault_of(
            &Error::BufferTooSmall {
                name: "out",
                needed: 65,
            },
            &[&[], &["out"]],
        )
        .detail();
        assert_eq!((d.code, d.set, d.expected), (514, 1, 65));
    }

    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmFinitefieldscodesErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmFinitefieldscodesErrorDetail, code),
                offset_of!(RmFinitefieldscodesErrorDetail, set),
                offset_of!(RmFinitefieldscodesErrorDetail, expected),
                offset_of!(RmFinitefieldscodesErrorDetail, found),
                offset_of!(RmFinitefieldscodesErrorDetail, index),
                offset_of!(RmFinitefieldscodesErrorDetail, expected_value),
                offset_of!(RmFinitefieldscodesErrorDetail, found_value),
                offset_of!(RmFinitefieldscodesErrorDetail, field),
                offset_of!(RmFinitefieldscodesErrorDetail, reason),
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
    }
}
