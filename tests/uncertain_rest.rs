// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Monte Carlo test with a fixed seed for each generated form.
use ricemath_astro_obs::uncertain::Measured;

struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}

/// Compares each standard deviation with the spread of 4000 samples; 5 % is more than four times the error of the sample.
fn check<const N: usize, const M: usize>(
    name: &str,
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M],
    got: [(f64, f64); M],
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j];
            sum[j] += d;
            square[j] += d * d;
        }
    }
    for j in 0..M {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].0.to_bits(), centre[j].to_bits(), "{name}: value {j}");
        assert!(
            (got[j].1 - spread).abs() <= 0.05 * spread + 1e-300,
            "{name}: result {j}: {} and {spread}",
            got[j].1
        );
    }
}

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn airmass_young_irvine_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::airmass_young_irvine_u(m(1.0, 0.002)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_astro_obs::airmass::airmass_young_irvine(*a0).unwrap()];
    check(
        "airmass_young_irvine",
        [1.0],
        [0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn airmass_hardie_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::airmass_hardie_u(m(1.0, 0.002)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_astro_obs::airmass::airmass_hardie(*a0).unwrap()];
    check("airmass_hardie", [1.0], [0.002], f, [(r.value, r.std_dev)]);
}

#[test]
fn airmass_rozenberg_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::airmass_rozenberg_u(m(1.0, 0.002)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_astro_obs::airmass::airmass_rozenberg(*a0).unwrap()];
    check(
        "airmass_rozenberg",
        [1.0],
        [0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn airmass_kasten_young_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::airmass_kasten_young_u(m(1.0, 0.002)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_astro_obs::airmass::airmass_kasten_young(*a0).unwrap()];
    check(
        "airmass_kasten_young",
        [1.0],
        [0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn airmass_young_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::airmass_young_u(m(1.0, 0.002)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_astro_obs::airmass::airmass_young(*a0).unwrap()];
    check("airmass_young", [1.0], [0.002], f, [(r.value, r.std_dev)]);
}

#[test]
fn airmass_pickering_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::airmass_pickering_u(m(1.0, 0.002)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_astro_obs::airmass::airmass_pickering(*a0).unwrap()];
    check(
        "airmass_pickering",
        [1.0],
        [0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn dust_extinction_ratio_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::dust_extinction_ratio_u(
        &ricemath_astro_obs::dust::DustCurve::from(ricemath_astro_obs::dust::CCM89),
        m(0.55, 0.002),
        m(3.1, 0.01),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        [ricemath_astro_obs::dust::dust_extinction_ratio(
            &ricemath_astro_obs::dust::DustCurve::from(ricemath_astro_obs::dust::CCM89),
            *a1,
            *a2,
        )
        .unwrap()]
    };
    check(
        "dust_extinction_ratio",
        [0.55, 3.1],
        [0.002, 0.01],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn dust_extinction_coefficient_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::dust_extinction_coefficient_u(
        &ricemath_astro_obs::dust::DustCurve::from(ricemath_astro_obs::dust::CCM89),
        m(0.55, 0.002),
        m(3.1, 0.01),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        [ricemath_astro_obs::dust::dust_extinction_coefficient(
            &ricemath_astro_obs::dust::DustCurve::from(ricemath_astro_obs::dust::CCM89),
            *a1,
            *a2,
        )
        .unwrap()]
    };
    check(
        "dust_extinction_coefficient",
        [0.55, 3.1],
        [0.002, 0.01],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn dust_extinction_magnitude_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::dust_extinction_magnitude_u(
        &ricemath_astro_obs::dust::DustCurve::from(ricemath_astro_obs::dust::CCM89),
        m(0.55, 0.002),
        m(3.1, 0.01),
        m(0.3, 0.001),
    )
    .unwrap();
    let f = |[a1, a2, a3]: &[f64; 3]| {
        [ricemath_astro_obs::dust::dust_extinction_magnitude(
            &ricemath_astro_obs::dust::DustCurve::from(ricemath_astro_obs::dust::CCM89),
            *a1,
            *a2,
            *a3,
        )
        .unwrap()]
    };
    check(
        "dust_extinction_magnitude",
        [0.55, 3.1, 0.3],
        [0.002, 0.01, 0.001],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn flux_corrected_for_extinction_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::flux_corrected_for_extinction_u(
        m(2.5, 0.005),
        m(0.5, 0.002),
    )
    .unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_astro_obs::dust::flux_corrected_for_extinction(*a0, *a1).unwrap()]
    };
    check(
        "flux_corrected_for_extinction",
        [2.5, 0.5],
        [0.005, 0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn colour_excess_from_line_ratio_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::colour_excess_from_line_ratio_u(
        m(3.4, 0.01),
        m(2.86, 0.01),
        m(2.53, 0.01),
        m(3.61, 0.01),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        [ricemath_astro_obs::dust::colour_excess_from_line_ratio(*a0, *a1, *a2, *a3).unwrap()]
    };
    check(
        "colour_excess_from_line_ratio",
        [3.4, 2.86, 2.53, 3.61],
        [0.01, 0.01, 0.01, 0.01],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn stellar_colour_excess_u_agrees_with_monte_carlo() {
    let r =
        ricemath_astro_obs::uncertain_rest::stellar_colour_excess_u(m(0.3, 0.001), m(0.44, 0.002))
            .unwrap();
    let f =
        |[a0, a1]: &[f64; 2]| [ricemath_astro_obs::dust::stellar_colour_excess(*a0, *a1).unwrap()];
    check(
        "stellar_colour_excess",
        [0.3, 0.44],
        [0.001, 0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn dust_extinction_ratio_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::dust_extinction_ratio_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(0.55, 0.002),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::dust::dust_extinction_ratio_with(
            &ricemath_astro_obs::settings::Settings::DEFAULT,
            *a1,
        )
        .unwrap()]
    };
    check(
        "dust_extinction_ratio_with",
        [0.55],
        [0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn dust_extinction_coefficient_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::dust_extinction_coefficient_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(0.55, 0.002),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::dust::dust_extinction_coefficient_with(
            &ricemath_astro_obs::settings::Settings::DEFAULT,
            *a1,
        )
        .unwrap()]
    };
    check(
        "dust_extinction_coefficient_with",
        [0.55],
        [0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn rayleigh_optical_depth_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::rayleigh_optical_depth_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(0.1, 0.0005),
        m(400.0, 0.5),
        m(550.0, 0.5),
        m(900.0, 2.0),
        m(1013.25, 2.0),
    )
    .unwrap();
    let f = |[a1, a2, a3, a4, a5]: &[f64; 5]| {
        [ricemath_astro_obs::extinction::rayleigh_optical_depth_with(
            &ricemath_astro_obs::settings::Settings::DEFAULT,
            *a1,
            *a2,
            *a3,
            *a4,
            *a5,
        )
        .unwrap()]
    };
    check(
        "rayleigh_optical_depth_with",
        [0.1, 400.0, 550.0, 900.0, 1013.25],
        [0.0005, 0.5, 0.5, 2.0, 2.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn ab_magnitude_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::ab_magnitude_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(3631.0, 5.0),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::fluxdensity::ab_magnitude_with(
            &ricemath_astro_obs::settings::Settings::DEFAULT,
            *a1,
        )
        .unwrap()]
    };
    check(
        "ab_magnitude_with",
        [3631.0],
        [5.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn flux_density_from_ab_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::flux_density_from_ab_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(20.0, 0.02),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::fluxdensity::flux_density_from_ab_with(
            &ricemath_astro_obs::settings::Settings::DEFAULT,
            *a1,
        )
        .unwrap()]
    };
    check(
        "flux_density_from_ab_with",
        [20.0],
        [0.02],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn st_magnitude_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::st_magnitude_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(3.63e-9, 5e-12),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::fluxdensity::st_magnitude_with(
            &ricemath_astro_obs::settings::Settings::DEFAULT,
            *a1,
        )
        .unwrap()]
    };
    check(
        "st_magnitude_with",
        [3.63e-9],
        [5e-12],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn flux_density_from_st_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::flux_density_from_st_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(20.0, 0.02),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::fluxdensity::flux_density_from_st_with(
            &ricemath_astro_obs::settings::Settings::DEFAULT,
            *a1,
        )
        .unwrap()]
    };
    check(
        "flux_density_from_st_with",
        [20.0],
        [0.02],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn dawes_limit_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::dawes_limit_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(100.0, 0.3),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::seeing::dawes_limit_with(
            &ricemath_astro_obs::settings::Settings::DEFAULT,
            *a1,
        )
        .unwrap()]
    };
    check(
        "dawes_limit_with",
        [100.0],
        [0.3],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn seeing_fwhm_fried_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::seeing_fwhm_fried_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(5.0e-7, 2.5e-10),
        m(0.1, 0.0005),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        [ricemath_astro_obs::seeing::seeing_fwhm_fried_with(
            &ricemath_astro_obs::settings::Settings::DEFAULT,
            *a1,
            *a2,
        )
        .unwrap()]
    };
    check(
        "seeing_fwhm_fried_with",
        [5.0e-7, 0.1],
        [2.5e-10, 0.0005],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn seeing_fwhm_power_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::seeing_fwhm_power_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(1.0, 0.005),
        m(6.5e-7, 3e-10),
        m(5.5e-7, 3e-10),
    )
    .unwrap();
    let f = |[a1, a2, a3]: &[f64; 3]| {
        [ricemath_astro_obs::seeing::seeing_fwhm_power_with(
            &ricemath_astro_obs::settings::Settings::DEFAULT,
            *a1,
            *a2,
            *a3,
        )
        .unwrap()]
    };
    check(
        "seeing_fwhm_power_with",
        [1.0, 6.5e-7, 5.5e-7],
        [0.005, 3e-10, 3e-10],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn air_refractivity_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::air_refractivity_u(
        &ricemath_astro_obs::spectrum::AIR_CIDDOR_1996,
        m(5000.0, 10.0),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::spectrum::air_refractivity(
            &ricemath_astro_obs::spectrum::AIR_CIDDOR_1996,
            *a1,
        )
        .unwrap()]
    };
    check(
        "air_refractivity",
        [5000.0],
        [10.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn air_wavelength_from_vacuum_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::air_wavelength_from_vacuum_u(
        &ricemath_astro_obs::spectrum::AIR_CIDDOR_1996,
        m(5000.0, 10.0),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::spectrum::air_wavelength_from_vacuum(
            &ricemath_astro_obs::spectrum::AIR_CIDDOR_1996,
            *a1,
        )
        .unwrap()]
    };
    check(
        "air_wavelength_from_vacuum",
        [5000.0],
        [10.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn vacuum_wavelength_from_air_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::vacuum_wavelength_from_air_u(
        &ricemath_astro_obs::spectrum::AIR_CIDDOR_1996,
        m(5000.0, 10.0),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::spectrum::vacuum_wavelength_from_air(
            &ricemath_astro_obs::spectrum::AIR_CIDDOR_1996,
            *a1,
        )
        .unwrap()]
    };
    check(
        "vacuum_wavelength_from_air",
        [5000.0],
        [10.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn velocity_from_redshift_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::velocity_from_redshift_u(
        ricemath_astro_obs::spectrum::VelocityConvention::Optical,
        m(0.1, 0.0005),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::spectrum::velocity_from_redshift(
            ricemath_astro_obs::spectrum::VelocityConvention::Optical,
            *a1,
        )
        .unwrap()]
    };
    check(
        "velocity_from_redshift",
        [0.1],
        [0.0005],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn redshift_from_velocity_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::redshift_from_velocity_u(
        ricemath_astro_obs::spectrum::VelocityConvention::Optical,
        m(30_000.0, 50.0),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::spectrum::redshift_from_velocity(
            ricemath_astro_obs::spectrum::VelocityConvention::Optical,
            *a1,
        )
        .unwrap()]
    };
    check(
        "redshift_from_velocity",
        [30_000.0],
        [50.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn velocity_from_wavelength_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::velocity_from_wavelength_u(
        ricemath_astro_obs::spectrum::VelocityConvention::Optical,
        m(6600.0, 0.5),
        m(6563.0, 0.05),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        [ricemath_astro_obs::spectrum::velocity_from_wavelength(
            ricemath_astro_obs::spectrum::VelocityConvention::Optical,
            *a1,
            *a2,
        )
        .unwrap()]
    };
    check(
        "velocity_from_wavelength",
        [6600.0, 6563.0],
        [0.5, 0.05],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn line_width_km_s_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::line_width_km_s_u(m(2.0, 0.01), m(6563.0, 0.05))
        .unwrap();
    let f =
        |[a0, a1]: &[f64; 2]| [ricemath_astro_obs::spectrum::line_width_km_s(*a0, *a1).unwrap()];
    check(
        "line_width_km_s",
        [2.0, 6563.0],
        [0.01, 0.05],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn line_width_intrinsic_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::line_width_intrinsic_u(m(3.0, 0.01), m(1.0, 0.005))
        .unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_astro_obs::spectrum::line_width_intrinsic(*a0, *a1).unwrap()]
    };
    check(
        "line_width_intrinsic",
        [3.0, 1.0],
        [0.01, 0.005],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn k_correction_power_law_u_agrees_with_monte_carlo() {
    let r =
        ricemath_astro_obs::uncertain_rest::k_correction_power_law_u(m(0.5, 0.002), m(0.7, 0.01))
            .unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_astro_obs::spectrum::k_correction_power_law(*a0, *a1).unwrap()]
    };
    check(
        "k_correction_power_law",
        [0.5, 0.7],
        [0.002, 0.01],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn log10_nu_l_nu_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::log10_nu_l_nu_u(
        m(0.001, 0.000003),
        m(5500.0, 10.0),
        m(100_000.0, 300.0),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_astro_obs::spectrum::log10_nu_l_nu(*a0, *a1, *a2).unwrap()]
    };
    check(
        "log10_nu_l_nu",
        [0.001, 5500.0, 100_000.0],
        [0.000003, 10.0, 300.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn air_refractivity_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::air_refractivity_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(5000.0, 10.0),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::spectrum::air_refractivity_with(
            &ricemath_astro_obs::settings::Settings::DEFAULT,
            *a1,
        )
        .unwrap()]
    };
    check(
        "air_refractivity_with",
        [5000.0],
        [10.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn air_wavelength_from_vacuum_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::air_wavelength_from_vacuum_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(5000.0, 10.0),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [
            ricemath_astro_obs::spectrum::air_wavelength_from_vacuum_with(
                &ricemath_astro_obs::settings::Settings::DEFAULT,
                *a1,
            )
            .unwrap(),
        ]
    };
    check(
        "air_wavelength_from_vacuum_with",
        [5000.0],
        [10.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn vacuum_wavelength_from_air_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::vacuum_wavelength_from_air_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(5000.0, 10.0),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [
            ricemath_astro_obs::spectrum::vacuum_wavelength_from_air_with(
                &ricemath_astro_obs::settings::Settings::DEFAULT,
                *a1,
            )
            .unwrap(),
        ]
    };
    check(
        "vacuum_wavelength_from_air_with",
        [5000.0],
        [10.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn velocity_from_redshift_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::velocity_from_redshift_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(0.1, 0.0005),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::spectrum::velocity_from_redshift_with(
            &ricemath_astro_obs::settings::Settings::DEFAULT,
            *a1,
        )
        .unwrap()]
    };
    check(
        "velocity_from_redshift_with",
        [0.1],
        [0.0005],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn redshift_from_velocity_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::redshift_from_velocity_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(30_000.0, 50.0),
    )
    .unwrap();
    let f = |[a1]: &[f64; 1]| {
        [ricemath_astro_obs::spectrum::redshift_from_velocity_with(
            &ricemath_astro_obs::settings::Settings::DEFAULT,
            *a1,
        )
        .unwrap()]
    };
    check(
        "redshift_from_velocity_with",
        [30_000.0],
        [50.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn velocity_from_wavelength_with_u_agrees_with_monte_carlo() {
    let r = ricemath_astro_obs::uncertain_rest::velocity_from_wavelength_with_u(
        &ricemath_astro_obs::settings::Settings::DEFAULT,
        m(6600.0, 0.5),
        m(6563.0, 0.05),
    )
    .unwrap();
    let f = |[a1, a2]: &[f64; 2]| {
        [ricemath_astro_obs::spectrum::velocity_from_wavelength_with(
            &ricemath_astro_obs::settings::Settings::DEFAULT,
            *a1,
            *a2,
        )
        .unwrap()]
    };
    check(
        "velocity_from_wavelength_with",
        [6600.0, 6563.0],
        [0.5, 0.05],
        f,
        [(r.value, r.std_dev)],
    );
}
