//! Number-form generation and checked boundary behavior.
use std::process::Command;

#[test]
fn c_number_forms_cover_the_index() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let output = Command::new("python3")
        .args(["-I", "tools/gen_c_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

use ricemath_astro_obs_capi::number_forms::*;
use ricemath_astro_obs_capi::*;

#[test]
fn rounded_forms_refuse_unrepresentable_integers_and_zero_denominators() {
    let mut out = 77.0_f64;
    let mut detail = core::mem::MaybeUninit::<RmAstroobsErrorDetail>::uninit();
    for x in [
        RmRatio {
            num: 9_007_199_254_740_993,
            den: 1,
        },
        RmRatio { num: 1, den: 0 },
        RmRatio {
            num: -9_007_199_254_740_993,
            den: -1,
        },
    ] {
        // SAFETY: both outputs are writable, aligned and disjoint locals.
        let code = unsafe {
            rm_astroobs_observed_magnitude_ratio(
                x,
                RmRatio { num: 0, den: 1 },
                RmRatio { num: 1, den: 1 },
                &raw mut out,
                detail.as_mut_ptr(),
            )
        };
        assert_eq!(rm_astroobs_error_kind(code), RM_ASTROOBS_INVALID_INPUT);
        assert_eq!(out.to_bits(), 77.0_f64.to_bits());
        // SAFETY: the function writes the supplied detail on every call.
        let written = unsafe { detail.assume_init() };
        assert_eq!(written.code, code);
        assert_eq!(written.field[0], core::ffi::c_char::from_ne_bytes(*b"m"));
    }
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_astroobs_observed_magnitude_i64(
            9_007_199_254_740_993,
            0,
            1,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rm_astroobs_error_kind(code), RM_ASTROOBS_INVALID_INPUT);
    // SAFETY: null output and detail are permitted and checked.
    let code = unsafe {
        rm_astroobs_observed_magnitude_i64(1, 0, 1, core::ptr::null_mut(), core::ptr::null_mut())
    };
    assert_eq!(code, RM_ASTROOBS_NULL_POINTER + 1024);
}

#[test]
fn exact_forms_keep_large_integers_and_refuse_output_overflow() {
    let mut out = RmRatio { num: 17, den: 19 };
    // SAFETY: output is writable and detail is null.
    assert_eq!(
        // SAFETY: output is a writable local and detail is null.
        unsafe {
            rm_astroobs_plate_scale_i64(9_007_199_254_740_993, &raw mut out, core::ptr::null_mut())
        },
        0
    );
    assert_eq!(
        out,
        RmRatio {
            num: 1,
            den: 9_007_199_254_740_993
        }
    );
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_astroobs_line_width_km_s_i64(i64::MAX, 1, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(code, RM_ASTROOBS_NO_VALUE);
    assert_eq!(out.den, 9_007_199_254_740_993);
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_astroobs_plate_scale_ratio(
            RmRatio { num: 1, den: 0 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rm_astroobs_error_kind(code), RM_ASTROOBS_INVALID_INPUT);
}

#[test]
fn single_precision_rejects_results_above_its_range() {
    let mut out = 17.0_f32;
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_astroobs_stellar_colour_excess_f32(f32::MAX, 2.0, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(code, RM_ASTROOBS_NO_VALUE);
    assert_eq!(out.to_bits(), 17.0_f32.to_bits());
}

#[test]
fn settings_number_forms_check_the_block_before_reading_it() {
    let mut out = 17.0_f64;
    // SAFETY: null settings is checked; output is a writable local and detail is null.
    let code = unsafe {
        rm_astroobs_stellar_colour_excess_with_i64(
            core::ptr::null(),
            1,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_ASTROOBS_NULL_POINTER + 256);
    assert_eq!(out.to_bits(), 17.0_f64.to_bits());
    let block = ricemath_astro_obs::settings::Settings::DEFAULT;
    let misaligned = (&raw const block).cast::<u8>().wrapping_add(1);
    // SAFETY: misalignment is checked before a read; output and detail meet their contracts.
    let code = unsafe {
        rm_astroobs_stellar_colour_excess_with_i64(
            misaligned,
            1,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_ASTROOBS_INVALID_INPUT + 256);
    assert_eq!(out.to_bits(), 17.0_f64.to_bits());
}
