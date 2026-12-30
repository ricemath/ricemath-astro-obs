//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_astro_obs::airmass::*;
use ricemath_astro_obs::dust::{CCM89, dust_extinction_coefficient, dust_extinction_ratio};
use ricemath_astro_obs::extinction::*;
use ricemath_astro_obs::fluxdensity::*;
use ricemath_astro_obs::horizon::*;
use ricemath_astro_obs::magnitude::*;
use ricemath_astro_obs::ozone::*;
use ricemath_astro_obs::platescale::*;
use ricemath_astro_obs::refraction::*;
use ricemath_astro_obs::seeing::*;
use ricemath_astro_obs::snr::*;
use ricemath_astro_obs::spectrum::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1.0e-300),
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn magnitude_and_flux_ratio_are_inverse_functions() {
    law(1, [(1.0e-6, 1.0e6)], |[r]| {
        let m = magnitude_from_flux_ratio(r).unwrap();
        close("ratio", flux_ratio_from_magnitude(m).unwrap(), r, 1e-12);
    });
}

#[test]
fn distance_modulus_round_trip_and_apparent_magnitude() {
    law(2, [(1.0, 1.0e9), (-10.0, 10.0)], |[d, m]| {
        let mu = distance_modulus(d).unwrap();
        close("distance", distance_from_modulus(mu).unwrap(), d, 1e-12);
        let abs = absolute_magnitude(m, d).unwrap();
        let back = apparent_magnitude(abs, d).unwrap();
        assert!((back - m).abs() < 1e-11, "apparent: {back}, not {m}");
    });
}

#[test]
fn magnitude_sum_is_symmetric_and_brighter() {
    law(3, [(-5.0, 25.0), (-5.0, 25.0)], |[a, b]| {
        let s = magnitude_sum(a, b).unwrap();
        assert_eq!(s.to_bits(), magnitude_sum(b, a).unwrap().to_bits());
        assert!(s <= a.min(b), "the sum {s} is not brighter than {a}, {b}");
    });
}

#[test]
fn ab_and_st_round_trips() {
    law(4, [(-5.0, 30.0)], |[m]| {
        close(
            "ab",
            ab_magnitude(flux_density_from_ab(m).unwrap()).unwrap() + 100.0,
            m + 100.0,
            1e-12,
        );
        close(
            "st",
            st_magnitude(flux_density_from_st(m).unwrap()).unwrap() + 100.0,
            m + 100.0,
            1e-12,
        );
    });
}

#[test]
fn flux_density_conversion_round_trip() {
    law(5, [(1.0e-30, 1.0e3), (1000.0, 20000.0)], |[f, l]| {
        let nu = flux_nu_from_lambda(f, l).unwrap();
        close("flux", flux_lambda_from_nu(nu, l).unwrap(), f, 1e-12);
    });
}

#[test]
fn extinction_round_trips_and_transmission_law() {
    law(6, [(0.0, 3.0), (0.01, 1.0), (1.0, 5.0)], |[m, k, x]| {
        let obs = observed_magnitude(m, k, x).unwrap();
        close(
            "extra",
            extra_atmospheric_magnitude(obs, k, x).unwrap() + 100.0,
            m + 100.0,
            1e-12,
        );
        close(
            "depth",
            optical_depth_from_extinction(extinction_from_optical_depth(k).unwrap()).unwrap(),
            k,
            1e-12,
        );
        let t = transmission(k, x).unwrap();
        close("scale", transmission(k, 2.0 * x).unwrap(), t * t, 1e-12);
    });
}

#[test]
fn langley_fit_recovers_a_line() {
    law(
        7,
        [(0.5, 3.0), (-1.0, 1.0), (5.0, 15.0)],
        |[slope, _, intercept]| {
            let xs = [1.0, 1.5, 2.0, 3.0];
            let ys = xs.map(|x| intercept + slope * x);
            let fit = langley_fit(&xs, &ys).unwrap();
            assert!(
                (fit.slope - slope).abs() < 1e-10,
                "slope {} not {slope}",
                fit.slope
            );
            assert!((fit.intercept - intercept).abs() < 1e-10);
        },
    );
}

#[test]
fn airmass_is_one_at_the_zenith_and_grows_with_the_zenith_distance() {
    law(8, [(0.0, 1.2), (0.0, 1.2)], |[a, b]| {
        let (low, high) = if a < b { (a, b) } else { (b, a) };
        for f in [
            airmass_plane_parallel::<f64>,
            airmass_young_irvine,
            airmass_kasten_young,
            airmass_pickering,
        ] {
            assert!(
                f(high).unwrap() >= f(low).unwrap(),
                "airmass falls from {low} to {high}"
            );
        }
        assert_eq!(airmass_plane_parallel(0.0_f64).unwrap(), 1.0);
    });
}

