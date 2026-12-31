//! Runs the Rust examples on the worked examples page and checks their printed results.

use std::path::PathBuf;

fn examples_page() -> Option<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/pages");
    if !folder.is_dir() {
        println!("SKIP: docs/pages is not included in this crate package");
        return None;
    }
    Some(std::fs::read_to_string(folder.join("examples.md")).expect("worked examples page exists"))
}

#[test]
fn worked_examples_have_three_runnable_rust_blocks_and_matching_results() {
    let Some(page) = examples_page() else { return };
    let blocks = page
        .split("```rust\n")
        .skip(1)
        .filter_map(|tail| tail.split_once("\n```"));
    let blocks: Vec<_> = blocks.map(|(body, _)| body).collect();
    assert_eq!(blocks.len(), 3);
    assert!(blocks[0].contains("airmass_spherical(1.2_f64, 758.0)"));
    assert!(blocks[1].contains("flux_density_from_ab(20.0_f64)"));
    assert!(blocks[2].contains("signal_to_noise(100.0_f64, 20.0, 0.01, 5.0, 25.0, 60.0)"));
    use ricemath_astro_obs::airmass_spherical;
    use ricemath_astro_obs::{ab_magnitude, exposure_time, flux_density_from_ab};
    use ricemath_astro_obs::{flux_density_from_st, flux_lambda_from_nu, flux_nu_from_lambda};
    use ricemath_astro_obs::{observed_magnitude, signal_to_noise, st_magnitude};
    let airmass = airmass_spherical(1.2_f64, 758.0).expect("valid airmass inputs");
    let observed = observed_magnitude(12.0, 0.2, airmass).expect("valid magnitude inputs");
    let flux_nu = flux_density_from_ab(20.0_f64).expect("valid AB magnitude");
    let flux_lambda = flux_lambda_from_nu(flux_nu, 5500.0).expect("valid wavelength");
    let recovered =
        ab_magnitude(flux_nu_from_lambda(flux_lambda, 5500.0).expect("valid wavelength"))
            .expect("valid flux density");
    let st = st_magnitude(flux_lambda).expect("valid ST flux density");
    let st_flux = flux_density_from_st(st).expect("valid ST magnitude");
    let snr = signal_to_noise(100.0_f64, 20.0, 0.01, 5.0, 25.0, 60.0).expect("valid camera inputs");
    let seconds = exposure_time(snr, 100.0, 20.0, 0.01, 5.0, 25.0).expect("valid exposure inputs");
    let outputs = [
        format!("airmass={airmass:.4}, observed={observed:.4} mag"),
        format!(
            "f_nu={flux_nu:.6} Jy, recovered AB={recovered:.4} mag, ST flux={st_flux:.6e} erg s^-1 cm^-2 A^-1"
        ),
        format!("signal-to-noise={snr:.4}, exposure={seconds:.2} s"),
    ];
    let result_blocks: Vec<_> = page
        .split("Printed result:\n\n```text\n")
        .skip(1)
        .filter_map(|tail| tail.split_once("\n```"))
        .map(|(body, _)| body)
        .collect();
    assert_eq!(
        result_blocks,
        outputs.iter().map(String::as_str).collect::<Vec<_>>()
    );
}
