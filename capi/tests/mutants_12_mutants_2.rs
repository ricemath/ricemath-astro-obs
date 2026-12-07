//! Caller-visible checks that support the equivalence of the `mutants_2_run` helper mutants.
use core::ffi::{CStr, c_char};
use ricemath_astro_obs::{Error, airmass};
use ricemath_astro_obs_capi as c;

fn poisoned(code: i32) -> c::RmAstroobsErrorDetail {
    c::RmAstroobsErrorDetail {
        code,
        set: u32::MAX,
        expected: u64::MAX,
        found: u64::MAX,
        index: u64::MAX,
        expected_value: f64::NAN,
        found_value: -0.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

fn text_is(actual: &[c_char], expected: &str) {
    let bytes: Vec<u8> = actual.iter().map(|v| v.to_ne_bytes()[0]).collect();
    assert!(bytes.len() > expected.len(), "text must keep a final NUL");
    assert!(bytes.iter().take(expected.len()).eq(expected.as_bytes()));
    assert!(bytes.iter().skip(expected.len()).all(|v| *v == 0));
}

fn detail_is(d: &c::RmAstroobsErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!(d.code, code);
    assert_eq!(d.set, 0);
    assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
    assert_eq!(d.expected_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(d.found_value.to_bits(), 0.0_f64.to_bits());
    text_is(&d.field, field);
    text_is(&d.reason, reason);
    let (kind, name) = if code == 0 {
        (0, c"ok")
    } else {
        (1, c"invalid_input")
    };
    assert_eq!(c::rm_astroobs_error_kind(code), kind);
    assert_eq!(code & 255, kind);
    // SAFETY: the export returns a static NUL-terminated string for every status.
    let actual = unsafe { CStr::from_ptr(c::rm_astroobs_error_kind_name(code)) };
    assert_eq!(actual, name);
}

#[test]
fn plane_parallel_f64_replaces_poisoned_detail_for_either_code_sign() -> Result<(), Error> {
    // Given either sentinel sign, when zenith is inside or at the excluded bound, then detail is replaced.
    for initial in [-1, 1] {
        for zenith in [0.0_f64, 0.5, core::f64::consts::FRAC_PI_2, -1.0] {
            let mut detail = poisoned(initial);
            let mut out = 777.0_f64;
            // SAFETY: output and detail are separate, aligned writable locals.
            let code = unsafe {
                c::rm_astroobs_airmass_plane_parallel(zenith, &raw mut out, &raw mut detail)
            };
            match airmass::airmass_plane_parallel(zenith) {
                Ok(v) => {
                    assert_eq!(code, 0);
                    assert_eq!(out.to_bits(), v.to_bits());
                    detail_is(&detail, 0, "", "");
                }
                Err(Error::InvalidInput { name, reason }) => {
                    assert_eq!(code, 257);
                    assert_eq!(out.to_bits(), 777.0_f64.to_bits());
                    detail_is(&detail, 257, name, reason);
                }
                Err(e) => return Err(e),
            }
        }
    }
    Ok(())
}

#[test]
fn plane_parallel_f32_replaces_poisoned_detail_for_either_code_sign() -> Result<(), Error> {
    // Given either sentinel sign, when the f32 export runs, then detail matches the core result.
    for initial in [-1, 1] {
        for zenith in [0.0_f32, 0.5, -1.0] {
            let mut detail = poisoned(initial);
            let mut out = 777.0_f32;
            // SAFETY: output and detail are separate, aligned writable locals.
            let code = unsafe {
                c::rm_astroobs_airmass_plane_parallel_f32(zenith, &raw mut out, &raw mut detail)
            };
            match airmass::airmass_plane_parallel(zenith) {
                Ok(v) => {
                    assert_eq!(code, 0);
                    assert_eq!(out.to_bits(), v.to_bits());
                    detail_is(&detail, 0, "", "");
                }
                Err(Error::InvalidInput { name, reason }) => {
                    assert_eq!(code, 257);
                    assert_eq!(out.to_bits(), 777.0_f32.to_bits());
                    detail_is(&detail, 257, name, reason);
                }
                Err(e) => return Err(e),
            }
        }
    }
    Ok(())
}
