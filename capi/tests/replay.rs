//! Fixture replay, input positions and concurrent calls through the C ABI.
#[cfg(test)]
mod tests {
    use core::ffi::c_char;
    use ricemath_astro_obs::{
        Error, airmass, chapman, extinction, fluxdensity, horizon, magnitude, platescale,
        refraction, snr,
    };
    use ricemath_astro_obs_capi::{self as c, RmAstroobsErrorDetail, RmAstroobsLineFit};

    type Detail = (
        i32,
        u32,
        u64,
        u64,
        u64,
        u64,
        u64,
        [c_char; 32],
        [c_char; 128],
    );

    fn detail_key(d: RmAstroobsErrorDetail) -> Detail {
        (
            d.code,
            d.set,
            d.expected,
            d.found,
            d.index,
            d.expected_value.to_bits(),
            d.found_value.to_bits(),
            d.field,
            d.reason,
        )
    }

    fn detail(fill: u8) -> RmAstroobsErrorDetail {
        RmAstroobsErrorDetail {
            code: i32::from(fill),
            set: u32::from(fill),
            expected: u64::from(fill),
            found: u64::from(fill),
            index: u64::from(fill),
            expected_value: f64::from(fill),
            found_value: f64::from(fill),
            field: [c_char::from_ne_bytes([fill]); 32],
            reason: [c_char::from_ne_bytes([fill]); 128],
        }
    }

    #[derive(Clone, Debug)]
    struct Row<T> {
        function: &'static str,
        args: Vec<T>,
        error: bool,
    }

