//! Spectrum conventions: replay of the oracle values (`tools/oracle/gen_spectrum.py`, mpmath) and
//! the properties of the work list.

use ricemath_astro_obs::Error;
use ricemath_astro_obs::spectrum::*;

const DATA: &str = include_str!("data/spectrum.tsv");

fn set(key: &str) -> &'static AirIndexSet {
    match key {
        "ciddor" => &AIR_CIDDOR_1996,
        "peck" => &AIR_PECK_REEDER,
        "edlen" => &AIR_EDLEN_1953,
        _ => &AIR_IUGG_1999,
    }
}

fn conv(key: &str) -> VelocityConvention {
    match key {
        "radio" => VelocityConvention::Radio,
        "optical" => VelocityConvention::Optical,
        _ => VelocityConvention::Relativistic,
    }
}

fn close(got: f64, want: f64, tol: f64, what: &str) {
    let scale = want.abs().max(1e-300);
    assert!(
        ((got - want) / scale).abs() <= tol || (got - want).abs() < 1e-12 * f64::EPSILON.max(tol),
        "{what}: got {got}, want {want}"
    );
}

#[test]
fn given_oracle_rows_when_replayed_then_each_matches_within_1e_13() {
    let mut n = 0;
    for line in DATA.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let a: Vec<f64> = c[2..5].iter().map(|t| t.parse().unwrap()).collect();
        let want: f64 = c[5].parse().unwrap();
        let got = match c[0] {
            "air_refractivity" => air_refractivity(set(c[1]), a[0]),
            "air_wavelength_from_vacuum" => air_wavelength_from_vacuum(set(c[1]), a[0]),
            "vacuum_wavelength_from_air" => vacuum_wavelength_from_air(set(c[1]), a[0]),
            "velocity_from_redshift" => velocity_from_redshift(conv(c[1]), a[0]),
            "velocity_from_wavelength" => velocity_from_wavelength(conv(c[1]), a[0], a[1]),
            "k_correction_power_law" => k_correction_power_law(a[0], a[1]),
            _ => log10_nu_l_nu(a[0], a[1], a[2]),
        }
        .unwrap();
        // The refractivity is a small difference of the oracle; the tolerance is relative.
        close(got, want, 1e-13, line);
        n += 1;
    }
    assert!(n > 100);
}

#[test]
fn given_each_set_when_round_trip_then_start_value_within_1e_13() {
    for s in [
        &AIR_CIDDOR_1996,
        &AIR_PECK_REEDER,
        &AIR_EDLEN_1953,
        &AIR_IUGG_1999,
    ] {
        let mut w = 2010.0;
        while w <= 25000.0 {
            let air = air_wavelength_from_vacuum(s, w).unwrap();
            assert!(((vacuum_wavelength_from_air(s, air).unwrap() - w) / w).abs() < 1e-13);
            let vac = vacuum_wavelength_from_air(s, w).unwrap();
            assert!(((air_wavelength_from_vacuum(s, vac).unwrap() - w) / w).abs() < 1e-13);
            w += 137.3;
        }
    }
}

#[test]
fn given_the_sets_when_compared_then_the_ranges_of_the_work_list_hold() {
    let r = air_refractivity(&AIR_CIDDOR_1996, 5000.0).unwrap();
    assert!(r > 2.78e-4 && r < 2.80e-4);
    let mut w = 3000.0;
    while w <= 17000.0 {
        let c = air_refractivity(&AIR_CIDDOR_1996, w).unwrap();
        for s in [&AIR_PECK_REEDER, &AIR_EDLEN_1953] {
            assert!((air_refractivity(s, w).unwrap() - c).abs() < 3e-8, "{w}");
        }
        let d = air_refractivity(&AIR_IUGG_1999, w).unwrap() - c;
        assert!(d > 1.4e-5 && d < 1.7e-5, "{w} {d}");
        w += 100.0;
    }
}

