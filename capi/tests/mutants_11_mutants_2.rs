//! Caller-visible checks supporting the test-helper equivalence classification.
use core::ffi::{CStr, c_char};
use ricemath_astro_obs::{Error, airmass};
use ricemath_astro_obs_capi as c;

fn poisoned_detail(code: i32) -> c::RmAstroobsErrorDetail {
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

fn assert_text(actual: &[c_char], expected: &str) {
    let bytes: Vec<_> = actual.iter().map(|value| value.to_ne_bytes()[0]).collect();
    assert!(bytes.len() > expected.len());
    assert!(
        bytes
            .iter()
            .copied()
            .take(expected.len())
            .eq(expected.bytes())
    );
    assert!(bytes.iter().skip(expected.len()).all(|value| *value == 0));
}

fn assert_detail(detail: &c::RmAstroobsErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!(detail.code, code);
    assert_eq!(detail.set, 0);
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
    assert_text(&detail.field, field);
    assert_text(&detail.reason, reason);
    let (kind, name) = if code == 0 {
        (0, c"ok")
    } else {
        assert_eq!(code, 513);
        (1, c"invalid_input")
    };
    assert_eq!(c::rm_astroobs_error_kind(code), kind);
    // SAFETY: the export returns a static NUL-terminated string for every status.
    let actual = unsafe { CStr::from_ptr(c::rm_astroobs_error_kind_name(code)) };
    assert_eq!(actual, name);
}

#[test]
fn spherical_f64_replaces_poisoned_detail_independently_of_code_sign() -> Result<(), Error> {
    // Given either sentinel sign, when radius is zero or positive, then all detail fields are replaced.
    for initial in [-1, 1] {
        for radius in [0.0_f64, 1.0] {
            let mut detail = poisoned_detail(initial);
            let mut out = -0.0_f64;
            // SAFETY: output and detail are separate, aligned writable locals.
            let code = unsafe {
                c::rm_astroobs_airmass_spherical(0.0, radius, &raw mut out, &raw mut detail)
            };
            match airmass::airmass_spherical(0.0_f64, radius) {
                Ok(expected) => {
                    assert_eq!(code, 0);
                    assert_eq!(out.to_bits(), expected.to_bits());
                    assert_detail(&detail, code, "", "");
                }
                Err(Error::InvalidInput { name, reason }) => {
                    assert_eq!(code, 513);
                    assert_eq!(out.to_bits(), (-0.0_f64).to_bits());
                    assert_detail(&detail, code, name, reason);
                }
                Err(error) => return Err(error),
            }
        }
    }
    Ok(())
}

#[test]
fn spherical_f32_replaces_poisoned_detail_independently_of_code_sign() -> Result<(), Error> {
    // Given either sentinel sign, when the f32 export runs, then status, bits and details match core.
    for initial in [-1, 1] {
        for radius in [0.0_f32, 1.0] {
            let mut detail = poisoned_detail(initial);
            let mut out = -0.0_f32;
            // SAFETY: output and detail are separate, aligned writable locals.
            let code = unsafe {
                c::rm_astroobs_airmass_spherical_f32(0.0, radius, &raw mut out, &raw mut detail)
            };
            match airmass::airmass_spherical(0.0_f32, radius) {
                Ok(expected) => {
                    assert_eq!(code, 0);
                    assert_eq!(out.to_bits(), expected.to_bits());
                    assert_detail(&detail, code, "", "");
                }
                Err(Error::InvalidInput { name, reason }) => {
                    assert_eq!(code, 513);
                    assert_eq!(out.to_bits(), (-0.0_f32).to_bits());
                    assert_detail(&detail, code, name, reason);
                }
                Err(error) => return Err(error),
            }
        }
    }
    Ok(())
}
