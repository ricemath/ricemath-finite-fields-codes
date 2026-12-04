//! C-visible error kinds, positioned codes, and diagnostic text boundaries.
use core::{ffi::CStr, ptr};
use ricemath_finite_fields_codes::{Error, Fp, poly};
use ricemath_finite_fields_codes_capi as capi;

fn assert_kind(code: i32, kind: i32, name: &CStr) {
    assert_eq!(capi::rm_finitefieldscodes_error_kind(code), kind);
    let pointer = capi::rm_finitefieldscodes_error_kind_name(code);
    assert!(!pointer.is_null());
    // SAFETY: the exported helper promises a static null-terminated string.
    let actual = unsafe { CStr::from_ptr(pointer) };
    assert_eq!(actual, name, "code {code}");
}

#[test]
fn every_kind_has_its_exact_exported_name() {
    // Given every documented kind, when position bits vary, then names stay exact.
    for (kind, name) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"buffer_too_small"),
        (3, c"no_inverse"),
        (4, c"no_value"),
        (5, c"overflow"),
        (6, c"decoding_failure"),
        (7, c"null_pointer"),
        (8, c"panic"),
        (9, c"unknown_error"),
    ] {
        for position_bits in [0, 256, 512, 0x7fff_ff00, i32::MIN, -256] {
            assert_kind(position_bits | kind, kind, name);
        }
    }
    for kind in [10, 127, 128, 254, 255] {
        for position_bits in [0, 256, i32::MIN, -256] {
            assert_kind(position_bits | kind, kind, c"unknown");
        }
    }
}

fn assert_text<const N: usize>(actual: &[core::ffi::c_char; N], expected: &[u8]) {
    let bytes: Vec<_> = actual.iter().map(|c| c.to_ne_bytes()[0]).collect();
    assert_eq!(bytes.get(..expected.len()), Some(expected));
    assert!(
        bytes
            .get(expected.len()..)
            .is_some_and(|s| !s.is_empty() && s.iter().all(|&b| b == 0))
    );
}

#[test]
fn detail_text_truncates_at_exact_capacity_and_utf8_boundaries() {
    // Given exact and overlong texts, when detail is built, then padding includes a final nul.
    const FIELD: &str = "abcdefghijklmnopqrstuvwxyzABCDE";
    const REASON: &str = concat!(
        "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
        "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
        "XYZ"
    );
    for (field, reason, field_bytes, reason_bytes) in [
        ("", "", 0, 0),
        (FIELD, REASON, 31, 127),
        (
            concat!("abcdefghijklmnopqrstuvwxyzABCDE", "F"),
            REASON,
            31,
            127,
        ),
        ("abcdefghijklmnopqrstuvwxyzABCDé", REASON, 30, 127),
        (
            FIELD,
            concat!(
                "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
                "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
                "XYé"
            ),
            31,
            126,
        ),
        (
            FIELD,
            concat!(
                "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
                "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
                "XYZé"
            ),
            31,
            127,
        ),
    ] {
        let error = Error::InvalidInput {
            name: field,
            reason,
        };
        let detail = capi::fault_of(&error, &[]).detail();
        assert_eq!(detail.code, 1);
        assert_eq!(detail.set, 0);
        assert_text(
            &detail.field,
            field.as_bytes().get(..field_bytes).unwrap_or_default(),
        );
        assert_text(
            &detail.reason,
            reason.as_bytes().get(..reason_bytes).unwrap_or_default(),
        );
    }
}

