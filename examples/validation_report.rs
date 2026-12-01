//! Replay every fixture into a deterministic validation report: pass the output path first.

#[path = "../tests/common/mod.rs"]
mod common;

use core::str::FromStr;
use ricemath_astro_obs::airmass_exponential;
use ricemath_astro_obs::{Error, Float, LineFit};
use ricemath_astro_obs::{
    ab_magnitude, flux_density_from_ab, flux_density_from_st, flux_lambda_from_nu,
    flux_nu_from_lambda, st_magnitude,
};
use ricemath_astro_obs::{
    absolute_magnitude, count_rate, distance_from_modulus, distance_modulus,
    flux_ratio_from_magnitude, magnitude_from_flux_ratio, magnitude_per_pixel, magnitude_sum,
};
use ricemath_astro_obs::{airmass_plane_parallel, airmass_spherical};
use ricemath_astro_obs::{
    angular_size, diffraction_limit, focal_plane_angle, focal_plane_offset, plate_scale,
    size_from_angle,
};
use ricemath_astro_obs::{
    differential_refraction, refraction_from_apparent, refraction_from_true, refraction_tan_series,
};
use ricemath_astro_obs::{exposure_time, limiting_source_rate, signal_to_noise};
use ricemath_astro_obs::{
    extinction_from_optical_depth, extra_atmospheric_magnitude, langley_fit, observed_magnitude,
    optical_depth_from_extinction, transmission,
};
use ricemath_astro_obs::{hour_angle_at_zenith_distance, parallactic_angle, zenith_distance};

// Each closure is instantiated for both float types, in the report's fixed order.
macro_rules! row {
    ($out:expr, $function:ident, [$($arg:ident),*]) => {
        row!($out, $function, |_, _, args| match args {
            [$($arg),*] => $function($(*$arg),*),
            _ => Err(Error::NoValue { reason: "fixture arguments" }),
        });
    };
    ($out:expr, $function:ident, $call:expr) => {
        append::<f64, _>($out, stringify!($function), "f64", $call)?;
        append::<f32, _>($out, stringify!($function), "f32", $call)?;
    };
}

fn append<T, F>(out: &mut Vec<String>, name: &str, kind: &str, call: F) -> Result<(), String>
where
    T: Float + FromStr,
    F: Fn(&str, &str, &[T]) -> Result<T, Error>,
{
    let r = common::replay::<T, _>(name, call)?;
    out.push(format!(
        "  {{\"name\":\"{name}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}",
        r.rows, r.error_rows, r.x_rows, r.worst
    ));
    Ok(())
}

