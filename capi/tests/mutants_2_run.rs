//! Regression coverage for execution of the C boundary in both feature modes.
use core::ffi::{CStr, c_char};
use ricemath_astro_obs::{Error, airmass};
use ricemath_astro_obs_capi as c;

fn bytes(text: &[c_char]) -> Vec<u8> {
    text.iter().flat_map(|value| value.to_ne_bytes()).collect()
}

fn dirty_detail() -> c::RmAstroobsErrorDetail {
    c::RmAstroobsErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: 1,
        found: 1,
        index: 1,
        expected_value: 1.0,
        found_value: 1.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

fn check_numbers(detail: &c::RmAstroobsErrorDetail, code: i32) {
    assert_eq!(detail.code, code);
    assert_eq!(detail.set, 0);
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn run_preserves_core_success_in_both_precisions() -> Result<(), Box<dyn core::error::Error>> {
    // Given the included lower bound and an interior input, when exported, then core bits survive.
    for zenith in [0.0_f64, 0.5] {
        let mut out = 777.0_f64;
        let mut detail = dirty_detail();
        // SAFETY: output and detail are separate, aligned writable locals.
        let code =
            unsafe { c::rm_astroobs_airmass_plane_parallel(zenith, &raw mut out, &raw mut detail) };
        assert_eq!(code, 0);
        assert_eq!(
            out.to_bits(),
            airmass::airmass_plane_parallel(zenith)?.to_bits()
        );
        check_numbers(&detail, code);
        assert_eq!(detail.field, [0; 32]);
        assert_eq!(detail.reason, [0; 128]);
    }
    for zenith in [0.0_f32, 0.5] {
        let mut out = 777.0_f32;
        // SAFETY: output is a writable local; the optional detail pointer may be null.
        let code = unsafe {
            c::rm_astroobs_airmass_plane_parallel_f32(zenith, &raw mut out, core::ptr::null_mut())
        };
        assert_eq!(code, 0);
        assert_eq!(
            out.to_bits(),
            airmass::airmass_plane_parallel(zenith)?.to_bits()
        );
    }
    Ok(())
}

#[test]
fn run_preserves_core_error_at_excluded_bound() -> Result<(), Box<dyn core::error::Error>> {
    // Given the excluded upper bound, when exported, then error details survive and out is untouched.
    let zenith = core::f64::consts::FRAC_PI_2;
    let Err(Error::InvalidInput { name, reason }) = airmass::airmass_plane_parallel(zenith) else {
        return Err("the core must reject the upper bound".into());
    };
    let mut out = 777.0_f64;
    let mut detail = dirty_detail();
    // SAFETY: output and detail are separate, aligned writable locals.
    let code =
        unsafe { c::rm_astroobs_airmass_plane_parallel(zenith, &raw mut out, &raw mut detail) };
    assert_eq!(code, 257);
    assert_eq!(c::rm_astroobs_error_kind(code), 1);
    // SAFETY: the exported name is a static NUL-terminated string.
    assert_eq!(
        unsafe { CStr::from_ptr(c::rm_astroobs_error_kind_name(code)) },
        c"invalid_input"
    );
    assert_eq!(out.to_bits(), 777.0_f64.to_bits());
    check_numbers(&detail, code);
    assert_eq!(
        CStr::from_bytes_until_nul(&bytes(&detail.field))?.to_str()?,
        name
    );
    assert_eq!(
        CStr::from_bytes_until_nul(&bytes(&detail.reason))?.to_str()?,
        reason
    );
    assert!(
        detail
            .field
            .iter()
            .skip(name.len())
            .all(|value| *value == 0)
    );
    assert!(
        detail
            .reason
            .iter()
            .skip(reason.len())
            .all(|value| *value == 0)
    );
    Ok(())
}

#[cfg(feature = "std")]
#[test]
fn no_std_run_is_exercised_by_the_default_suite() -> Result<(), Box<dyn core::error::Error>> {
    // Given the default suite, when this test runs, then the same exports are checked without std.
    let status = std::process::Command::new(env!("CARGO"))
        .args([
            "test",
            "--offline",
            "--locked",
            "-j",
            "2",
            "--manifest-path",
            concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"),
            "--no-default-features",
            "--test",
            "mutants_2_run",
        ])
        .status()?;
    assert!(status.success(), "the C API no_std regression suite failed");
    Ok(())
}
