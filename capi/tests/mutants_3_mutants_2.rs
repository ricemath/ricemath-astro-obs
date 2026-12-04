//! Observable C boundary behavior for both signs of the test detail sentinel.
use core::ffi::CStr;
use ricemath_astro_obs::{Error, airmass};
use ricemath_astro_obs_capi as c;

#[test]
fn either_sentinel_sign_is_replaced_on_success_and_errors()
-> Result<(), Box<dyn core::error::Error>> {
    // Given either sentinel sign, when an export runs, then every detail field is replaced.
    let bound = core::f64::consts::FRAC_PI_2;
    let Error::InvalidInput { name, reason } = airmass::airmass_plane_parallel(bound).unwrap_err()
    else {
        return Err("the core must reject the excluded zenith bound".into());
    };
    for sentinel in [-1, 1] {
        for (
            zenith,
            null_out,
            expected_code,
            expected_field,
            expected_reason,
            expected_kind_name,
        ) in [
            (0.0, false, 0, "", "", c"ok"),
            (bound, false, 257, name, reason, c"invalid_input"),
            (
                bound,
                true,
                515,
                "out",
                "the pointer is null",
                c"null_pointer",
            ),
        ] {
            let mut detail = c::RmAstroobsErrorDetail {
                code: sentinel,
                set: u32::MAX,
                expected: 1,
                found: 1,
                index: 1,
                expected_value: 1.0,
                found_value: 1.0,
                field: [1; 32],
                reason: [1; 128],
            };
            let mut out = 777.0_f64;
            let output = if null_out {
                core::ptr::null_mut()
            } else {
                &raw mut out
            };
            // SAFETY: output is null or writable; detail is a separate writable local.
            let code =
                unsafe { c::rm_astroobs_airmass_plane_parallel(zenith, output, &raw mut detail) };
            assert_eq!(code, expected_code);
            assert_eq!(c::rm_astroobs_error_kind(code), expected_code & 255);
            // SAFETY: the exported name points to a static NUL-terminated string.
            let kind_name = unsafe { CStr::from_ptr(c::rm_astroobs_error_kind_name(code)) };
            assert_eq!(kind_name, expected_kind_name);
            let expected_out = if expected_code == 0 {
                airmass::airmass_plane_parallel(zenith)?
            } else {
                777.0
            };
            assert_eq!(out.to_bits(), expected_out.to_bits());
            assert_eq!(detail.code, expected_code);
            assert_eq!(detail.set, 0);
            assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
            assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
            assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
            for (actual, expected) in [
                (detail.field.as_slice(), expected_field),
                (detail.reason.as_slice(), expected_reason),
            ] {
                let bytes: Vec<_> = actual.iter().map(|v| v.to_ne_bytes()[0]).collect();
                assert_eq!(CStr::from_bytes_until_nul(&bytes)?.to_str()?, expected);
                assert!(bytes.iter().skip(expected.len()).all(|v| *v == 0));
            }
        }
    }
    Ok(())
}
