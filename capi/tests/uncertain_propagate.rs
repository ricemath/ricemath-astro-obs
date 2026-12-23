//! Tests of the `_propagate` exports of the optional uncertainty C ABI: the replay of
//! `tests/data/uncertain_reference.tsv`, linked and exact inputs, limits, errors without partial
//! writes, optional gradient and four threads. Scenarios are in the comments as Given / When / Then.

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use ricemath_astro_obs::airmass::*;
    use ricemath_astro_obs::chapman::*;
    use ricemath_astro_obs::extinction::*;
    use ricemath_astro_obs::fluxdensity::*;
    use ricemath_astro_obs::horizon::*;
    use ricemath_astro_obs::magnitude::*;
    use ricemath_astro_obs::ozone::*;
    use ricemath_astro_obs::platescale::*;
    use ricemath_astro_obs::refraction::*;
    use ricemath_astro_obs::seeing::*;
    use ricemath_astro_obs::snr::*;
    use ricemath_astro_obs::uncertain::{Propagated, UncertainError};
    use ricemath_astro_obs_capi::propagate::*;
    use ricemath_astro_obs_capi::{
        RM_ASTROOBS_INVALID_INPUT, RM_ASTROOBS_NULL_POINTER, RmAstroobsErrorDetail,
    };

    type CFn = unsafe extern "C" fn(
        *const f64,
        *const f64,
        *const f64,
        *mut f64,
        *mut f64,
        *mut i32,
        *mut f64,
        *mut RmAstroobsErrorDetail,
    ) -> i32;
    type RustFn =
        fn(&[f64], &[f64], Option<&[f64]>) -> Result<(f64, f64, Vec<f64>), UncertainError>;

    struct Entry {
        name: &'static str,
        n: usize,
        c: CFn,
        rust: RustFn,
    }

    macro_rules! row {
        ($t:ident, $name:literal, $n:literal, $c:ident, $r:ident) => {
            $t.push(Entry {
                name: $name,
                n: $n,
                c: $c,
                rust: |v, s, r| {
                    let a: [f64; $n] = v.try_into().unwrap();
                    let b: [f64; $n] = s.try_into().unwrap();
                    let m: Option<[[f64; $n]; $n]> = r
                        .map(|f| core::array::from_fn(|i| core::array::from_fn(|j| f[i * $n + j])));
                    let p: Propagated<f64, $n> = $r(a, b, m.as_ref())?;
                    Ok((p.output.value, p.output.std_dev, p.gradient.to_vec()))
                },
            });
        };
    }

    macro_rules! all_rows {
        ($t:ident) => {
            row!(
                $t,
                "airmass_plane_parallel",
                1,
                rm_astroobs_airmass_plane_parallel_propagate,
                airmass_plane_parallel_propagate
            );
            row!(
                $t,
                "airmass_spherical",
                2,
                rm_astroobs_airmass_spherical_propagate,
                airmass_spherical_propagate
            );
            row!(
                $t,
                "airmass_exponential",
                2,
                rm_astroobs_airmass_exponential_propagate,
                airmass_exponential_propagate
            );
            row!(
                $t,
                "observed_magnitude",
                3,
                rm_astroobs_observed_magnitude_propagate,
                observed_magnitude_propagate
            );
            row!(
                $t,
                "extra_atmospheric_magnitude",
                3,
                rm_astroobs_extra_atmospheric_magnitude_propagate,
                extra_atmospheric_magnitude_propagate
            );
            row!(
                $t,
                "transmission",
                2,
                rm_astroobs_transmission_propagate,
                transmission_propagate
            );
            row!(
                $t,
                "extinction_from_optical_depth",
                1,
                rm_astroobs_extinction_from_optical_depth_propagate,
                extinction_from_optical_depth_propagate
            );
            row!(
                $t,
                "optical_depth_from_extinction",
                1,
                rm_astroobs_optical_depth_from_extinction_propagate,
                optical_depth_from_extinction_propagate
            );
            row!(
                $t,
                "optical_depth_power_law",
                4,
                rm_astroobs_optical_depth_power_law_propagate,
                optical_depth_power_law_propagate
            );
            row!(
                $t,
                "angstrom_exponent",
                4,
                rm_astroobs_angstrom_exponent_propagate,
                angstrom_exponent_propagate
            );
            row!(
                $t,
                "rayleigh_optical_depth",
                5,
                rm_astroobs_rayleigh_optical_depth_propagate,
                rayleigh_optical_depth_propagate
            );
            row!(
                $t,
                "ab_magnitude",
                1,
                rm_astroobs_ab_magnitude_propagate,
                ab_magnitude_propagate
            );
            row!(
                $t,
                "flux_density_from_ab",
                1,
                rm_astroobs_flux_density_from_ab_propagate,
                flux_density_from_ab_propagate
            );
            row!(
                $t,
                "st_magnitude",
                1,
                rm_astroobs_st_magnitude_propagate,
                st_magnitude_propagate
            );
            row!(
                $t,
                "flux_density_from_st",
                1,
                rm_astroobs_flux_density_from_st_propagate,
                flux_density_from_st_propagate
            );
            row!(
                $t,
                "flux_nu_from_lambda",
                2,
                rm_astroobs_flux_nu_from_lambda_propagate,
                flux_nu_from_lambda_propagate
            );
            row!(
                $t,
                "flux_lambda_from_nu",
                2,
                rm_astroobs_flux_lambda_from_nu_propagate,
                flux_lambda_from_nu_propagate
            );
            row!(
                $t,
                "zenith_distance",
                3,
                rm_astroobs_zenith_distance_propagate,
                zenith_distance_propagate
            );
            row!(
                $t,
                "parallactic_angle",
                3,
                rm_astroobs_parallactic_angle_propagate,
                parallactic_angle_propagate
            );
            row!(
                $t,
                "hour_angle_at_zenith_distance",
                3,
                rm_astroobs_hour_angle_at_zenith_distance_propagate,
                hour_angle_at_zenith_distance_propagate
            );
            row!(
                $t,
                "zenith_distance_rate",
                3,
                rm_astroobs_zenith_distance_rate_propagate,
                zenith_distance_rate_propagate
            );
            row!(
                $t,
                "parallactic_angle_rate",
                3,
                rm_astroobs_parallactic_angle_rate_propagate,
                parallactic_angle_rate_propagate
            );
            row!(
                $t,
                "magnitude_from_flux_ratio",
                1,
                rm_astroobs_magnitude_from_flux_ratio_propagate,
                magnitude_from_flux_ratio_propagate
            );
            row!(
                $t,
                "flux_ratio_from_magnitude",
                1,
                rm_astroobs_flux_ratio_from_magnitude_propagate,
                flux_ratio_from_magnitude_propagate
            );
            row!(
                $t,
                "magnitude_sum",
                2,
                rm_astroobs_magnitude_sum_propagate,
                magnitude_sum_propagate
            );
            row!(
                $t,
                "distance_modulus",
                1,
                rm_astroobs_distance_modulus_propagate,
                distance_modulus_propagate
            );
            row!(
                $t,
                "distance_from_modulus",
                1,
                rm_astroobs_distance_from_modulus_propagate,
                distance_from_modulus_propagate
            );
            row!(
                $t,
                "absolute_magnitude",
                2,
                rm_astroobs_absolute_magnitude_propagate,
                absolute_magnitude_propagate
            );
            row!(
                $t,
                "magnitude_per_pixel",
                2,
                rm_astroobs_magnitude_per_pixel_propagate,
                magnitude_per_pixel_propagate
            );
            row!(
                $t,
                "count_rate",
                2,
                rm_astroobs_count_rate_propagate,
                count_rate_propagate
            );
            row!(
                $t,
                "surface_brightness",
                2,
                rm_astroobs_surface_brightness_propagate,
                surface_brightness_propagate
            );
            row!(
                $t,
                "apparent_magnitude",
                2,
                rm_astroobs_apparent_magnitude_propagate,
                apparent_magnitude_propagate
            );
            row!(
                $t,
                "magnitude_error_from_snr",
                1,
                rm_astroobs_magnitude_error_from_snr_propagate,
                magnitude_error_from_snr_propagate
            );
            row!(
                $t,
                "ozone_column_from_dobson",
                1,
                rm_astroobs_ozone_column_from_dobson_propagate,
                ozone_column_from_dobson_propagate
            );
            row!(
                $t,
                "ozone_optical_depth",
                2,
                rm_astroobs_ozone_optical_depth_propagate,
                ozone_optical_depth_propagate
            );
            row!(
                $t,
                "ozone_extinction_magnitude",
                2,
                rm_astroobs_ozone_extinction_magnitude_propagate,
                ozone_extinction_magnitude_propagate
            );
            row!(
                $t,
                "plate_scale",
                1,
                rm_astroobs_plate_scale_propagate,
                plate_scale_propagate
            );
            row!(
                $t,
                "angular_size",
                2,
                rm_astroobs_angular_size_propagate,
                angular_size_propagate
            );
            row!(
                $t,
                "size_from_angle",
                2,
                rm_astroobs_size_from_angle_propagate,
                size_from_angle_propagate
            );
            row!(
                $t,
                "focal_plane_angle",
                2,
                rm_astroobs_focal_plane_angle_propagate,
                focal_plane_angle_propagate
            );
            row!(
                $t,
                "focal_plane_offset",
                2,
                rm_astroobs_focal_plane_offset_propagate,
                focal_plane_offset_propagate
            );
            row!(
                $t,
                "diffraction_limit",
                2,
                rm_astroobs_diffraction_limit_propagate,
                diffraction_limit_propagate
            );
            row!(
                $t,
                "refraction_from_apparent",
                2,
                rm_astroobs_refraction_from_apparent_propagate,
                refraction_from_apparent_propagate
            );
            row!(
                $t,
                "refraction_from_true",
                2,
                rm_astroobs_refraction_from_true_propagate,
                refraction_from_true_propagate
            );
            row!(
                $t,
                "differential_refraction",
                3,
                rm_astroobs_differential_refraction_propagate,
                differential_refraction_propagate
            );
            row!(
                $t,
                "refraction_tan_series",
                3,
                rm_astroobs_refraction_tan_series_propagate,
                refraction_tan_series_propagate
            );
            row!(
                $t,
                "refraction_shell_from_apparent",
                3,
                rm_astroobs_refraction_shell_from_apparent_propagate,
                refraction_shell_from_apparent_propagate
            );
            row!(
                $t,
                "refraction_shell_from_true",
                3,
                rm_astroobs_refraction_shell_from_true_propagate,
                refraction_shell_from_true_propagate
            );
            row!(
                $t,
                "dawes_limit",
                1,
                rm_astroobs_dawes_limit_propagate,
                dawes_limit_propagate
            );
            row!(
                $t,
                "seeing_fwhm_fried",
                2,
                rm_astroobs_seeing_fwhm_fried_propagate,
                seeing_fwhm_fried_propagate
            );
            row!(
                $t,
                "seeing_fwhm_power",
                3,
                rm_astroobs_seeing_fwhm_power_propagate,
                seeing_fwhm_power_propagate
            );
            row!(
                $t,
                "signal_to_noise",
                6,
                rm_astroobs_signal_to_noise_propagate,
                signal_to_noise_propagate
            );
            row!(
                $t,
                "exposure_time",
                6,
                rm_astroobs_exposure_time_propagate,
                exposure_time_propagate
            );
            row!(
                $t,
                "limiting_source_rate",
                6,
                rm_astroobs_limiting_source_rate_propagate,
                limiting_source_rate_propagate
            );
            row!(
                $t,
                "signal_to_noise_ccd",
                8,
                rm_astroobs_signal_to_noise_ccd_propagate,
                signal_to_noise_ccd_propagate
            );
            row!(
                $t,
                "exposure_time_ccd",
                8,
                rm_astroobs_exposure_time_ccd_propagate,
                exposure_time_ccd_propagate
            );
            row!(
                $t,
                "limiting_source_rate_ccd",
                8,
                rm_astroobs_limiting_source_rate_ccd_propagate,
                limiting_source_rate_ccd_propagate
            );
        };
    }

    fn table() -> Vec<Entry> {
        let mut table = Vec::new();
        all_rows!(table);
        table
    }

    struct Out {
        code: i32,
        value: f64,
        sd: f64,
        note: i32,
        grad: Vec<f64>,
        detail: RmAstroobsErrorDetail,
    }

    fn call(e: &Entry, v: &[f64], s: &[f64], corr: Option<&[f64]>, want_grad: bool) -> Out {
        let (mut value, mut sd, mut note) = (-7.0_f64, -7.0_f64, -7_i32);
        let mut grad = vec![-7.0_f64; e.n];
        // SAFETY: an all-zero detail struct is valid (numbers and char arrays).
        let mut detail: RmAstroobsErrorDetail = unsafe { core::mem::zeroed() };
        // SAFETY: every buffer is valid for the writes of the export and does not overlap.
        let code = unsafe {
            (e.c)(
                v.as_ptr(),
                s.as_ptr(),
                corr.map_or(core::ptr::null(), <[f64]>::as_ptr),
                &raw mut value,
                &raw mut sd,
                &raw mut note,
                if want_grad {
                    grad.as_mut_ptr()
                } else {
                    core::ptr::null_mut()
                },
                &raw mut detail,
            )
        };
        Out {
            code,
            value,
            sd,
            note,
            grad,
            detail,
        }
    }

    fn find<'a>(t: &'a [Entry], name: &str) -> &'a Entry {
        t.iter().find(|e| e.name == name).unwrap()
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * a.abs().max(b.abs()) + 1e-12
    }

    /// Given every exported function and the reference rows, When the exports replay the rows,
    /// Then each row matches the Rust result bit for bit and the reference gradients.
    #[test]
    fn replay_reference_rows() {
        let t = table();
        assert_eq!(t.len(), 57);
        let path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../tests/data/uncertain_reference.tsv");
        let text = fs::read_to_string(path).unwrap();
        let mut rows = 0;
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split('\t').collect();
            let Some(e) = t.iter().find(|e| e.name == f[0]) else {
                continue;
            };
            let n: usize = f[1].parse().unwrap();
            assert_eq!(n, e.n);
            let v: Vec<f64> = f[2..2 + n].iter().map(|x| x.parse().unwrap()).collect();
            let g: Vec<f64> = f[10..10 + n].iter().map(|x| x.parse().unwrap()).collect();
            let s = vec![0.0; n];
            let o = call(e, &v, &s, None, true);
            assert_eq!(o.code, 0, "{}", e.name);
            assert_eq!(o.sd, 0.0, "all-exact inputs give zero deviation");
            let (rv, _, rg) = (e.rust)(&v, &s, None).unwrap();
            assert_eq!(o.value.to_bits(), rv.to_bits(), "{} value bits", e.name);
            for i in 0..n {
                assert_eq!(o.grad[i].to_bits(), rg[i].to_bits(), "{} bits", e.name);
                assert!(
                    close(o.grad[i], g[i]),
                    "{} g{i}: {} vs {}",
                    e.name,
                    o.grad[i],
                    g[i]
                );
            }
            rows += 1;
        }
        assert!(rows > 50, "rows replayed: {rows}");
    }

    /// Given independent, correlated and exact inputs, When propagation runs with NULL or explicit
    /// correlations, Then the variance is the sum `g_i g_j u_i u_j r_ij` and exact inputs keep partials.
    #[test]
    fn linked_and_exact_inputs() {
        let t = table();
        let e = find(&t, "observed_magnitude");
        let v = [10.0, 0.2, 1.5];
        let s = [0.01, 0.02, 0.0];
        let ind = call(e, &v, &s, None, true);
        let id = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let ident = call(e, &v, &s, Some(&id), true);
        assert_eq!(ind.sd.to_bits(), ident.sd.to_bits());
        let r = [1.0, 0.5, 0.0, 0.5, 1.0, 0.0, 0.0, 0.0, 1.0];
        let lk = call(e, &v, &s, Some(&r), true);
        assert_eq!(lk.code, 0);
        let g = &lk.grad;
        let mut var = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                var += g[i] * g[j] * s[i] * s[j] * r[i * 3 + j];
            }
        }
        assert!(close(lk.sd, var.sqrt()));
        assert_eq!(g[0], 1.0);
        assert_eq!(
            g[1], 1.5,
            "plain order: the coefficient has the airmass as its partial"
        );
        let (_, sd, rg) = (e.rust)(&v, &s, Some(&r)).unwrap();
        assert_eq!(sd.to_bits(), lk.sd.to_bits());
        assert_eq!(rg[2].to_bits(), g[2].to_bits());
    }

    /// Given an input whose two-sigma interval leaves its range, When propagation runs,
    /// Then the status is 0 and the note names the input; touching the boundary gives no note.
    #[test]
    fn warn_at_input_limits() {
        let t = table();
        let e = find(&t, "ab_magnitude");
        let o = call(e, &[1.0], &[0.8], None, false);
        assert_eq!((o.code, o.note), (0, 1 + 256));
        let o2 = call(e, &[1.0], &[0.5], None, false);
        assert_eq!(
            (o2.code, o2.note),
            (0, 0),
            "touching the boundary is no warning"
        );
    }

    fn field(d: &RmAstroobsErrorDetail) -> String {
        d.field
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| char::from(c.to_ne_bytes()[0]))
            .collect()
    }

    /// Given a clamp seam near a deciding quantity, When propagation runs with a deviation that
    /// reaches it, Then the status is 0, the full result is returned and the note names the input;
    /// with exact inputs there is no note.
    #[test]
    fn seam_near_limit_keeps_full_result() {
        let t = table();
        let e = find(&t, "refraction_shell_from_apparent");
        let v = [1.5, 1.000_277, 800.0];
        let o = call(e, &v, &[0.05, 0.0, 0.0], None, true);
        assert_eq!((o.code, o.note & 255), (0, 1));
        assert!(o.value.is_finite() && o.sd.is_finite() && o.sd > 0.0);
        let (rv, rsd, rg) = (e.rust)(&v, &[0.05, 0.0, 0.0], None).unwrap();
        assert_eq!(o.value.to_bits(), rv.to_bits());
        assert_eq!(o.sd.to_bits(), rsd.to_bits());
        assert_eq!(o.grad[0].to_bits(), rg[0].to_bits());
        let x = call(e, &v, &[0.0; 3], None, true);
        assert_eq!((x.code, x.note, x.sd.to_bits()), (0, 0, 0.0_f64.to_bits()));
    }

    /// Given sentinel outputs and bad inputs, When propagation runs, Then the error is specific and
    /// no output buffer changes.
    #[test]
    fn reject_invalid_without_partial_writes() {
        let t = table();
        let e = find(&t, "airmass_spherical");
        for bad in [-1.0, f64::INFINITY, f64::NAN] {
            let o = call(e, &[0.5, 758.0], &[bad, 0.0], None, true);
            assert_eq!(o.code, RM_ASTROOBS_INVALID_INPUT + 256 * 2);
            assert_eq!(o.detail.code, o.code);
            assert_eq!(field(&o.detail), "std_dev");
            assert_eq!((o.value, o.sd, o.note), (-7.0, -7.0, -7));
            assert!(o.grad.iter().all(|g| g.to_bits() == (-7.0_f64).to_bits()));
        }
        let o = call(e, &[f64::NAN, 758.0], &[0.0, 0.0], None, true);
        assert_eq!(o.code & 255, RM_ASTROOBS_INVALID_INPUT);
        assert_eq!(o.value, -7.0);
        let mut sd = -7.0;
        // SAFETY: the export reports a null pointer without writing.
        let code = unsafe {
            (e.c)(
                [0.5, 758.0].as_ptr(),
                [0.0; 2].as_ptr(),
                core::ptr::null(),
                core::ptr::null_mut(),
                &raw mut sd,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code & 255, RM_ASTROOBS_NULL_POINTER);
        assert_eq!(sd, -7.0);
        assert_eq!(call(e, &[0.5, 758.0], &[0.0, 0.0], None, false).code, 0);
    }

    /// Given four threads with distinct valid and error cases, When they run concurrently,
    /// Then each gets the same result as its serial call.
    #[test]
    fn four_threads() {
        let t = table();
        let e = find(&t, "observed_magnitude");
        let cases: [([f64; 3], [f64; 3]); 4] = [
            ([10.0, 0.2, 1.5], [0.01, 0.02, 0.0]),
            ([10.0, 0.2, 0.1], [0.01, 0.02, 0.1]),
            ([10.0, 0.2, 1.5], [-1.0, 0.0, 0.0]),
            ([f64::NAN, 0.2, 1.5], [0.0; 3]),
        ];
        let serial: Vec<_> = cases
            .iter()
            .map(|(v, s)| call(e, v, s, None, true))
            .collect();
        std::thread::scope(|sc| {
            let hs: Vec<_> = cases
                .iter()
                .map(|(v, s)| {
                    sc.spawn(|| {
                        (0..200)
                            .map(|_| call(e, v, s, None, true))
                            .next_back()
                            .unwrap()
                    })
                })
                .collect();
            for (h, s) in hs.into_iter().zip(&serial) {
                let o = h.join().unwrap();
                assert_eq!(
                    (o.code, o.note, o.value.to_bits(), o.sd.to_bits()),
                    (s.code, s.note, s.value.to_bits(), s.sd.to_bits())
                );
                assert_eq!(o.grad, s.grad);
                assert_eq!(o.detail, s.detail);
            }
        });
    }
}
