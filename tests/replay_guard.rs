//! Proof that the replay helper rejects wrong results: a small relative error, a value for an
//! error row, a wrong input name, and the textbook difference form of the spherical airmass,
//! which cancels near the zenith for the radius ratio of the Earth.

mod common;

use ricemath_astro_obs::airmass::{airmass_plane_parallel, airmass_spherical};
use ricemath_astro_obs::{Error, Float};

#[test]
fn a_relative_error_of_1e_12_fails() {
    let r = common::replay::<f64, _>("airmass_spherical", |_, _, a| {
        airmass_spherical(a[0], a[1]).map(|x| x * (1.0 + 1e-12))
    });
    assert!(r.is_err_and(|e| e.contains("failed rows")));
}

#[test]
fn a_value_for_an_error_row_fails() {
    let r = common::replay::<f64, _>("airmass_plane_parallel", |_, _, a| {
        Ok(airmass_plane_parallel(a[0]).unwrap_or(1.0))
    });
    assert!(r.is_err_and(|e| e.contains("expected")));
}

#[test]
fn a_wrong_input_name_fails() {
    let r = common::replay::<f32, _>("airmass_spherical", |_, _, a| {
        airmass_spherical(a[0], a[1]).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })
    });
    assert!(r.is_err_and(|e| e.contains("InvalidInput")));
}

/// The textbook form `sqrt((r c)^2 + 2 r + 1) - r c` loses about `log10(2 r c^2)` digits: it
/// fails the bound, in f64 and in f32.
#[test]
fn the_textbook_difference_form_fails() {
    for_type::<f64>();
    for_type::<f32>();
}

fn for_type<T: Float + core::str::FromStr>() {
    let r = common::replay::<T, _>("airmass_spherical", |_, _, a| {
        let &[z, ratio] = a else {
            return Err(Error::NoValue {
                reason: "two arguments",
            });
        };
        airmass_spherical(z, ratio)?;
        let rc = ratio * z.cos();
        Ok((rc * rc + T::TWO * ratio + T::ONE).sqrt() - rc)
    });
    assert!(r.is_err_and(|e| e.contains("route O")));
}
