//! Independent C caller checks for the test-helper mutation equivalences.
use core::ffi::{CStr, c_char};
use ricemath_astro_obs::{Error, airmass};
use ricemath_astro_obs_capi as c;

#[test]
fn either_initial_code_is_overwritten_at_both_bounds() -> Result<(), Error> {
    // Given either sentinel sign, when a bound is exported, then all detail fields are replaced.
    for initial_code in [-1, 1] {
        for zenith in [0.0_f64, core::f64::consts::FRAC_PI_2] {
            let mut detail = c::RmAstroobsErrorDetail {
                code: initial_code,
                set: u32::MAX,
                expected: u64::MAX,
                found: u64::MAX,
                index: u64::MAX,
                expected_value: -1.0,
                found_value: -1.0,
                field: [1; 32],
                reason: [1; 128],
            };
            let mut out = 777.0_f64;
            // SAFETY: output and detail are distinct, aligned writable locals.
            let code = unsafe {
                c::rm_astroobs_airmass_plane_parallel(zenith, &raw mut out, &raw mut detail)
            };
            let (expected_code, field, reason) = match airmass::airmass_plane_parallel(zenith) {
                Ok(expected) => {
                    assert_eq!(out.to_bits(), expected.to_bits());
                    (0, "", "")
                }
                Err(Error::InvalidInput { name, reason }) => {
                    assert_eq!(out.to_bits(), 777.0_f64.to_bits());
                    (257, name, reason)
                }
                Err(error) => return Err(error),
            };
            assert_eq!(code, expected_code);
            assert_eq!(detail.code, expected_code);
            assert_eq!(detail.set, 0);
            assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
            assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
            assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
            let field_bytes = detail.field.map(|value| value.to_ne_bytes()[0]);
            let reason_bytes = detail.reason.map(|value| value.to_ne_bytes()[0]);
            assert_eq!(&field_bytes[..field.len()], field.as_bytes());
            assert!(field_bytes[field.len()..].iter().all(|value| *value == 0));
            assert_eq!(&reason_bytes[..reason.len()], reason.as_bytes());
            assert!(reason_bytes[reason.len()..].iter().all(|value| *value == 0));
        }
    }
    Ok(())
}

#[test]
fn exported_kind_names_decode_full_codes() {
    // Given every documented kind, when high bits vary, then the low byte and exact name survive.
    for (kind, expected) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"no_value"),
        (3, c"null_pointer"),
        (4, c"panic"),
        (5, c"unknown_error"),
        (255, c"unknown"),
    ] {
        for high in [0, 256, 512, -256] {
            let code = high + kind;
            assert_eq!(c::rm_astroobs_error_kind(code), kind);
            // SAFETY: the export returns a static NUL-terminated string for every code.
            let actual = unsafe { CStr::from_ptr(c::rm_astroobs_error_kind_name(code)) };
            assert_eq!(actual, expected);
        }
    }
}

#[test]
fn detail_text_reserves_the_last_byte_and_truncates_utf8() {
    // Given exact and overlong texts, when details are built, then both arrays end in NUL.
    for (field, reason, expected_field, expected_reason) in [
        ("", "", "", ""),
        (
            "abcdefghijklmnopqrstuvwxyzABCDE",
            concat!(
                "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz",
                "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvw"
            ),
            "abcdefghijklmnopqrstuvwxyzABCDE",
            concat!(
                "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz",
                "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvw"
            ),
        ),
        (
            "abcdefghijklmnopqrstuvwxyzABCDEZ",
            concat!(
                "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz",
                "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwZ"
            ),
            "abcdefghijklmnopqrstuvwxyzABCDE",
            concat!(
                "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz",
                "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvw"
            ),
        ),
        (
            "abcdefghijklmnopqrstuvwxyzABCDé",
            concat!(
                "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz",
                "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvé"
            ),
            "abcdefghijklmnopqrstuvwxyzABCD",
            concat!(
                "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz",
                "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuv"
            ),
        ),
    ] {
        let detail = c::fault_of(
            &Error::InvalidInput {
                name: field,
                reason,
            },
            &[],
        )
        .detail();
        assert_eq!(detail.code, 1);
        assert_eq!(detail.set, 0);
        for (actual, expected) in [
            (detail.field.as_slice(), expected_field),
            (detail.reason.as_slice(), expected_reason),
        ] {
            let bytes: Vec<u8> = actual
                .iter()
                .map(|value: &c_char| value.to_ne_bytes()[0])
                .collect();
            assert_eq!(bytes.last(), Some(&0));
            assert_eq!(&bytes[..expected.len()], expected.as_bytes());
            assert!(bytes[expected.len()..].iter().all(|value| *value == 0));
        }
    }
}
