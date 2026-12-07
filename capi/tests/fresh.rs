//! Fresh route O replay, error position and detail replacement through the C ABI, both lanes.
#[cfg(test)]
mod tests {
    use core::ffi::c_char;
    use ricemath_astro_obs_capi::{self as c, RmAstroobsErrorDetail, RmAstroobsLineFit};

    const TABLE: &str = include_str!("../../tests/sverif/generated/fresh_points.tsv");

    fn blank() -> RmAstroobsErrorDetail {
        RmAstroobsErrorDetail {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }

    fn filled() -> RmAstroobsErrorDetail {
        let mut d = blank();
        d.code = 77;
        d.field = [c_char::from_ne_bytes(*b"x"); 32];
        d.reason = [c_char::from_ne_bytes(*b"y"); 128];
        d
    }

    fn text(field: &[c_char]) -> String {
        field
            .iter()
            .take_while(|v| **v != 0)
            .map(|v| char::from(v.to_ne_bytes()[0]))
            .collect()
    }

    fn same(a: &RmAstroobsErrorDetail, b: &RmAstroobsErrorDetail) -> bool {
        (
            a.code, a.set, a.expected, a.found, a.index, a.field, a.reason,
        ) == (
            b.code, b.set, b.expected, b.found, b.index, b.field, b.reason,
        ) && a.expected_value.to_bits() == b.expected_value.to_bits()
            && a.found_value.to_bits() == b.found_value.to_bits()
    }

    macro_rules! lane {
        ($call:ident, $ty:ty, $total:ident, $fit:ident; $( $fun:ident($($i:literal),*) $c:ident; )*) => {
            /// Calls one exported function: status, result as f64 and the detail record.
            fn $call(name: &str, part: &str, a: &[$ty], d: &mut RmAstroobsErrorDetail) -> (i32, f64) {
                let mut out: $ty = -123.0;
                let code = match name {
                    $(
                        // SAFETY: output and detail are separate live locals.
                        stringify!($fun) => unsafe { c::$c($(a[$i],)* &raw mut out, d) },
                    )*
                    // SAFETY: the slice is live for the call; output and detail are separate locals.
                    "magnitude_total" => unsafe { c::$total(a.as_ptr(), a.len(), &raw mut out, d) },
                    "langley_fit" => {
                        let (x, m) = a.split_at(a.len() / 2);
                        let mut fit = RmAstroobsLineFit { slope: out, intercept: out };
                        // SAFETY: slices are live; output and detail are separate locals.
                        let code = unsafe { c::$fit(x.as_ptr(), x.len(), m.as_ptr(), m.len(), &raw mut fit, d) };
                        out = if part == "slope" { fit.slope } else { fit.intercept };
                        code
                    }
                    other => panic!("no C function for {other}"),
                };
                (code, f64::from(out))
            }
        };
    }

    macro_rules! lanes {
        ($( $fun:ident($($i:literal),*) $c64:ident $c32:ident; )*) => {
            lane!(call_f64, f64, rm_astroobs_magnitude_total, rm_astroobs_langley_fit; $( $fun($($i),*) $c64; )*);
            lane!(call_f32, f32, rm_astroobs_magnitude_total_f32, rm_astroobs_langley_fit_f32; $( $fun($($i),*) $c32; )*);
        };
    }

    lanes! {
        airmass_plane_parallel(0) rm_astroobs_airmass_plane_parallel rm_astroobs_airmass_plane_parallel_f32;
        airmass_spherical(0,1) rm_astroobs_airmass_spherical rm_astroobs_airmass_spherical_f32;
        airmass_exponential(0,1) rm_astroobs_airmass_exponential rm_astroobs_airmass_exponential_f32;
        refraction_from_apparent(0,1) rm_astroobs_refraction_from_apparent rm_astroobs_refraction_from_apparent_f32;
        refraction_from_true(0,1) rm_astroobs_refraction_from_true rm_astroobs_refraction_from_true_f32;
        differential_refraction(0,1,2) rm_astroobs_differential_refraction rm_astroobs_differential_refraction_f32;
        refraction_tan_series(0,1,2) rm_astroobs_refraction_tan_series rm_astroobs_refraction_tan_series_f32;
        zenith_distance(0,1,2) rm_astroobs_zenith_distance rm_astroobs_zenith_distance_f32;
        parallactic_angle(0,1,2) rm_astroobs_parallactic_angle rm_astroobs_parallactic_angle_f32;
        hour_angle_at_zenith_distance(0,1,2) rm_astroobs_hour_angle_at_zenith_distance rm_astroobs_hour_angle_at_zenith_distance_f32;
        observed_magnitude(0,1,2) rm_astroobs_observed_magnitude rm_astroobs_observed_magnitude_f32;
        extra_atmospheric_magnitude(0,1,2) rm_astroobs_extra_atmospheric_magnitude rm_astroobs_extra_atmospheric_magnitude_f32;
        transmission(0,1) rm_astroobs_transmission rm_astroobs_transmission_f32;
        extinction_from_optical_depth(0) rm_astroobs_extinction_from_optical_depth rm_astroobs_extinction_from_optical_depth_f32;
        optical_depth_from_extinction(0) rm_astroobs_optical_depth_from_extinction rm_astroobs_optical_depth_from_extinction_f32;
        magnitude_from_flux_ratio(0) rm_astroobs_magnitude_from_flux_ratio rm_astroobs_magnitude_from_flux_ratio_f32;
        flux_ratio_from_magnitude(0) rm_astroobs_flux_ratio_from_magnitude rm_astroobs_flux_ratio_from_magnitude_f32;
        magnitude_sum(0,1) rm_astroobs_magnitude_sum rm_astroobs_magnitude_sum_f32;
        distance_modulus(0) rm_astroobs_distance_modulus rm_astroobs_distance_modulus_f32;
        distance_from_modulus(0) rm_astroobs_distance_from_modulus rm_astroobs_distance_from_modulus_f32;
        absolute_magnitude(0,1) rm_astroobs_absolute_magnitude rm_astroobs_absolute_magnitude_f32;
        magnitude_per_pixel(0,1) rm_astroobs_magnitude_per_pixel rm_astroobs_magnitude_per_pixel_f32;
        count_rate(0,1) rm_astroobs_count_rate rm_astroobs_count_rate_f32;
        ab_magnitude(0) rm_astroobs_ab_magnitude rm_astroobs_ab_magnitude_f32;
        flux_density_from_ab(0) rm_astroobs_flux_density_from_ab rm_astroobs_flux_density_from_ab_f32;
        st_magnitude(0) rm_astroobs_st_magnitude rm_astroobs_st_magnitude_f32;
        flux_density_from_st(0) rm_astroobs_flux_density_from_st rm_astroobs_flux_density_from_st_f32;
        flux_nu_from_lambda(0,1) rm_astroobs_flux_nu_from_lambda rm_astroobs_flux_nu_from_lambda_f32;
        flux_lambda_from_nu(0,1) rm_astroobs_flux_lambda_from_nu rm_astroobs_flux_lambda_from_nu_f32;
        plate_scale(0) rm_astroobs_plate_scale rm_astroobs_plate_scale_f32;
        angular_size(0,1) rm_astroobs_angular_size rm_astroobs_angular_size_f32;
        size_from_angle(0,1) rm_astroobs_size_from_angle rm_astroobs_size_from_angle_f32;
        focal_plane_angle(0,1) rm_astroobs_focal_plane_angle rm_astroobs_focal_plane_angle_f32;
        focal_plane_offset(0,1) rm_astroobs_focal_plane_offset rm_astroobs_focal_plane_offset_f32;
        diffraction_limit(0,1) rm_astroobs_diffraction_limit rm_astroobs_diffraction_limit_f32;
        signal_to_noise(0,1,2,3,4,5) rm_astroobs_signal_to_noise rm_astroobs_signal_to_noise_f32;
        exposure_time(0,1,2,3,4,5) rm_astroobs_exposure_time rm_astroobs_exposure_time_f32;
        limiting_source_rate(0,1,2,3,4,5) rm_astroobs_limiting_source_rate rm_astroobs_limiting_source_rate_f32;
        optical_depth_power_law(0,1,2,3) rm_astroobs_optical_depth_power_law rm_astroobs_optical_depth_power_law_f32;
        angstrom_exponent(0,1,2,3) rm_astroobs_angstrom_exponent rm_astroobs_angstrom_exponent_f32;
        rayleigh_optical_depth(0,1,2,3,4) rm_astroobs_rayleigh_optical_depth rm_astroobs_rayleigh_optical_depth_f32;
        zenith_distance_rate(0,1,2) rm_astroobs_zenith_distance_rate rm_astroobs_zenith_distance_rate_f32;
        parallactic_angle_rate(0,1,2) rm_astroobs_parallactic_angle_rate rm_astroobs_parallactic_angle_rate_f32;
        surface_brightness(0,1) rm_astroobs_surface_brightness rm_astroobs_surface_brightness_f32;
        apparent_magnitude(0,1) rm_astroobs_apparent_magnitude rm_astroobs_apparent_magnitude_f32;
        magnitude_error_from_snr(0) rm_astroobs_magnitude_error_from_snr rm_astroobs_magnitude_error_from_snr_f32;
        refraction_shell_from_apparent(0,1,2) rm_astroobs_refraction_shell_from_apparent rm_astroobs_refraction_shell_from_apparent_f32;
        refraction_shell_from_true(0,1,2) rm_astroobs_refraction_shell_from_true rm_astroobs_refraction_shell_from_true_f32;
        signal_to_noise_ccd(0,1,2,3,4,5,6,7) rm_astroobs_signal_to_noise_ccd rm_astroobs_signal_to_noise_ccd_f32;
        exposure_time_ccd(0,1,2,3,4,5,6,7) rm_astroobs_exposure_time_ccd rm_astroobs_exposure_time_ccd_f32;
        limiting_source_rate_ccd(0,1,2,3,4,5,6,7) rm_astroobs_limiting_source_rate_ccd rm_astroobs_limiting_source_rate_ccd_f32;
    }

    struct Fresh {
        function: &'static str,
        part: &'static str,
        args: Vec<&'static str>,
        both: bool,
        o: f64,
        scale: f64,
        k: f64,
    }

    fn fresh() -> Vec<Fresh> {
        TABLE
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .skip(1)
            .map(|line| {
                let cell: Vec<&'static str> = line.split('\t').collect();
                Fresh {
                    function: cell[0],
                    part: cell[1],
                    args: cell[2..10].iter().copied().filter(|v| *v != "-").collect(),
                    both: cell[10] == "both",
                    o: cell[11].parse().unwrap(),
                    scale: cell[12].parse().unwrap(),
                    k: cell[13].parse().unwrap(),
                }
            })
            .collect()
    }

    fn call(lane: u32, row: &Fresh, args: &[f64], d: &mut RmAstroobsErrorDetail) -> (i32, f64) {
        if lane == 64 {
            call_f64(row.function, row.part, args, d)
        } else {
            // Every lane-32 input is an f32 value held in an f64, so the decimal text gives it back exactly.
            let narrow: Vec<f32> = args
                .iter()
                .map(|v| v.to_string().parse().unwrap())
                .collect();
            call_f32(row.function, row.part, &narrow, d)
        }
    }

    // Given the fresh table, each C function in each lane meets abs(y - o) <= k * eps * scale.
    #[test]
    fn fresh_rows_meet_route_o() {
        let rows = fresh();
        let mut checked = 0;
        let mut names = std::collections::BTreeSet::new();
        for row in &rows {
            names.insert(row.function);
            for lane in [64, 32] {
                if lane == 32 && !row.both {
                    continue;
                }
                let args: Vec<f64> = if lane == 64 {
                    row.args.iter().map(|v| v.parse().unwrap()).collect()
                } else {
                    row.args
                        .iter()
                        .map(|v| f64::from(v.parse::<f32>().unwrap()))
                        .collect()
                };
                let eps = if lane == 64 {
                    f64::EPSILON
                } else {
                    f64::from(f32::EPSILON)
                };
                let mut d = filled();
                let (code, y) = call(lane, row, &args, &mut d);
                assert_eq!(code, 0, "f{lane} {}: {}", row.function, text(&d.reason));
                assert!(
                    same(&d, &blank()),
                    "f{lane} {}: success left an old detail",
                    row.function
                );
                let bound = row.k * eps * row.scale;
                assert!(
                    (y - row.o).abs() <= bound,
                    "f{lane} {} {:?}: {y:e}, bound {bound:e}",
                    row.function,
                    row.args
                );
                checked += 1;
            }
        }
        assert_eq!(names.len(), 53);
        assert!(checked >= 400, "only {checked} checks");
    }

    // Given a NaN first input, then alternating failure and success calls, each failure reports
    // position 0, a kind and the first input name, and each success replaces the detail.
    #[test]
    fn nan_first_input_alternates_with_success() {
        let rows = fresh();
        let mut done = std::collections::BTreeSet::new();
        for row in &rows {
            if row.function == "langley_fit" || !done.insert(row.function) {
                continue;
            }
            let args: Vec<f64> = row
                .args
                .iter()
                .map(|v| f64::from(v.parse::<f32>().unwrap()))
                .collect();
            let mut bad = args.clone();
            bad[0] = f64::NAN;
            for lane in [64, 32] {
                let mut d = filled();
                let good = call(lane, row, &args, &mut d);
                let mut first: Option<RmAstroobsErrorDetail> = None;
                for _ in 0..3 {
                    let mut e = filled();
                    let (code, _) = call(lane, row, &bad, &mut e);
                    assert_ne!(code, 0, "f{lane} {}", row.function);
                    assert_eq!(code >> 8, 1, "f{lane} {}: code {code}", row.function);
                    assert_ne!(
                        c::rm_astroobs_error_kind(code),
                        0,
                        "f{lane} {}",
                        row.function
                    );
                    assert!(!c::rm_astroobs_error_kind_name(code).is_null());
                    assert!(!text(&e.field).is_empty() && !text(&e.field).starts_with('x'));
                    if let Some(f) = &first {
                        assert!(
                            same(f, &e),
                            "f{lane} {}: repeated details differ",
                            row.function
                        );
                    }
                    first = Some(e);
                    let mut d = e;
                    let again = call(lane, row, &args, &mut d);
                    assert_eq!(again.0, good.0);
                    assert_eq!(
                        again.1.to_bits(),
                        good.1.to_bits(),
                        "f{lane} {}",
                        row.function
                    );
                    assert!(
                        same(&d, &blank()),
                        "f{lane} {}: success kept the error detail",
                        row.function
                    );
                }
            }
        }
        assert_eq!(done.len(), 52, "every function except langley_fit");
    }
}
