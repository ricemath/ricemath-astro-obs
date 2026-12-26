//! The measured-value type is the one of `ricemath-core`: it goes into a `_u` function with no
//! conversion, and the shared error changes into the local error with `?` with the same text.

use num_core::Fraction;
use num_core::measured::Measured;
use ricemath_astro_obs::airmass::airmass_plane_parallel_u;
use ricemath_astro_obs::uncertain::UncertainError;

#[test]
fn shared_measured_goes_into_u_function() {
    let z: Measured<f64> = Measured::new(0.5, 0.01).unwrap();
    let r = airmass_plane_parallel_u(z).unwrap();
    assert!(r.std_dev > 0.0);
}

#[test]
fn from_fraction_gives_exact_input() {
    let f = Fraction::new(1, 2).unwrap();
    let z = Measured::<f64>::from_fraction(f).unwrap();
    assert_eq!(z.value().to_bits(), 0.5_f64.to_bits());
    assert_eq!(z.std_dev().to_bits(), 0.0_f64.to_bits());
    assert!(airmass_plane_parallel_u(z).is_ok());
}

fn make(sd: f64) -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(1.0, sd)?)
}

#[test]
fn shared_error_keeps_text() {
    let e = make(-1.0).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
