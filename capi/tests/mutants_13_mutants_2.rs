//! Caller-visible checks that support the equivalence of the `mutants_2_run` helper mutants.
use core::ffi::{CStr, c_char};
use ricemath_astro_obs::{Error, extinction};
use ricemath_astro_obs_capi as c;

/// A detail with every field set to a value that the export must replace.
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

/// The text of `actual` is `expected`, then only NUL up to the end of the buffer.
fn text_is(actual: &[c_char], expected: &str) {
    assert!(expected.len() < actual.len());
    let bytes: Vec<u8> = actual.iter().map(|v| v.to_ne_bytes()[0]).collect();
    let (head, tail) = bytes.split_at(expected.len());
    assert_eq!(head, expected.as_bytes());
    assert!(tail.iter().all(|b| *b == 0));
}

/// The detail has `code`, no `set` bit, zero numbers and the given texts; kind and name match.
fn detail_is(d: &c::RmAstroobsErrorDetail, code: i32, field: &str, reason: &str, name: &CStr) {
    assert_eq!(d.code, code);
    assert_eq!(d.set, 0);
    assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
    assert_eq!(d.expected_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(d.found_value.to_bits(), 0.0_f64.to_bits());
    text_is(&d.field, field);
    text_is(&d.reason, reason);
    assert_eq!(c::rm_astroobs_error_kind(code), code & 255);
    // SAFETY: the export returns a static NUL-terminated string for every status.
    let actual = unsafe { CStr::from_ptr(c::rm_astroobs_error_kind_name(code)) };
    assert_eq!(actual, name);
}

/// Inputs and the exact status of each: in range, bad optical depth, bad airmass.
const CASES: [(f64, f64, i32); 5] = [
    (0.0, 1.0, 0),
    (0.5, 2.0, 0),
    (-1.0, 1.0, 257),
    (-0.0, 1.0, 0),
    (0.5, -1.0, 513),
];

#[test]
fn transmission_f64_replaces_poisoned_detail_for_either_code_sign() -> Result<(), Error> {
    // Given either sentinel sign, when each input pair runs, then status and detail match the core.
    for initial in [-1, 1] {
        for (tau, x, want) in CASES {
            let mut detail = poisoned(initial);
            let mut out = 777.0_f64;
            // SAFETY: output and detail are separate, aligned writable locals.
            let code =
                unsafe { c::rm_astroobs_transmission(tau, x, &raw mut out, &raw mut detail) };
            assert_eq!(code, want);
            match extinction::transmission(tau, x) {
                Ok(v) => {
                    assert_eq!(out.to_bits(), v.to_bits());
                    detail_is(&detail, 0, "", "", c"ok");
                }
                Err(Error::InvalidInput { name, reason }) => {
                    assert_eq!(out.to_bits(), 777.0_f64.to_bits());
                    detail_is(&detail, want, name, reason, c"invalid_input");
                }
                Err(e) => return Err(e),
            }
        }
    }
    Ok(())
}

#[test]
fn transmission_f32_replaces_poisoned_detail_for_either_code_sign() -> Result<(), Error> {
    // Given either sentinel sign, when the f32 export runs, then status and detail match the core.
    for initial in [-1, 1] {
        for (tau, x, want) in [
            (0.0_f32, 1.0_f32, 0),
            (0.5, 2.0, 0),
            (-1.0, 1.0, 257),
            (0.5, -1.0, 513),
        ] {
            let mut detail = poisoned(initial);
            let mut out = 777.0_f32;
            // SAFETY: output and detail are separate, aligned writable locals.
            let code =
                unsafe { c::rm_astroobs_transmission_f32(tau, x, &raw mut out, &raw mut detail) };
            assert_eq!(code, want);
            match extinction::transmission(tau, x) {
                Ok(v) => {
                    assert_eq!(out.to_bits(), v.to_bits());
                    detail_is(&detail, 0, "", "", c"ok");
                }
                Err(Error::InvalidInput { name, reason }) => {
                    assert_eq!(out.to_bits(), 777.0_f32.to_bits());
                    detail_is(&detail, want, name, reason, c"invalid_input");
                }
                Err(e) => return Err(e),
            }
        }
    }
    Ok(())
}

#[test]
fn transmission_null_out_replaces_poisoned_detail() {
    // Given a null output pointer, when the export runs, then the null-pointer detail is written.
    for initial in [-1, 1] {
        let mut detail = poisoned(initial);
        // SAFETY: a null output is allowed and reported; detail is an aligned writable local.
        let code = unsafe {
            c::rm_astroobs_transmission(0.5, 2.0, core::ptr::null_mut(), &raw mut detail)
        };
        assert_eq!(code >> 8, 3);
        detail_is(&detail, code, "out", "the pointer is null", c"null_pointer");
    }
}
