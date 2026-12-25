//! The ratio example of docs/guide/numbers-with-an-uncertainty.md runs here and prints what the page shows.

use ricemath_astro_obs::magnitude::magnitude_from_flux_ratio_u;
use ricemath_astro_obs::uncertain::{Measured, UncertainError};

#[test]
fn ratio_example_prints_the_page_numbers() -> Result<(), UncertainError> {
    // Given the flux ratio 4.0 with std_dev 0.4, when the guide example runs, then it prints the numbers of the page.
    let ratio = Measured::new(4.0_f64, 0.4)?;
    let magnitude = magnitude_from_flux_ratio_u(ratio)?;
    let line = format!(
        "magnitude = {:.4} +/- {:.4}",
        magnitude.value, magnitude.std_dev
    );
    assert_eq!(line, "magnitude = -1.5051 +/- 0.1086");
    Ok(())
}
