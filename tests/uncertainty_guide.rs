//! The examples of docs/guide/numbers-with-an-uncertainty.md run and print what the page shows.

use ricemath_astro_obs::airmass::{airmass_spherical, airmass_spherical_u};
use ricemath_astro_obs::uncertain::Measured;

#[test]
fn probe() -> Result<(), ricemath_astro_obs::uncertain::UncertainError> {
    let zenith = Measured::new(1.2_f64, 0.01)?;
    let ratio = Measured::exact(758.0_f64);
    let y = airmass_spherical_u(zenith, ratio)?;
    println!("A {y} {}", airmass_spherical(1.2, 758.0)?);
    let near = airmass_spherical_u(Measured::new(1.565_f64, 0.01)?, ratio)?;
    println!("B {near}");
    let bad = Measured::new(1.2_f64, -0.01);
    println!("C {}", bad.unwrap_err());
    Ok(())
}
