//! Uncertain C calls of the functions that take the settings block: the value has the bits of the
//! plain `_with` call, and `_u` and `_propagate` agree on the standard deviation.
use core::ptr::{null, null_mut};

use ricemath_astro_obs::settings::Settings;
use ricemath_astro_obs::{dust, uncertain::Measured};
use ricemath_astro_obs_capi as c;

fn block() -> Vec<u64> {
    let mut b = vec![0_u64; c::settings::rm_astroobs_settings_size().div_ceil(8)];
    // SAFETY: the block has the size and the alignment that the library names.
    let code =
        unsafe { c::settings::rm_astroobs_settings_default(b.as_mut_ptr().cast(), null_mut()) };
    assert_eq!(code, 0);
    b
}

#[test]
fn magnitude_with_u_and_propagate_agree_with_plain_and_rust() {
    let b = block();
    let e = c::measured::RmMeasured {
        value: 0.1,
        std_dev: 0.01,
    };
    let mut y = c::measured::RmMeasuredOut {
        value: 0.0,
        std_dev: 0.0,
        note: -1,
    };
    // SAFETY: the block is valid; `y` is valid for one write.
    let code = unsafe {
        c::settings::rm_astroobs_dust_extinction_magnitude_with_u(
            b.as_ptr().cast(),
            0.55,
            e,
            &raw mut y,
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    let plain = dust::dust_extinction_magnitude_with(&Settings::DEFAULT, 0.55, 0.1).unwrap();
    assert_eq!(y.value.to_bits(), plain.to_bits());
    let r = dust::dust_extinction_magnitude_with_u(
        &Settings::DEFAULT,
        0.55,
        Measured::new(0.1, 0.01).unwrap(),
    )
    .unwrap();
    assert_eq!(y.std_dev.to_bits(), r.std_dev.to_bits());
    let (mut v, mut s, mut n, mut g) = (0.0, 0.0, -1, [0.0]);
    // SAFETY: the pointers are valid for the sizes in the contract.
    let code = unsafe {
        c::settings::rm_astroobs_dust_extinction_magnitude_with_propagate(
            b.as_ptr().cast(),
            0.55,
            [0.1].as_ptr(),
            [0.01].as_ptr(),
            null(),
            &raw mut v,
            &raw mut s,
            &raw mut n,
            g.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(v.to_bits(), plain.to_bits());
    assert!((s - y.std_dev).abs() <= 1e-15 * y.std_dev);
    assert!(g[0] > 0.0);
}

#[test]
fn stellar_with_u_and_propagate_agree_and_bad_input_is_refused() {
    let b = block();
    let e = c::measured::RmMeasured {
        value: 1.0,
        std_dev: 0.0,
    };
    let mut y = c::measured::RmMeasuredOut {
        value: 0.0,
        std_dev: 0.0,
        note: -1,
    };
    // SAFETY: the block is valid; `y` is valid for one write.
    let code = unsafe {
        c::settings::rm_astroobs_stellar_colour_excess_with_u(
            b.as_ptr().cast(),
            e,
            &raw mut y,
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    let plain = dust::stellar_colour_excess_with(&Settings::DEFAULT, 1.0).unwrap();
    assert_eq!(y.value.to_bits(), plain.to_bits());
    assert_eq!(y.std_dev, 0.03);
    let (mut v, mut s, mut n) = (0.0, 0.0, -1);
    // SAFETY: the pointers are valid for the sizes in the contract.
    let code = unsafe {
        c::settings::rm_astroobs_stellar_colour_excess_with_propagate(
            b.as_ptr().cast(),
            [1.0].as_ptr(),
            [0.0].as_ptr(),
            null(),
            &raw mut v,
            &raw mut s,
            &raw mut n,
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!((v.to_bits(), s), (plain.to_bits(), 0.03));
    let neg = c::measured::RmMeasured {
        value: 1.0,
        std_dev: -1.0,
    };
    // SAFETY: as above.
    let code = unsafe {
        c::settings::rm_astroobs_stellar_colour_excess_with_u(
            b.as_ptr().cast(),
            neg,
            &raw mut y,
            null_mut(),
        )
    };
    assert_ne!(code, 0);
    // SAFETY: a null block is refused, not read.
    let code = unsafe {
        c::settings::rm_astroobs_stellar_colour_excess_with_u(null(), e, &raw mut y, null_mut())
    };
    assert_ne!(code, 0);
}