    fn rows<T: core::str::FromStr>(text: &'static str, supported: &[&str]) -> Vec<Row<T>>
    where
        T::Err: core::fmt::Debug,
    {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |name| columns.iter().position(|c| *c == name).unwrap();
        let args = ["a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8"].map(col);
        lines
            .filter_map(|line| {
                let cells: Vec<_> = line.split('\t').collect();
                let function = cells[col("function")];
                if !supported.contains(&function) {
                    return None;
                }
                Some(Row {
                    function,
                    args: args
                        .iter()
                        .map(|i| cells[*i])
                        .filter(|v| *v != "-")
                        .map(|v| v.parse::<T>().unwrap())
                        .collect(),
                    error: cells[col("error")] != "-",
                })
            })
            .collect()
    }

    fn expected_code(e: &Error, positions: &[(&str, i32)]) -> i32 {
        match e {
            Error::InvalidInput { name, .. } => {
                let position = positions.iter().find(|(n, _)| n == name).unwrap().1;
                1 + 256 * (position + 1)
            }
            Error::NoValue { .. } => 2,
            other => panic!("unknown core error: {other:?}"),
        }
    }

    macro_rules! replay_modules {
        ($( $module:ident::$fun:ident, $c64:ident, $c32:ident, $( $name:literal $pos:literal ),+; )+
         @fit $fit64:ident, $fit32:ident, $an:literal $ap:literal, $mn:literal $mp:literal;) => {
            replay_modules!(@module double, f64, u64, include_str!("../../tests/fixtures/values.tsv"), 1821, 442,
                $fit64, $an $ap, $mn $mp; $( $module::$fun, $c64, $( $name $pos ),+; )+);
            replay_modules!(@module single, f32, u32, include_str!("../../tests/fixtures/values_f32.tsv"), 1812, 462,
                $fit32, $an $ap, $mn $mp; $( $module::$fun, $c32, $( $name $pos ),+; )+);
        };
        (@module $mod:ident, $ty:ty, $bits:ty, $text:expr, $min:literal, $errors:literal,
         $fit:ident, $an:literal $ap:literal, $mn:literal $mp:literal;
         $( $module:ident::$fun:ident, $c:ident, $( $name:literal $pos:literal ),+; )+) => {
            mod $mod {
                use super::*;
                const MARK: $ty = -123.0;
                const FUNCTIONS: &[&str] = &[$(stringify!($fun),)+ "langley_fit"];
                type Outcome = (i32, [$bits; 2], Detail);

                fn expected(result: Result<[$ty; 2], Error>, positions: &[(&str, i32)], names: &[&str]) -> Outcome {
                    match result {
                        Ok(values) => (0, values.map(<$ty>::to_bits), detail_key(detail(0))),
                        Err(e) => (expected_code(&e, positions), [MARK.to_bits(); 2],
                            detail_key(c::fault_of(&e, names).detail())),
                    }
                }

                fn core_call(row: &Row<$ty>) -> Outcome {
                    let a = &row.args;
                    match row.function {
                        $(stringify!($fun) => expected($module::$fun($(a[$pos]),+).map(|v| [v, MARK]),
                            &[$(($name, $pos)),+], &[$($name,)+ "out"]),)+
                        "langley_fit" => {
                            let (a, m) = a.split_at(a.len() / 2);
                            expected(extinction::langley_fit(a, m).map(|v| [v.slope, v.intercept]),
                                &[($an, $ap), ($mn, $mp)],
                                &[$an, "airmass_len", $mn, "magnitude_len", "out"])
                        }
                        name => panic!("unsupported function {name}"),
                    }
                }

                fn invoke<O: Copy>(marker: O, mut call: impl FnMut(*mut O, *mut RmAstroobsErrorDetail) -> i32,
                    bits: impl Fn(O) -> [$bits; 2]) -> Outcome {
                    let mut out = marker;
                    let mut d = detail(91);
                    let code = call(&raw mut out, &raw mut d);
                    let result = (code, bits(out), detail_key(d));
                    if code != 0 {
                        let mut out = marker;
                        let again = call(&raw mut out, core::ptr::null_mut());
                        assert_eq!((again, bits(out)), (code, result.1), "null detail differs");
                    }
                    result
                }

                fn c_call(row: &Row<$ty>) -> Outcome {
                    let a = &row.args;
                    match row.function {
                        $(stringify!($fun) => invoke(MARK, |out, d| {
                            // SAFETY: output and optional detail point to separate live locals.
                            unsafe { c::$c($(a[$pos],)+ out, d) }
                        }, |v| [v.to_bits(), MARK.to_bits()]),)+
                        "langley_fit" => {
                            let (a, m) = a.split_at(a.len() / 2);
                            invoke(RmAstroobsLineFit { slope: MARK, intercept: MARK }, |out, d| {
                                // SAFETY: slices remain live; output and detail are separate locals.
                                unsafe { c::$fit(&raw const a[0], a.len(), &raw const m[0], m.len(), out, d) }
                            }, |v| [v.slope.to_bits(), v.intercept.to_bits()])
                        }
                        name => panic!("unsupported function {name}"),
                    }
                }

                fn threads(rows: &[Row<$ty>]) {
                    let baseline: Vec<_> = rows.iter().map(c_call).collect();
                    std::thread::scope(|scope| {
                        for start in 0..4 {
                            let baseline = &baseline;
                            scope.spawn(move || {
                                for offset in 0..rows.len() * 3 {
                                    let i = (start + offset) % rows.len();
                                    assert_eq!(c_call(&rows[i]), baseline[i], "thread row {i}: {:?}", rows[i]);
                                }
                            });
                        }
                    });
                }

                #[test]
                fn replay() {
                    let rows = rows::<$ty>($text, FUNCTIONS);
                    let mut failures = Vec::new();
                    let mut errors = 0;
                    for row in &rows {
                        let want = core_call(row);
                        let got = c_call(row);
                        errors += usize::from(got.0 != 0);
                        if got != want && failures.len() < 20 {
                            failures.push(format!("{} {:?}: core={want:?}, C={got:?}", row.function, row.args));
                        }
                    }
                    println!("{}: {} rows, {errors} error rows", stringify!($ty), rows.len());
                    assert!(failures.is_empty(), "{}", failures.join("\n"));
                    assert!(rows.len() >= $min);
                    assert!(errors >= $errors);
                    assert_eq!(errors, rows.iter().filter(|r| r.error).count());
                    for name in FUNCTIONS {
                        assert!(rows.iter().any(|r| r.function == *name), "missing {name}");
                    }
                    threads(&rows);
                }

                #[test]
                fn nan_gives_the_position() {
                    let rows = rows::<$ty>($text, FUNCTIONS);
                    let mut calls = 0;
                    $( {
                        let row = rows.iter().find(|r| r.function == stringify!($fun) && core_call(r).0 == 0).unwrap();
                        $( {
                            let mut row = row.clone();
                            row.args[$pos] = <$ty>::NAN;
                            assert_eq!(c_call(&row).0, 1 + 256 * ($pos + 1), "{} input {}", row.function, $name);
                            calls += 1;
                        } )+
                    } )+
                    assert_eq!(calls, 83);
                }
            }
        };
    }

    replay_modules! {
        airmass::airmass_plane_parallel, rm_astroobs_airmass_plane_parallel, rm_astroobs_airmass_plane_parallel_f32, "zenith" 0;
        airmass::airmass_spherical, rm_astroobs_airmass_spherical, rm_astroobs_airmass_spherical_f32, "zenith" 0, "radius_ratio" 1;
        chapman::airmass_exponential, rm_astroobs_airmass_exponential, rm_astroobs_airmass_exponential_f32, "zenith" 0, "radius_ratio" 1;
        refraction::refraction_from_apparent, rm_astroobs_refraction_from_apparent, rm_astroobs_refraction_from_apparent_f32, "apparent_zenith" 0, "index" 1;
        refraction::refraction_from_true, rm_astroobs_refraction_from_true, rm_astroobs_refraction_from_true_f32, "true_zenith" 0, "index" 1;
        refraction::differential_refraction, rm_astroobs_differential_refraction, rm_astroobs_differential_refraction_f32, "true_zenith" 0, "index_1" 1, "index_2" 2;
        refraction::refraction_tan_series, rm_astroobs_refraction_tan_series, rm_astroobs_refraction_tan_series_f32, "apparent_zenith" 0, "a" 1, "b" 2;
        horizon::zenith_distance, rm_astroobs_zenith_distance, rm_astroobs_zenith_distance_f32, "hour_angle" 0, "declination" 1, "latitude" 2;
        horizon::parallactic_angle, rm_astroobs_parallactic_angle, rm_astroobs_parallactic_angle_f32, "hour_angle" 0, "declination" 1, "latitude" 2;
        horizon::hour_angle_at_zenith_distance, rm_astroobs_hour_angle_at_zenith_distance, rm_astroobs_hour_angle_at_zenith_distance_f32, "zenith" 0, "declination" 1, "latitude" 2;
        extinction::observed_magnitude, rm_astroobs_observed_magnitude, rm_astroobs_observed_magnitude_f32, "magnitude" 0, "coefficient" 1, "airmass" 2;
        extinction::extra_atmospheric_magnitude, rm_astroobs_extra_atmospheric_magnitude, rm_astroobs_extra_atmospheric_magnitude_f32, "magnitude" 0, "coefficient" 1, "airmass" 2;
        extinction::transmission, rm_astroobs_transmission, rm_astroobs_transmission_f32, "optical_depth" 0, "airmass" 1;
        extinction::extinction_from_optical_depth, rm_astroobs_extinction_from_optical_depth, rm_astroobs_extinction_from_optical_depth_f32, "optical_depth" 0;
        extinction::optical_depth_from_extinction, rm_astroobs_optical_depth_from_extinction, rm_astroobs_optical_depth_from_extinction_f32, "coefficient" 0;
        magnitude::magnitude_from_flux_ratio, rm_astroobs_magnitude_from_flux_ratio, rm_astroobs_magnitude_from_flux_ratio_f32, "ratio" 0;
        magnitude::flux_ratio_from_magnitude, rm_astroobs_flux_ratio_from_magnitude, rm_astroobs_flux_ratio_from_magnitude_f32, "magnitude_difference" 0;
        magnitude::magnitude_sum, rm_astroobs_magnitude_sum, rm_astroobs_magnitude_sum_f32, "magnitude_1" 0, "magnitude_2" 1;
        magnitude::distance_modulus, rm_astroobs_distance_modulus, rm_astroobs_distance_modulus_f32, "distance_pc" 0;
        magnitude::distance_from_modulus, rm_astroobs_distance_from_modulus, rm_astroobs_distance_from_modulus_f32, "modulus" 0;
        magnitude::absolute_magnitude, rm_astroobs_absolute_magnitude, rm_astroobs_absolute_magnitude_f32, "magnitude" 0, "distance_pc" 1;
        magnitude::magnitude_per_pixel, rm_astroobs_magnitude_per_pixel, rm_astroobs_magnitude_per_pixel_f32, "surface_brightness" 0, "pixel_area" 1;
        magnitude::count_rate, rm_astroobs_count_rate, rm_astroobs_count_rate_f32, "magnitude" 0, "zero_point" 1;
        fluxdensity::ab_magnitude, rm_astroobs_ab_magnitude, rm_astroobs_ab_magnitude_f32, "flux_density" 0;
        fluxdensity::flux_density_from_ab, rm_astroobs_flux_density_from_ab, rm_astroobs_flux_density_from_ab_f32, "magnitude" 0;
        fluxdensity::st_magnitude, rm_astroobs_st_magnitude, rm_astroobs_st_magnitude_f32, "flux_density" 0;
        fluxdensity::flux_density_from_st, rm_astroobs_flux_density_from_st, rm_astroobs_flux_density_from_st_f32, "magnitude" 0;
        fluxdensity::flux_nu_from_lambda, rm_astroobs_flux_nu_from_lambda, rm_astroobs_flux_nu_from_lambda_f32, "flux_density" 0, "wavelength" 1;
        fluxdensity::flux_lambda_from_nu, rm_astroobs_flux_lambda_from_nu, rm_astroobs_flux_lambda_from_nu_f32, "flux_density" 0, "wavelength" 1;
        platescale::plate_scale, rm_astroobs_plate_scale, rm_astroobs_plate_scale_f32, "focal_length" 0;
        platescale::angular_size, rm_astroobs_angular_size, rm_astroobs_angular_size_f32, "size" 0, "focal_length" 1;
        platescale::size_from_angle, rm_astroobs_size_from_angle, rm_astroobs_size_from_angle_f32, "angle" 0, "focal_length" 1;
        platescale::focal_plane_angle, rm_astroobs_focal_plane_angle, rm_astroobs_focal_plane_angle_f32, "offset" 0, "focal_length" 1;
        platescale::focal_plane_offset, rm_astroobs_focal_plane_offset, rm_astroobs_focal_plane_offset_f32, "angle" 0, "focal_length" 1;
        platescale::diffraction_limit, rm_astroobs_diffraction_limit, rm_astroobs_diffraction_limit_f32, "wavelength" 0, "aperture" 1;
        snr::signal_to_noise, rm_astroobs_signal_to_noise, rm_astroobs_signal_to_noise_f32, "source_rate" 0, "sky_rate" 1, "dark_rate" 2, "read_noise" 3, "pixels" 4, "exposure" 5;
        snr::exposure_time, rm_astroobs_exposure_time, rm_astroobs_exposure_time_f32, "snr" 0, "source_rate" 1, "sky_rate" 2, "dark_rate" 3, "read_noise" 4, "pixels" 5;
        snr::limiting_source_rate, rm_astroobs_limiting_source_rate, rm_astroobs_limiting_source_rate_f32, "snr" 0, "exposure" 1, "sky_rate" 2, "dark_rate" 3, "read_noise" 4, "pixels" 5;
        @fit rm_astroobs_langley_fit, rm_astroobs_langley_fit_f32, "airmass" 0, "magnitude" 2;
    }
}