#[test]
fn given_invalid_wavelengths_when_converted_then_error_names_the_argument() {
    for bad in [1999.0, f64::NAN, f64::INFINITY, -5000.0] {
        assert!(matches!(
            air_refractivity(&AIR_CIDDOR_1996, bad),
            Err(Error::InvalidInput {
                name: "vacuum_wavelength",
                ..
            })
        ));
        assert!(matches!(
            air_wavelength_from_vacuum(&AIR_IUGG_1999, bad),
            Err(Error::InvalidInput {
                name: "vacuum_wavelength",
                ..
            })
        ));
        assert!(matches!(
            vacuum_wavelength_from_air(&AIR_IUGG_1999, bad),
            Err(Error::InvalidInput {
                name: "air_wavelength",
                ..
            })
        ));
    }
    let own = AirIndexSet {
        key: "own",
        citation: "test",
        valid_min: 0.0,
        valid_max: f64::INFINITY,
        formula: AirFormula::AirInversePowers {
            a0: -1e-3,
            a2: 0.0,
            a4: 0.0,
        },
    };
    assert!(matches!(
        air_refractivity(&own, 5000.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn given_a_convention_when_d_then_e_then_inverse() {
    for c in [
        VelocityConvention::Radio,
        VelocityConvention::Optical,
        VelocityConvention::Relativistic,
    ] {
        for z in [-0.9, -0.1, 0.0, 1e-9, 0.3, 2.0, 50.0] {
            let v = velocity_from_redshift(c, z).unwrap();
            let back = redshift_from_velocity(c, v).unwrap();
            assert!(
                (back - z).abs() <= 1e-12 * (1.0 + z.abs()),
                "{c:?} {z} {back}"
            );
        }
    }
    // For z above 0: radio < relativistic < optical; for z near 0 all approach C z.
    let z = 0.5;
    let r = velocity_from_redshift(VelocityConvention::Radio, z).unwrap();
    let l = velocity_from_redshift(VelocityConvention::Relativistic, z).unwrap();
    let o = velocity_from_redshift(VelocityConvention::Optical, z).unwrap();
    assert!(r < l && l < o);
    let z = 1e-9;
    for c in [VelocityConvention::Radio, VelocityConvention::Relativistic] {
        let v = velocity_from_redshift(c, z).unwrap();
        assert!((v / (SPEED_OF_LIGHT_KM_S * z) - 1.0).abs() < 1e-8);
    }
    // Huge z does not overflow the relativistic form.
    let v = velocity_from_redshift(VelocityConvention::Relativistic, 1e200).unwrap();
    assert!((v / SPEED_OF_LIGHT_KM_S - 1.0).abs() < 1e-12);
}

#[test]
fn given_invalid_velocity_inputs_when_called_then_error() {
    for c in [
        VelocityConvention::Radio,
        VelocityConvention::Optical,
        VelocityConvention::Relativistic,
    ] {
        assert!(matches!(
            velocity_from_redshift(c, -1.0),
            Err(Error::InvalidInput {
                name: "redshift",
                ..
            })
        ));
        assert!(velocity_from_redshift(c, f64::NAN).is_err());
        assert!(redshift_from_velocity(c, f64::NAN).is_err());
    }
    assert!(redshift_from_velocity(VelocityConvention::Radio, SPEED_OF_LIGHT_KM_S).is_err());
    assert!(redshift_from_velocity(VelocityConvention::Optical, -SPEED_OF_LIGHT_KM_S).is_err());
    assert!(redshift_from_velocity(VelocityConvention::Relativistic, SPEED_OF_LIGHT_KM_S).is_err());
    assert!(
        redshift_from_velocity(VelocityConvention::Relativistic, -SPEED_OF_LIGHT_KM_S).is_err()
    );
    assert!(matches!(
        velocity_from_wavelength(VelocityConvention::Radio, 0.0, 5000.0),
        Err(Error::InvalidInput {
            name: "wavelength",
            ..
        })
    ));
    assert!(matches!(
        velocity_from_wavelength(VelocityConvention::Radio, 5000.0, -1.0),
        Err(Error::InvalidInput {
            name: "rest_wavelength",
            ..
        })
    ));
}

#[test]
fn given_wavelengths_when_f_then_equals_d_at_the_redshift() {
    for c in [
        VelocityConvention::Radio,
        VelocityConvention::Optical,
        VelocityConvention::Relativistic,
    ] {
        let (w, r) = (6600.0, 6562.8);
        let f = velocity_from_wavelength(c, w, r).unwrap();
        let d = velocity_from_redshift(c, w / r - 1.0).unwrap();
        assert!((f - d).abs() <= 1e-9 * f.abs().max(1.0), "{c:?}");
    }
    // Squares of 1e200 would overflow.
    assert!(
        velocity_from_wavelength(VelocityConvention::Relativistic, 3e200, 1e200)
            .unwrap()
            .is_finite()
    );
}

#[test]
fn given_widths_when_converted_then_rules_hold() {
    assert_eq!(line_width_intrinsic(7.0, 0.0).unwrap(), 7.0);
    assert_eq!(line_width_intrinsic(3.0, 3.0).unwrap(), 0.0);
    assert!(matches!(
        line_width_intrinsic(3.0, 4.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        line_width_intrinsic(0.0, 0.0),
        Err(Error::InvalidInput {
            name: "observed_width",
            ..
        })
    ));
    assert!(matches!(
        line_width_intrinsic(3.0, -1.0),
        Err(Error::InvalidInput {
            name: "instrumental_width",
            ..
        })
    ));
    assert_eq!(line_width_km_s(0.0, 5000.0).unwrap(), 0.0);
    assert!(matches!(
        line_width_km_s(-1.0, 5000.0),
        Err(Error::InvalidInput { name: "width", .. })
    ));
    assert!(matches!(
        line_width_km_s(1.0, 0.0),
        Err(Error::InvalidInput {
            name: "wavelength",
            ..
        })
    ));
}

#[test]
fn given_k_correction_and_luminosity_when_called_then_properties_hold() {
    assert_eq!(k_correction_power_law(0.0, 0.7).unwrap(), 0.0);
    assert_eq!(k_correction_power_law(2.0, -1.0).unwrap(), 0.0);
    assert!(matches!(
        k_correction_power_law(-1.0, 0.0),
        Err(Error::InvalidInput {
            name: "redshift",
            ..
        })
    ));
    assert!(matches!(
        k_correction_power_law(1.0, f64::INFINITY),
        Err(Error::InvalidInput {
            name: "spectral_index",
            ..
        })
    ));
    let base = log10_nu_l_nu(1.0, 5000.0, 1e6).unwrap();
    assert!((log10_nu_l_nu(10.0, 5000.0, 1e6).unwrap() - base - 1.0).abs() < 1e-12);
    assert!((log10_nu_l_nu(1.0, 5000.0, 1e7).unwrap() - base - 2.0).abs() < 1e-12);
    assert!((log10_nu_l_nu(1.0, 50000.0, 1e6).unwrap() - base + 1.0).abs() < 1e-12);
    assert!(matches!(
        log10_nu_l_nu(0.0, 5000.0, 1e6),
        Err(Error::InvalidInput {
            name: "flux_density_jy",
            ..
        })
    ));
    assert!(matches!(
        log10_nu_l_nu(1.0, -1.0, 1e6),
        Err(Error::InvalidInput {
            name: "wavelength",
            ..
        })
    ));
    assert!(matches!(
        log10_nu_l_nu(1.0, 5000.0, 0.0),
        Err(Error::InvalidInput {
            name: "luminosity_distance_pc",
            ..
        })
    ));
}

#[test]
fn given_integer_and_ratio_widths_when_converted_then_fraction_is_exact() {
    use ricemath_astro_obs::Fraction;

    let expected = Fraction::new(299_792_458, 5_000_000).unwrap();
    assert_eq!(line_width_km_s_ratio(1_i32, 5000_i32).unwrap(), expected);
    assert_eq!(line_width_km_s_ratio(1_u32, 5000_u32).unwrap(), expected);
    assert_eq!(line_width_km_s_ratio(1_i64, 5000_i64).unwrap(), expected);
    assert_eq!(line_width_km_s_ratio(1_u64, 5000_u64).unwrap(), expected);
    assert_eq!(line_width_km_s_ratio((1, 2), 2500_i32).unwrap(), expected);
    assert_eq!(
        line_width_km_s_ratio(Fraction::new(1, 2).unwrap(), 2500_i32).unwrap(),
        expected
    );
    assert_eq!(
        line_width_km_s_ratio(0_i32, 5000_i32).unwrap(),
        Fraction::from_int(0)
    );
    assert!(matches!(
        line_width_km_s_ratio(Fraction::from_int(i128::MAX), 1_i32),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn given_exact_wavelengths_and_conventions_when_called_then_plain_bits_match() {
    for set in [
        &AIR_CIDDOR_1996,
        &AIR_PECK_REEDER,
        &AIR_EDLEN_1953,
        &AIR_IUGG_1999,
    ] {
        for wavelength in [2000_i32, 5000, 17000] {
            assert_eq!(
                air_refractivity_ratio(set, wavelength).unwrap().to_bits(),
                air_refractivity(set, f64::from(wavelength))
                    .unwrap()
                    .to_bits()
            );
            assert_eq!(
                air_wavelength_from_vacuum_ratio(set, wavelength)
                    .unwrap()
                    .to_bits(),
                air_wavelength_from_vacuum(set, f64::from(wavelength))
                    .unwrap()
                    .to_bits()
            );
        }
    }
    for convention in [
        VelocityConvention::Radio,
        VelocityConvention::Optical,
        VelocityConvention::Relativistic,
    ] {
        for (numerator, denominator) in [(-9_i64, 10_i64), (0, 1), (1, 10), (50, 1)] {
            assert_eq!(
                velocity_from_redshift_ratio(convention, (numerator, denominator))
                    .unwrap()
                    .to_bits(),
                velocity_from_redshift(
                    convention,
                    ricemath_astro_obs::ExactNumber::to_f64((numerator, denominator)).unwrap()
                )
                .unwrap()
                .to_bits()
            );
        }
    }
}

#[test]
fn given_invalid_number_forms_when_called_then_errors_preserve_input_names() {
    assert!(matches!(
        line_width_km_s_ratio((1, 0), 5000_i32),
        Err(Error::InvalidInput { name: "width", .. })
    ));
    assert!(matches!(
        line_width_km_s_ratio(1_i32, 0_i32),
        Err(Error::InvalidInput {
            name: "wavelength",
            ..
        })
    ));
    assert!(matches!(
        velocity_from_redshift_ratio(VelocityConvention::Radio, -1_i32),
        Err(Error::InvalidInput {
            name: "redshift",
            ..
        })
    ));
    assert!(matches!(
        velocity_from_redshift_f32(VelocityConvention::Optical, f32::MAX),
        Err(Error::NoValue { .. })
    ));
}