fn pick<T: Float>(line: &LineFit<T>, field: &str) -> Result<T, Error> {
    match field {
        "slope" => Ok(line.slope),
        "intercept" => Ok(line.intercept),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn airmass(out: &mut Vec<String>) -> Result<(), String> {
    row!(out, airmass_plane_parallel, [a]);
    row!(out, airmass_spherical, [a, b]);
    Ok(())
}

fn chapman(out: &mut Vec<String>) -> Result<(), String> {
    row!(out, airmass_exponential, [a, b]);
    Ok(())
}

fn extinction(out: &mut Vec<String>) -> Result<(), String> {
    row!(out, observed_magnitude, [a, b, c]);
    row!(out, extra_atmospheric_magnitude, [a, b, c]);
    row!(out, transmission, [a, b]);
    row!(out, extinction_from_optical_depth, [a]);
    row!(out, optical_depth_from_extinction, [a]);
    row!(out, langley_fit, |_, field, args| {
        let (x, y) = args.split_at(args.len() / 2);
        langley_fit(x, y).and_then(|line| pick(&line, field))
    });
    Ok(())
}

fn fluxdensity(out: &mut Vec<String>) -> Result<(), String> {
    row!(out, ab_magnitude, [a]);
    row!(out, flux_density_from_ab, [a]);
    row!(out, st_magnitude, [a]);
    row!(out, flux_density_from_st, [a]);
    row!(out, flux_nu_from_lambda, [a, b]);
    row!(out, flux_lambda_from_nu, [a, b]);
    Ok(())
}

fn horizon(out: &mut Vec<String>) -> Result<(), String> {
    row!(out, zenith_distance, [a, b, c]);
    row!(out, parallactic_angle, [a, b, c]);
    row!(out, hour_angle_at_zenith_distance, [a, b, c]);
    Ok(())
}

fn magnitude(out: &mut Vec<String>) -> Result<(), String> {
    row!(out, magnitude_from_flux_ratio, [a]);
    row!(out, flux_ratio_from_magnitude, [a]);
    row!(out, magnitude_sum, [a, b]);
    row!(out, distance_modulus, [a]);
    row!(out, distance_from_modulus, [a]);
    row!(out, absolute_magnitude, [a, b]);
    row!(out, magnitude_per_pixel, [a, b]);
    row!(out, count_rate, [a, b]);
    Ok(())
}

fn platescale(out: &mut Vec<String>) -> Result<(), String> {
    row!(out, plate_scale, [a]);
    row!(out, angular_size, [a, b]);
    row!(out, size_from_angle, [a, b]);
    row!(out, focal_plane_angle, [a, b]);
    row!(out, focal_plane_offset, [a, b]);
    row!(out, diffraction_limit, [a, b]);
    Ok(())
}

fn refraction(out: &mut Vec<String>) -> Result<(), String> {
    row!(out, refraction_from_apparent, [a, b]);
    row!(out, refraction_from_true, [a, b]);
    row!(out, differential_refraction, [a, b, c]);
    row!(out, refraction_tan_series, [a, b, c]);
    Ok(())
}

fn snr(out: &mut Vec<String>) -> Result<(), String> {
    row!(out, signal_to_noise, [a, b, c, d, e, f]);
    row!(out, exposure_time, [a, b, c, d, e, f]);
    row!(out, limiting_source_rate, [a, b, c, d, e, f]);
    Ok(())
}

fn report() -> Result<String, String> {
    let mut out = Vec::new();
    airmass(&mut out)?;
    chapman(&mut out)?;
    extinction(&mut out)?;
    fluxdensity(&mut out)?;
    horizon(&mut out)?;
    magnitude(&mut out)?;
    platescale(&mut out)?;
    refraction(&mut out)?;
    snr(&mut out)?;
    Ok(format!("[\n{}\n]\n", out.join(",\n")))
}

fn main() -> Result<(), String> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected an output path")?;
    let text = report()?;
    std::fs::write(&path, text)
        .map_err(|e| format!("{}: {e}", std::path::Path::new(&path).display()))
}

#[cfg(test)]
mod tests {
    use super::report;

    #[test]
    fn report_has_all_functions_and_types_and_matches_committed_bytes() {
        let text = report().unwrap();
        let entries: Vec<_> = text
            .lines()
            .filter(|line| line.starts_with("  {"))
            .collect();
        assert_eq!(entries.len(), 78);
        let mut names = std::collections::BTreeSet::new();
        for pair in entries.chunks_exact(2) {
            let [wide, narrow] = pair else {
                panic!("missing float type")
            };
            assert!(wide.contains("\"type\":\"f64\""));
            assert!(narrow.contains("\"type\":\"f32\""));
            let name = wide.split(',').next().unwrap();
            assert_eq!(Some(name), narrow.split(',').next());
            assert!(names.insert(name));
        }
        assert_eq!(names.len(), 39);
        let committed = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/docs/validation-report.json"
        ))
        .unwrap();
        assert_eq!(text, committed);
    }

    #[test]
    fn failed_replay_returns_error_without_appending_a_report() {
        let mut out = Vec::new();
        let result =
            super::append::<f64, _>(&mut out, "airmass_plane_parallel", "f64", |_, _, _| Ok(0.0));
        assert!(result.unwrap_err().contains("failed rows"));
        assert!(out.is_empty());
    }
}
