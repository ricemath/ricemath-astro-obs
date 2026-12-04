//! Regression tests for C status decoding and execution in both feature modes.
use core::ffi::{CStr, c_char};
use ricemath_astro_obs::{Error, airmass};
use ricemath_astro_obs_capi as c;

fn text(chars: &[c_char]) -> Result<String, Box<dyn core::error::Error>> {
    let bytes: Vec<_> = chars.iter().map(|v| v.to_ne_bytes()[0]).collect();
    Ok(CStr::from_bytes_until_nul(&bytes)?.to_str()?.to_owned())
}

fn dirty_detail() -> c::RmAstroobsErrorDetail {
    c::RmAstroobsErrorDetail {
        code: -9,
        set: 255,
        expected: 9,
        found: 9,
        index: 9,
        expected_value: 9.0,
        found_value: 9.0,
        field: [127; 32],
        reason: [127; 128],
    }
}

fn assert_zero_numbers(d: &c::RmAstroobsErrorDetail) {
    assert_eq!(d.set, 0);
    assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
    assert_eq!(d.expected_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(d.found_value.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn every_kind_decodes_exactly_with_and_without_position() {
    for (kind, expected) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"no_value"),
        (3, c"null_pointer"),
        (4, c"panic"),
        (5, c"unknown_error"),
        (255, c"unknown"),
    ] {
        for high in [0, 256, 768, i32::MAX - 255, i32::MIN, -256] {
            let code = high + kind;
            assert_eq!(c::rm_astroobs_error_kind(code), kind);
            // SAFETY: the export returns a static NUL-terminated string.
            let name = unsafe { CStr::from_ptr(c::rm_astroobs_error_kind_name(code)) };
            assert_eq!(name, expected);
        }
    }
}

#[test]
fn boundary_calls_execute_core_and_replace_dirty_detail() -> Result<(), Box<dyn core::error::Error>>
{
    let mut out = 777.0_f64;
    let mut detail = dirty_detail();
    let expected = airmass::airmass_plane_parallel(0.0_f64).unwrap();
    // SAFETY: output and detail are separate writable locals.
    let code = unsafe { c::rm_astroobs_airmass_plane_parallel(0.0, &raw mut out, &raw mut detail) };
    assert_eq!(code, 0);
    assert_eq!(out.to_bits(), expected.to_bits());
    assert_eq!(detail.code, code);
    assert_zero_numbers(&detail);
    assert_eq!(detail.field, [0; 32]);
    assert_eq!(detail.reason, [0; 128]);

    let bound = core::f64::consts::FRAC_PI_2;
    let Error::InvalidInput { name, reason } = airmass::airmass_plane_parallel(bound).unwrap_err()
    else {
        return Err("the core must reject the upper zenith bound".into());
    };
    detail = dirty_detail();
    out = 777.0;
    // SAFETY: output and detail are separate writable locals.
    let code =
        unsafe { c::rm_astroobs_airmass_plane_parallel(bound, &raw mut out, &raw mut detail) };
    assert_eq!(code, 257);
    assert_eq!(c::rm_astroobs_error_kind(code), 1);
    assert_eq!(out.to_bits(), 777.0_f64.to_bits());
    assert_eq!(detail.code, code);
    assert_eq!(text(&detail.field)?, name);
    assert_eq!(text(&detail.reason)?, reason);
    assert_zero_numbers(&detail);
    assert!(detail.field.iter().skip(name.len()).all(|v| *v == 0));
    assert!(detail.reason.iter().skip(reason.len()).all(|v| *v == 0));

    detail = dirty_detail();
    // SAFETY: null output is accepted; detail is a writable local.
    let code = unsafe {
        c::rm_astroobs_airmass_plane_parallel(bound, core::ptr::null_mut(), &raw mut detail)
    };
    assert_eq!(code, 515);
    assert_eq!(c::rm_astroobs_error_kind(code), 3);
    assert_eq!(detail.code, code);
    assert_eq!(text(&detail.field)?, "out");
    assert_eq!(text(&detail.reason)?, "the pointer is null");
    assert_zero_numbers(&detail);
    Ok(())
}

#[test]
fn f32_calls_preserve_core_bits_and_optional_detail() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid inputs, when the f32 export runs, then it preserves the core bits.
    for zenith in [0.0_f32, 0.5] {
        let expected = airmass::airmass_plane_parallel(zenith)?;
        let mut out = 777.0_f32;
        let mut detail = dirty_detail();
        // SAFETY: output and detail are separate writable locals.
        let code = unsafe {
            c::rm_astroobs_airmass_plane_parallel_f32(zenith, &raw mut out, &raw mut detail)
        };
        assert_eq!(code, 0);
        assert_eq!(out.to_bits(), expected.to_bits());
        assert_eq!(detail.code, code);
        assert_zero_numbers(&detail);
        assert_eq!(detail.field, [0; 32]);
        assert_eq!(detail.reason, [0; 128]);
        out = 777.0;
        // SAFETY: output is writable and a null detail is explicitly allowed.
        let code = unsafe {
            c::rm_astroobs_airmass_plane_parallel_f32(zenith, &raw mut out, core::ptr::null_mut())
        };
        assert_eq!(code, 0);
        assert_eq!(out.to_bits(), expected.to_bits());
    }

    // Given the excluded bound, when detail is omitted, then the error and output stay the same.
    let bound = core::f32::consts::FRAC_PI_2;
    let Error::InvalidInput { name, reason } = airmass::airmass_plane_parallel(bound).unwrap_err()
    else {
        return Err("the core must reject the upper zenith bound".into());
    };
    let mut out = 777.0_f32;
    let mut detail = dirty_detail();
    // SAFETY: output and detail are separate writable locals.
    let with_detail = unsafe {
        c::rm_astroobs_airmass_plane_parallel_f32(bound, &raw mut out, &raw mut detail)
    };
    assert_eq!(with_detail, 257);
    assert_eq!(out.to_bits(), 777.0_f32.to_bits());
    assert_eq!(detail.code, with_detail);
    assert_zero_numbers(&detail);
    assert_eq!(text(&detail.field)?, name);
    assert_eq!(text(&detail.reason)?, reason);
    // SAFETY: output is writable and a null detail is explicitly allowed.
    let without_detail = unsafe {
        c::rm_astroobs_airmass_plane_parallel_f32(bound, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(without_detail, with_detail);
    assert_eq!(c::rm_astroobs_error_kind(without_detail), 1);
    assert_eq!(out.to_bits(), 777.0_f32.to_bits());
    Ok(())
}
