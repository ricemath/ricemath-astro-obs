//! Replay every fixture into a deterministic validation report: pass the output path first.

#[path = "../tests/common/mod.rs"]
mod common;

use core::str::FromStr;
use ricemath_astro_obs::airmass_exponential;
use ricemath_astro_obs::extinction::angstrom_exponent;
use ricemath_astro_obs::magnitude::apparent_magnitude;
use ricemath_astro_obs::snr::{exposure_time_ccd, limiting_source_rate_ccd};
use ricemath_astro_obs::spectrum::{
    AIR_CIDDOR_1996, AIR_EDLEN_1953, AIR_IUGG_1999, AIR_PECK_REEDER, AirIndexSet, air_refractivity,
    air_wavelength_from_vacuum, k_correction_power_law, log10_nu_l_nu,
};
use ricemath_astro_obs::{Error, Float, LineFit};
use ricemath_astro_obs::{
    ab_magnitude, flux_density_from_ab, flux_density_from_st, flux_lambda_from_nu,
    flux_nu_from_lambda, st_magnitude,
};
use ricemath_astro_obs::{
    absolute_magnitude, count_rate, distance_from_modulus, distance_modulus,
    flux_ratio_from_magnitude, magnitude_from_flux_ratio, magnitude_per_pixel, magnitude_sum,
};
use ricemath_astro_obs::{
    airmass_hardie, airmass_kasten_young, airmass_pickering, airmass_rozenberg, airmass_young,
    airmass_young_irvine, dawes_limit,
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

// Like `row!`, for a fixture file other than `values.tsv`: the paths are below `tests/`.
macro_rules! row_in {
    ($out:expr, $wide:expr, $narrow:expr, $function:ident, [$($arg:ident),*]) => {
        append_in::<f64, _>($out, $wide, $narrow, stringify!($function), "f64", |_, _, args| {
            match args {
                [$($arg),*] => $function($(*$arg),*),
                _ => Err(Error::NoValue { reason: "fixture arguments" }),
            }
        })?;
        append_in::<f32, _>($out, $wide, $narrow, stringify!($function), "f32", |_, _, args| {
            match args {
                [$($arg),*] => $function($(*$arg),*),
                _ => Err(Error::NoValue { reason: "fixture arguments" }),
            }
        })?;
    };
}

fn append_in<T, F>(
    out: &mut Vec<String>,
    wide: &str,
    narrow: &str,
    name: &str,
    kind: &str,
    call: F,
) -> Result<(), String>
where
    T: Float + FromStr,
    F: Fn(&str, &str, &[T]) -> Result<T, Error>,
{
    let r = common::replay_in::<T, _>(wide, narrow, name, call)?;
    push(out, name, kind, r);
    Ok(())
}

fn push(out: &mut Vec<String>, name: &str, kind: &str, r: common::Report) {
    out.push(format!(
        "  {{\"name\":\"{name}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}",
        r.rows, r.error_rows, r.x_rows, r.worst
    ));
}

fn append<T, F>(out: &mut Vec<String>, name: &str, kind: &str, call: F) -> Result<(), String>
where
    T: Float + FromStr,
    F: Fn(&str, &str, &[T]) -> Result<T, Error>,
{
    let r = common::replay::<T, _>(name, call)?;
    push(out, name, kind, r);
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

// The six interpolative air mass formulas: `tests/data/airmass_formulas.tsv` (f64 only), the
// tolerance of `tests/airmass_formulas.rs`: 1e-12 of `max(|value|, 1)`. `worst` is in units of
// that tolerance.
fn airmass_formulas(out: &mut Vec<String>) -> Result<(), String> {
    type Formula = fn(f64) -> Result<f64, Error>;
    let table = include_str!("../tests/data/airmass_formulas.tsv");
    let formulas: [(&str, Formula); 6] = [
        ("airmass_young_irvine", airmass_young_irvine::<f64>),
        ("airmass_hardie", airmass_hardie::<f64>),
        ("airmass_rozenberg", airmass_rozenberg::<f64>),
        ("airmass_kasten_young", airmass_kasten_young::<f64>),
        ("airmass_young", airmass_young::<f64>),
        ("airmass_pickering", airmass_pickering::<f64>),
    ];
    for (name, formula) in formulas {
        let mut report = common::Report::default();
        for line in table.lines().filter(|l| !l.starts_with('#')) {
            let mut cells = line.split('\t');
            if cells.next() != Some(name) {
                continue;
            }
            let (Some(zd), Some(want)) = (cells.next(), cells.next()) else {
                return Err(format!("airmass_formulas.tsv: bad row {line:?}"));
            };
            let zd: f64 = zd.parse().map_err(|_| format!("bad number {zd:?}"))?;
            let want: f64 = want.parse().map_err(|_| format!("bad number {want:?}"))?;
            let got = formula(zd * core::f64::consts::PI / 180.0)
                .map_err(|e| format!("{name} at {zd}: {e:?}"))?;
            let tolerance = 1e-12 * want.abs().max(1.0);
            let error = (got - want).abs();
            if error.is_nan() || error > tolerance {
                return Err(format!("{name} at {zd}: got {got}, want {want}"));
            }
            report.rows += 1;
            report.worst = report.worst.max(error / tolerance);
        }
        if report.rows == 0 {
            return Err(format!("airmass_formulas.tsv: no rows of {name}"));
        }
        push(out, name, "f64", report);
    }
    Ok(())
}

fn ccd(out: &mut Vec<String>) -> Result<(), String> {
    row_in!(
        out,
        "data/ccdeq.tsv",
        "data/ccdeq_f32.tsv",
        exposure_time_ccd,
        [a, b, c, d, e, f, g, h]
    );
    row_in!(
        out,
        "data/ccdeq.tsv",
        "data/ccdeq_f32.tsv",
        limiting_source_rate_ccd,
        [a, b, c, d, e, f, g, h]
    );
    Ok(())
}

fn seeing(out: &mut Vec<String>) -> Result<(), String> {
    row_in!(
        out,
        "fixtures/seeing.tsv",
        "fixtures/seeing_f32.tsv",
        dawes_limit,
        [a]
    );
    Ok(())
}

fn wavelaw(out: &mut Vec<String>) -> Result<(), String> {
    row_in!(
        out,
        "data/wavelaw.tsv",
        "data/wavelaw_f32.tsv",
        angstrom_exponent,
        [a, b, c, d]
    );
    Ok(())
}

fn magsum(out: &mut Vec<String>) -> Result<(), String> {
    row_in!(
        out,
        "data/magsum.tsv",
        "data/magsum_f32.tsv",
        apparent_magnitude,
        [a, b]
    );
    Ok(())
}

// The spectrum functions work in f64: `tests/data/spectrum.tsv`, the tolerance of
// `tests/spectrum.rs`: 1e-13 of the value. `worst` is in units of that tolerance.
fn spectrum(out: &mut Vec<String>) -> Result<(), String> {
    let table = include_str!("../tests/data/spectrum.tsv");
    let set = |key: &str| -> Option<&'static AirIndexSet> {
        match key {
            "ciddor" => Some(&AIR_CIDDOR_1996),
            "peck" => Some(&AIR_PECK_REEDER),
            "edlen" => Some(&AIR_EDLEN_1953),
            "iugg" => Some(&AIR_IUGG_1999),
            _ => None,
        }
    };
    for name in [
        "air_refractivity",
        "air_wavelength_from_vacuum",
        "k_correction_power_law",
        "log10_nu_l_nu",
    ] {
        let mut report = common::Report::default();
        for line in table.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let cells: Vec<&str> = line.split('\t').collect();
            let [function, key, a, b, c, want] = cells.as_slice() else {
                return Err(format!("spectrum.tsv: bad row {line:?}"));
            };
            if *function != name {
                continue;
            }
            let num = |t: &str| t.parse::<f64>().map_err(|_| format!("bad number {t:?}"));
            let (a, b, c, want) = (num(a)?, num(b)?, num(c)?, num(want)?);
            let air = |f: fn(&AirIndexSet, f64) -> Result<f64, Error>| match set(key) {
                Some(s) => f(s, a),
                None => Err(Error::NoValue {
                    reason: "air index set",
                }),
            };
            let got = match name {
                "air_refractivity" => air(air_refractivity),
                "air_wavelength_from_vacuum" => air(air_wavelength_from_vacuum),
                "k_correction_power_law" => k_correction_power_law(a, b),
                _ => log10_nu_l_nu(a, b, c),
            }
            .map_err(|e| format!("{line}: {e:?}"))?;
            let tolerance = 1e-13 * want.abs().max(1e-300);
            let error = (got - want).abs();
            if error.is_nan() || error > tolerance {
                return Err(format!("{line}: got {got}"));
            }
            report.rows += 1;
            report.worst = report.worst.max(error / tolerance);
        }
        if report.rows == 0 {
            return Err(format!("spectrum.tsv: no rows of {name}"));
        }
        push(out, name, "f64", report);
    }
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
    airmass_formulas(&mut out)?;
    ccd(&mut out)?;
    seeing(&mut out)?;
    wavelaw(&mut out)?;
    magsum(&mut out)?;
    spectrum(&mut out)?;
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
        assert_eq!(entries.len(), 104);
        let mut names = std::collections::BTreeSet::new();
        // The first 78 entries are the pairs of the first release; the rest are in the same order
        // as the code, and the six airmass formulas and four spectrum functions are f64 only.
        let (pairs, rest) = entries.split_at(78);
        for pair in pairs.chunks_exact(2) {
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
        for entry in rest {
            let name = entry.split(',').next().unwrap();
            assert!(
                !pairs
                    .iter()
                    .any(|e| e.starts_with(&format!("  {{\"name\":{name},")))
            );
            names.insert(name);
        }
        assert_eq!(names.len(), 39 + 15);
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
