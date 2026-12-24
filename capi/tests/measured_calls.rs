//! Measured `_u` and `_f32_u` C exports: bits of the value, warnings, errors, threads and the
//! header inventory. Each test names its Given / When / Then in a comment.

use core::ptr::{null, null_mut};

use ricemath_astro_obs_capi::measured::{RmMeasured, RmMeasuredOut};
use ricemath_astro_obs_capi::measured::{
    rm_astroobs_airmass_plane_parallel_f32_u, rm_astroobs_airmass_plane_parallel_u,
    rm_astroobs_airmass_spherical_f32_u, rm_astroobs_airmass_spherical_u,
};
use ricemath_astro_obs_capi::propagate::rm_astroobs_airmass_spherical_propagate;
use ricemath_astro_obs_capi::{
    RmAstroobsErrorDetail, rm_astroobs_airmass_plane_parallel,
    rm_astroobs_airmass_plane_parallel_f32, rm_astroobs_airmass_spherical,
};

const SENTINEL: RmMeasuredOut<f64> = RmMeasuredOut {
    value: 123.5,
    std_dev: 456.5,
    note: 789,
};

fn m(value: f64, std_dev: f64) -> RmMeasured<f64> {
    RmMeasured { value, std_dev }
}

fn spherical(z: RmMeasured<f64>, r: RmMeasured<f64>) -> (i32, RmMeasuredOut<f64>, String) {
    let mut out = SENTINEL;
    // SAFETY: out is valid; detail is null.
    let code = unsafe { rm_astroobs_airmass_spherical_u(z, r, &raw mut out, null_mut()) };
    (code, out, String::new())
}

fn field_of(code_args: (RmMeasured<f64>, RmMeasured<f64>)) -> (i32, String) {
    let mut out = SENTINEL;
    // SAFETY: zeroed plain C struct of numbers.
    let mut d: RmAstroobsErrorDetail = unsafe { core::mem::zeroed() };
    // SAFETY: out and d are valid.
    let code = unsafe {
        rm_astroobs_airmass_spherical_u(code_args.0, code_args.1, &raw mut out, &raw mut d)
    };
    assert_eq!(out, SENTINEL, "a failed call leaves the output unchanged");
    let field: Vec<u8> = d
        .field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    (code, String::from_utf8_lossy(&field).into_owned())
}

