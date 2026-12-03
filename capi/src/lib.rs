//! Stateless C boundary with caller-owned outputs and error details.

#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};

    #[test]
    fn fixture_values_and_success_detail() {
        for row in include_str!("../../tests/fixtures/values.tsv").lines() {
            let mut cols = row.split('\t');
            if cols.next() != Some("field::is_prime") { continue; }
            let _ = cols.next();
            let n: u32 = cols.next().and_then(|s| s.strip_prefix("n=")).and_then(|s| s.parse().ok()).unwrap_or_default();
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
        assert_eq!(unsafe { CStr::from_ptr(detail.field.as_ptr()) }.to_bytes(), b"out");
        // SAFETY: text fields are terminated within their arrays.
        assert_eq!(unsafe { CStr::from_ptr(detail.reason.as_ptr()) }.to_bytes(), b"the pointer is null");
        // SAFETY: null pointers are explicitly accepted or rejected by the boundary.
        assert_eq!(unsafe { rm_finitefieldscodes_is_prime(2, ptr::null_mut(), ptr::null_mut()) }, code);
        let mut out = 99;
        // SAFETY: output is writable and null detail is allowed.
        assert_eq!(unsafe { rm_finitefieldscodes_is_prime(2, &raw mut out, ptr::null_mut()) }, 0);
        assert_eq!(out, 1);
    }

    #[test]
    fn error_mapping_and_preserved_output() {
        let e = Error::InvalidInput { name: "n", reason: "test error" };
        let mut out = 99_u32;
        let mut detail = RmFinitefieldscodesErrorDetail::default();
        // SAFETY: outputs are writable; the failed result must not touch out.
        let result = unsafe { put(&raw mut out, Err::<u32, _>(fault_of(&e, &[&["n"], &[]]))) };
        // SAFETY: detail is writable.
        assert_eq!(unsafe { finish(result, &raw mut detail) }, 257);
        assert_eq!(out, 99);
        assert_eq!(detail, fault_of(&e, &[&["n"], &[]]).detail());
        let d = fault_of(&Error::BufferTooSmall { name: "out", needed: 65 }, &[&[], &["out"]]).detail();
        assert_eq!((d.code, d.set, d.expected), (514, 1, 65));
    }

    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmFinitefieldscodesErrorDetail>(), 208);
        assert_eq!([
            offset_of!(RmFinitefieldscodesErrorDetail, code), offset_of!(RmFinitefieldscodesErrorDetail, set),
            offset_of!(RmFinitefieldscodesErrorDetail, expected), offset_of!(RmFinitefieldscodesErrorDetail, found),
            offset_of!(RmFinitefieldscodesErrorDetail, index), offset_of!(RmFinitefieldscodesErrorDetail, expected_value),
            offset_of!(RmFinitefieldscodesErrorDetail, found_value), offset_of!(RmFinitefieldscodesErrorDetail, field),
            offset_of!(RmFinitefieldscodesErrorDetail, reason),
        ], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
    }
}
