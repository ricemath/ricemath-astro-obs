//! Uncertainty completion marks and analytic propagation for the remaining list functions.
#![cfg(test)]

use ricemath_astro_obs::magnitude::{magnitude_total, magnitude_total_u};
use ricemath_astro_obs::uncertain::{Measured, UncertainError};
use std::path::Path;

#[test]
fn named_functions_have_completed_uncertainty_marks() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        eprintln!("number-form lists are absent from the unpacked package");
        return;
    }
    for (module, name) in [
        ("extinction", "langley_fit"),
        ("magnitude", "magnitude_total"),
    ] {
        let text =
            std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        let mut lines = text.lines();
        let reason = lines
            .next()
            .unwrap()
            .split('\t')
            .position(|c| c == "reason")
            .unwrap();
        let row = lines
            .find(|line| line.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("missing {module}::{name}"));
        assert!(
            !row.split('\t').nth(reason).unwrap().contains("to do"),
            "{module}::{name}"
        );
    }
}

#[test]
fn total_matches_plain_bits_and_analytic_flux_weights() {
    for values in [
        vec![12.0],
        vec![12.0, 12.0],
        vec![10.0, 11.0, 12.0],
        vec![-300.0, -290.0],
        vec![300.0, 310.0],
        vec![0.0, 1000.0],
    ] {
        let measured: Vec<_> = values
            .iter()
            .map(|&v| Measured::new(v, 0.01).unwrap())
            .collect();
        let mut work = vec![0.0; values.len()];
        let out = magnitude_total_u(&measured, &mut work).unwrap();
        assert_eq!(
            out.value.to_bits(),
            magnitude_total(&values).unwrap().to_bits()
        );
        let lo = values.iter().copied().fold(f64::INFINITY, f64::min);
        let flux: Vec<_> = values
            .iter()
            .map(|m| 10.0_f64.powf(-0.4 * (m - lo)))
            .collect();
        let sum: f64 = flux.iter().sum();
        let expected = flux
            .iter()
            .map(|f| (0.01 * f / sum).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!((out.std_dev / expected - 1.0).abs() <= 1e-6);
        assert!(out.warning.is_none());
    }
}

#[test]
fn total_handles_exact_and_unequal_uncertainties_and_workspace_errors() {
    let measured = [
        Measured::new(10.0, 0.0).unwrap(),
        Measured::new(10.0, 0.2).unwrap(),
    ];
    let out = magnitude_total_u(&measured, &mut [0.0; 2]).unwrap();
    assert!((out.std_dev - 0.1).abs() < 1e-15);
    let exact = [Measured::new(10.0, 0.0).unwrap(); 2];
    assert_eq!(
        magnitude_total_u(&exact, &mut [0.0; 2])
            .unwrap()
            .std_dev
            .to_bits(),
        0.0_f64.to_bits()
    );
    for length in [0, 1, 3] {
        assert!(matches!(
            magnitude_total_u(&measured, &mut vec![0.0; length]),
            Err(UncertainError::Plain(_))
        ));
    }
    assert!(matches!(
        magnitude_total_u(&[], &mut []),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn total_preserves_errors_and_extreme_standard_deviations() {
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let error = magnitude_total_u(&[Measured::exact(v)], &mut [0.0]).unwrap_err();
        assert_eq!(
            error,
            UncertainError::Plain(magnitude_total(&[v]).unwrap_err())
        );
    }
    for sd in [1e-300, 1e300] {
        let out = magnitude_total_u(&[Measured::new(12.0, sd).unwrap(); 2], &mut [0.0; 2]).unwrap();
        assert!((out.std_dev / (sd / 2.0_f64.sqrt()) - 1.0).abs() < 1e-14);
    }
    let out = magnitude_total_u(&[Measured::new(12.0, f64::MAX).unwrap()], &mut [0.0]).unwrap();
    assert_eq!(out.std_dev.to_bits(), f64::MAX.to_bits());
}