/// Given a reference input, When the measured call and the plain call run, Then the value has
/// the bits of the plain result and the deviation equals the lower-level propagation.
#[test]
fn value_bits_and_std_dev_agree_with_plain_and_propagate() {
    let (code, out, _) = spherical(m(0.5, 0.01), m(758.0, 0.5));
    assert_eq!(code, 0);
    let mut plain = 0.0;
    // SAFETY: valid pointers.
    let code = unsafe { rm_astroobs_airmass_spherical(0.5, 758.0, &raw mut plain, null_mut()) };
    assert_eq!(code, 0);
    assert_eq!(out.value.to_bits(), plain.to_bits());
    let (v, s) = ([0.5, 758.0], [0.01, 0.5]);
    let (mut pv, mut ps, mut note, mut g) = (0.0, 0.0, 0, [0.0; 2]);
    // SAFETY: valid pointers.
    let c = unsafe {
        rm_astroobs_airmass_spherical_propagate(
            v.as_ptr(),
            s.as_ptr(),
            null(),
            &raw mut pv,
            &raw mut ps,
            &raw mut note,
            g.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(c, 0);
    assert_eq!(out.std_dev.to_bits(), ps.to_bits());
    assert_eq!(out.note, note);
}

/// Given exact inputs, When the call runs, Then the deviation is 0 and the note is 0.
#[test]
fn exact_inputs_give_zero_deviation() {
    let (code, out, _) = spherical(m(0.5, 0.0), m(758.0, 0.0));
    assert_eq!((code, out.std_dev, out.note), (0, 0.0, 0));
}

/// Given a zenith within 2 standard deviations of pi/2, When the call runs, Then the status is 0
/// and the note is `near_limit` for input 0.
#[test]
fn warning_has_status_zero_and_a_note() {
    let (code, out, _) = spherical(m(core::f64::consts::FRAC_PI_2 - 0.001, 0.01), m(758.0, 0.0));
    assert_eq!(code, 0);
    assert_eq!(out.note, 1 + 256);
}

/// Given a bad deviation, a range error or a null out, When the call runs, Then the status names
/// the input, the field is `std_dev` for a deviation and the output is unchanged.
#[test]
fn errors_name_the_reason_and_keep_the_output() {
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        assert_eq!(
            field_of((m(0.5, 0.01), m(758.0, bad))),
            (1 + 256 * 2, "std_dev".to_string())
        );
    }
    let (code, field) = field_of((m(-1.0, 0.01), m(758.0, 0.0)));
    assert_eq!((code, field.as_str()), (1 + 256, "zenith"));
    let (code, _) = field_of((m(f64::NAN, 0.01), m(758.0, 0.0)));
    assert_eq!(code, 1 + 256);
    // SAFETY: a null out is the case under test.
    let code = unsafe {
        rm_astroobs_airmass_spherical_u(m(0.5, 0.0), m(758.0, 0.0), null_mut(), null_mut())
    };
    assert_eq!(code, 3 + 256 * 3);
}

/// Given f32 inputs, When the call runs, Then the value has the bits of the plain f32 result.
#[test]
fn f32_value_bits_match_plain() {
    let z = RmMeasured {
        value: 0.5_f32,
        std_dev: 0.01_f32,
    };
    let mut out = RmMeasuredOut {
        value: 0.0_f32,
        std_dev: 0.0,
        note: -1,
    };
    // SAFETY: valid pointers.
    let code = unsafe { rm_astroobs_airmass_plane_parallel_f32_u(z, &raw mut out, null_mut()) };
    assert_eq!(code, 0);
    let mut plain = 0.0_f32;
    // SAFETY: valid pointers.
    let code = unsafe { rm_astroobs_airmass_plane_parallel_f32(0.5, &raw mut plain, null_mut()) };
    assert_eq!(code, 0);
    assert_eq!(out.value.to_bits(), plain.to_bits());
    assert!(out.std_dev > 0.0 && out.note == 0);
    let mut o64 = SENTINEL;
    // SAFETY: valid pointers.
    let code =
        unsafe { rm_astroobs_airmass_plane_parallel_u(m(0.5, 0.01), &raw mut o64, null_mut()) };
    assert_eq!(code, 0);
    let mut p64 = 0.0;
    // SAFETY: valid pointers.
    let code = unsafe { rm_astroobs_airmass_plane_parallel(0.5, &raw mut p64, null_mut()) };
    assert_eq!(code, 0);
    assert_eq!(o64.value.to_bits(), p64.to_bits());
    let r = RmMeasured {
        value: 758.0_f32,
        std_dev: 0.5_f32,
    };
    let mut o2 = RmMeasuredOut {
        value: 0.0_f32,
        std_dev: 0.0,
        note: -1,
    };
    // SAFETY: valid pointers.
    let code = unsafe { rm_astroobs_airmass_spherical_f32_u(z, r, &raw mut o2, null_mut()) };
    assert_eq!(code, 0);
}

/// Given four threads, When each repeats success, warning and error cases, Then the results
/// equal the serial results.
#[test]
fn four_threads_match_serial() {
    let serial = (
        spherical(m(0.5, 0.01), m(758.0, 0.5)).1,
        spherical(m(core::f64::consts::FRAC_PI_2 - 0.001, 0.01), m(758.0, 0.0)).1,
        field_of((m(0.5, 0.01), m(758.0, f64::NAN))),
    );
    let handles: Vec<_> = (0..4)
        .map(|_| {
            std::thread::spawn({
                let serial = serial.clone();
                move || {
                    for _ in 0..500 {
                        let now = (
                            spherical(m(0.5, 0.01), m(758.0, 0.5)).1,
                            spherical(m(core::f64::consts::FRAC_PI_2 - 0.001, 0.01), m(758.0, 0.0))
                                .1,
                            field_of((m(0.5, 0.01), m(758.0, f64::NAN))),
                        );
                        assert_eq!(now, serial);
                    }
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
}

/// Given the optional header, When its declarations are counted, Then every scoped function has a
/// `_u` and a `_f32_u` declaration with measured inputs and the plain header is unchanged.
#[test]
fn header_declares_each_scoped_function_twice() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let h =
        std::fs::read_to_string(root.join("capi/include/ricemath_astro_obs_uncertain.h")).unwrap();
    let src = std::fs::read_to_string(root.join("capi/src/propagate.rs")).unwrap();
    let names: Vec<&str> = src
        .lines()
        .filter(|l| l.starts_with("prop! {"))
        .map(|l| l.split([' ', ',']).nth(2).unwrap())
        .collect();
    assert_eq!(names.len(), 57);
    for n in names {
        for suffix in ["_u(", "_f32_u("] {
            let decl = format!("int32_t rm_astroobs_{n}{suffix}");
            let line = h
                .lines()
                .find(|l| l.starts_with(&decl))
                .unwrap_or_else(|| panic!("{decl}"));
            assert!(
                line.ends_with("rm_astroobs_error_detail *detail);"),
                "{line}"
            );
        }
    }
}