#[test]
fn exported_validation_preserves_core_reason_and_full_code() -> Result<(), &'static str> {
    // Given an invalid field, when the C wrapper runs, then the core diagnostic is preserved.
    let Err(Error::InvalidInput { name, reason }) = Fp::new(0) else {
        return Err("expected core field validation to fail");
    };
    let mut out = [u32::MAX; 1];
    let mut len = usize::MAX;
    let mut detail = capi::RmFinitefieldscodesErrorDetail::default();
    let input = [1];
    // SAFETY: all buffers and outputs are valid, aligned, and distinct.
    let code = unsafe {
        capi::rm_finitefieldscodes_poly_add(
            0,
            input.as_ptr(),
            1,
            input.as_ptr(),
            1,
            out.as_mut_ptr(),
            1,
            &raw mut len,
            &raw mut detail,
        )
    };
    assert_eq!((code, detail.code), (257, 257));
    assert_kind(code, 1, c"invalid_input");
    assert_eq!(detail.set, 0);
    assert_text(&detail.field, name.as_bytes());
    assert_text(&detail.reason, reason.as_bytes());
    assert_eq!((out, len), ([u32::MAX; 1], usize::MAX));
    Ok(())
}

#[test]
fn exported_buffer_boundary_matches_core_and_clears_detail()
-> Result<(), Box<dyn core::error::Error>> {
    // Given a zero or exact output capacity, when adding, then diagnostics and bits match the core.
    let field = Fp::new(2)?;
    let input = [1];
    let other = [0];
    let mut out = [u32::MAX; 1];
    let mut len = usize::MAX;
    let mut detail = capi::RmFinitefieldscodesErrorDetail::default();
    let Err(Error::BufferTooSmall { name, needed }) = poly::add(field, &input, &other, &mut [])
    else {
        return Err("expected core buffer validation to fail".into());
    };
    // SAFETY: zero capacity still has a non-null aligned pointer; all outputs are distinct.
    let code = unsafe {
        capi::rm_finitefieldscodes_poly_add(
            2,
            input.as_ptr(),
            1,
            other.as_ptr(),
            1,
            out.as_mut_ptr(),
            0,
            &raw mut len,
            &raw mut detail,
        )
    };
    assert_eq!((code, detail.code), (1538, 1538));
    assert_kind(code, 2, c"buffer_too_small");
    assert_eq!(detail.set, 1);
    assert_eq!(detail.expected, u64::try_from(needed).unwrap_or_default());
    assert_text(&detail.field, name.as_bytes());
    assert_text(&detail.reason, b"output buffer is too small");
    assert_eq!((detail.found, detail.index), (0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0);
    assert_eq!(detail.found_value.to_bits(), 0);
    let mut expected = [u32::MAX; 1];
    let expected_len = poly::add(field, &input, &other, &mut expected)?;
    // SAFETY: both input slices and all distinct outputs are valid for their lengths.
    let code = unsafe {
        capi::rm_finitefieldscodes_poly_add(
            2,
            input.as_ptr(),
            1,
            other.as_ptr(),
            1,
            out.as_mut_ptr(),
            1,
            &raw mut len,
            &raw mut detail,
        )
    };
    assert_eq!(code, 0);
    assert_kind(code, 0, c"ok");
    assert_eq!((out, len), (expected, expected_len));
    assert_eq!(detail, capi::RmFinitefieldscodesErrorDetail::default());
    Ok(())
}

#[test]
fn exported_null_pointer_has_exact_position_and_optional_detail() {
    // Given a null output, when called with or without detail, then the exact code is unchanged.
    let mut detail = capi::RmFinitefieldscodesErrorDetail::default();
    // SAFETY: the export checks null output before use; detail is valid writable storage.
    let code = unsafe { capi::rm_finitefieldscodes_is_prime(2, ptr::null_mut(), &raw mut detail) };
    assert_eq!((code, detail.code), (519, 519));
    assert_kind(code, 7, c"null_pointer");
    assert_text(&detail.field, b"out");
    assert_text(&detail.reason, b"the pointer is null");
    detail.code = 0;
    detail.field.fill(0);
    detail.reason.fill(0);
    assert_eq!(detail, capi::RmFinitefieldscodesErrorDetail::default());
    // SAFETY: null output is diagnosed and null detail is explicitly supported.
    let without_detail =
        unsafe { capi::rm_finitefieldscodes_is_prime(2, ptr::null_mut(), ptr::null_mut()) };
    assert_eq!(without_detail, code);
}
