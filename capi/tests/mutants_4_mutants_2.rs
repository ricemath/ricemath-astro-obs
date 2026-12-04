//! Detail replacement through the f32 C export, including reuse after errors.
use core::ffi::CStr;
use ricemath_astro_obs::{Error, airmass};
use ricemath_astro_obs_capi as c;

#[test]
fn f32_reused_detail_replaces_either_sentinel_sign() -> Result<(), Box<dyn core::error::Error>> {
    // Given either sentinel sign, when f32 calls reuse details, then only the latest call survives.
    let bound = core::f32::consts::FRAC_PI_2;
    let Error::InvalidInput { name, reason } = airmass::airmass_plane_parallel(bound).unwrap_err()
    else {
        return Err("the core must reject the excluded zenith bound".into());
    };
    for sentinel in [-1, 1] {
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
        for (zenith, null_out, expected_code, field, reason, kind_name) in [
            (bound, false, 257, name, reason, c"invalid_input"),
            (0.0, false, 0, "", "", c"ok"),
            (
                bound,
                true,
                515,
                "out",
                "the pointer is null",
                c"null_pointer",
            ),
            (0.5, false, 0, "", "", c"ok"),
        ] {
            let mut out = 777.0_f32;
            let output = if null_out {
                core::ptr::null_mut()
            } else {
                &raw mut out
            };
            // SAFETY: output is null or writable; detail is a separate writable local.
            let code = unsafe {
                c::rm_astroobs_airmass_plane_parallel_f32(zenith, output, &raw mut detail)
            };
            assert_eq!(code, expected_code);
            assert_eq!(c::rm_astroobs_error_kind(code), expected_code & 255);
            // SAFETY: the exported name points to a static NUL-terminated string.
            let actual_kind = unsafe { CStr::from_ptr(c::rm_astroobs_error_kind_name(code)) };
            assert_eq!(actual_kind, kind_name);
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
                (detail.field.as_slice(), field),
                (detail.reason.as_slice(), reason),
            ] {
                let bytes: Vec<_> = actual.iter().map(|v| v.to_ne_bytes()[0]).collect();
                assert_eq!(CStr::from_bytes_until_nul(&bytes)?.to_str()?, expected);
                assert!(bytes.iter().skip(expected.len()).all(|v| *v == 0));
            }
        }
    }
    Ok(())
}