#[test]
fn refraction_grows_and_is_zero_at_the_zenith() {
    law(9, [(0.0, 1.3), (0.0, 1.3), (1.0001, 1.001)], |[a, b, n]| {
        let (z, w) = if a < b { (a, b) } else { (b, a) };
        let r = refraction_from_apparent(z, n).unwrap();
        assert!(
            refraction_from_apparent(w, n).unwrap() >= r,
            "refraction falls from {z} to {w}"
        );
        assert_eq!(refraction_from_apparent(0.0, n).unwrap(), 0.0);
    });
}

#[test]
fn horizon_zenith_distance_and_hour_angle_round_trip() {
    law(10, [(0.1, 1.2), (-0.5, 0.5), (0.2, 1.0)], |[h, d, l]| {
        let z = zenith_distance(h, d, l).unwrap();
        let back = hour_angle_at_zenith_distance(z, d, l).unwrap();
        assert!((back - h).abs() < 1e-7, "hour angle {back}, not {h}");
        let west = zenith_distance(-h, d, l).unwrap();
        assert_eq!(
            z.to_bits(),
            west.to_bits(),
            "zenith distance is not symmetric"
        );
    });
}

#[test]
fn plate_scale_laws() {
    law(11, [(1.0e-4, 1.0e-3), (1.0, 100.0)], |[s, f]| {
        let a = angular_size(s, f).unwrap();
        close("size", size_from_angle(a, f).unwrap(), s, 1e-9);
        close(
            "offset",
            focal_plane_offset(focal_plane_angle(s, f).unwrap(), f).unwrap(),
            s,
            1e-9,
        );
        // The small-angle scale law holds to the second order of s / f, below 1e-6 here.
        close("scale", angular_size(2.0 * s, f).unwrap(), 2.0 * a, 1e-6);
        let _ = plate_scale(f).unwrap();
    });
}

#[test]
fn diffraction_and_seeing_scale_laws() {
    law(12, [(3.0e-7, 2.0e-6), (1.0, 10.0)], |[l, a]| {
        let d = diffraction_limit(l, a).unwrap();
        close(
            "wavelength",
            diffraction_limit(2.0 * l, a).unwrap(),
            2.0 * d,
            1e-10,
        );
        close(
            "aperture",
            diffraction_limit(l, 2.0 * a).unwrap(),
            d / 2.0,
            1e-10,
        );
        let w = dawes_limit(a).unwrap();
        close("dawes", dawes_limit(2.0 * a).unwrap(), w / 2.0, 1e-12);
    });
}

#[test]
fn signal_to_noise_and_exposure_time_are_inverse_functions() {
    law(
        13,
        [
            (5.0, 100.0),
            (50.0, 500.0),
            (1.0, 50.0),
            (0.0, 1.0),
            (1.0, 10.0),
            (1.0, 50.0),
        ],
        |[n, s, k, d, r, p]| {
            let t = exposure_time(n, s, k, d, r, p).unwrap();
            close("snr", signal_to_noise(s, k, d, r, p, t).unwrap(), n, 1e-9);
            let lim = limiting_source_rate(n, t, k, d, r, p).unwrap();
            close("source", lim, s, 1e-8);
        },
    );
}

#[test]
fn ozone_depth_is_linear_in_the_column() {
    law(14, [(1.0e-22, 1.0e-20), (100.0, 500.0)], |[c, d]| {
        let t = ozone_optical_depth(c, d).unwrap();
        close(
            "linear",
            ozone_optical_depth(c, 2.0 * d).unwrap(),
            2.0 * t,
            1e-12,
        );
    });
}

#[test]
fn spectrum_round_trips() {
    law(15, [(-0.5, 5.0), (4000.0, 9000.0)], |[z, l]| {
        for c in [
            VelocityConvention::Optical,
            VelocityConvention::Relativistic,
        ] {
            let v = velocity_from_redshift(c, z).unwrap();
            assert!((redshift_from_velocity(c, v).unwrap() - z).abs() < 1e-9 * (1.0 + z.abs()));
        }
        let air = air_wavelength_from_vacuum(&AIR_CIDDOR_1996, l).unwrap();
        close(
            "air",
            vacuum_wavelength_from_air(&AIR_CIDDOR_1996, air).unwrap(),
            l,
            1e-8,
        );
    });
}

#[test]
fn dust_coefficient_is_r_v_times_the_ratio() {
    law(16, [(0.2, 2.0), (2.5, 5.0)], |[l, r]| {
        let ratio = dust_extinction_ratio(&CCM89.into(), l, r).unwrap();
        close(
            "k",
            dust_extinction_coefficient(&CCM89.into(), l, r).unwrap(),
            r * ratio,
            1e-12,
        );
    });
}
