//! Shared by `plain_api_unchanged.rs` (the check) and `plain_api_pin_writer.rs` (the writer of the
//! data): the dispatch of each public scalar function by name, and the readers of the signatures in
//! `src/` and in the C header.

use std::fs;
use std::path::PathBuf;

use ricemath_astro_obs::{Error, Float};

/// The repository root.
pub(crate) fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn squeeze(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.replace(", )", ")").replace("( ", "(")
}

/// Every `pub fn` at column 0 of a file in `src/`, as `(name, signature)`, sorted by name.
pub(crate) fn rust_signatures() -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut files: Vec<PathBuf> = fs::read_dir(root().join("src"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    for file in files {
        let text = fs::read_to_string(file).unwrap();
        let mut current: Option<String> = None;
        for line in text.lines() {
            if current.is_none() && line.starts_with("pub fn ") {
                current = Some(String::new());
            }
            if let Some(buf) = current.as_mut() {
                buf.push(' ');
                if let Some((head, _)) = line.split_once('{') {
                    buf.push_str(head);
                    let sig = squeeze(buf);
                    let name = sig
                        .trim_start_matches("pub fn ")
                        .split(['<', '('])
                        .next()
                        .unwrap_or("")
                        .to_string();
                    out.push((name, sig));
                    current = None;
                } else {
                    buf.push_str(line);
                }
            }
        }
    }
    out.sort();
    out
}

/// Every function declaration of `capi/include/ricemath_astroobs.h`, as `(name, declaration)`.
pub(crate) fn c_signatures() -> Vec<(String, String)> {
    let text = fs::read_to_string(root().join("capi/include/ricemath_astroobs.h")).unwrap();
    let mut out = Vec::new();
    let mut buf = String::new();
    for line in text.lines() {
        let starts_decl = !(line.starts_with('#')
            || line.starts_with(' ')
            || line.starts_with('/')
            || line.starts_with('}'));
        if buf.is_empty() && !(starts_decl && line.contains("rm_astroobs_") && line.contains('(')) {
            continue;
        }
        buf.push(' ');
        buf.push_str(line);
        if line.trim_end().ends_with(';') {
            let sig = squeeze(&buf);
            buf.clear();
            if let Some((head, _)) = sig.split_once('(') {
                if let Some(name) = head.rsplit("rm_astroobs_").next() {
                    out.push((name.to_string(), sig.clone()));
                }
            }
        }
    }
    out.sort();
    out
}

macro_rules! arity {
    ($T:ty, $m:ident, $f:ident, 1, $a:expr) => {{
        let [x1] = $a else { return None };
        Some(ricemath_astro_obs::$m::$f::<$T>(*x1))
    }};
    ($T:ty, $m:ident, $f:ident, 2, $a:expr) => {{
        let [x1, x2] = $a else { return None };
        Some(ricemath_astro_obs::$m::$f::<$T>(*x1, *x2))
    }};
    ($T:ty, $m:ident, $f:ident, 3, $a:expr) => {{
        let [x1, x2, x3] = $a else { return None };
        Some(ricemath_astro_obs::$m::$f::<$T>(*x1, *x2, *x3))
    }};
    ($T:ty, $m:ident, $f:ident, 4, $a:expr) => {{
        let [x1, x2, x3, x4] = $a else { return None };
        Some(ricemath_astro_obs::$m::$f::<$T>(*x1, *x2, *x3, *x4))
    }};
    ($T:ty, $m:ident, $f:ident, 5, $a:expr) => {{
        let [x1, x2, x3, x4, x5] = $a else {
            return None;
        };
        Some(ricemath_astro_obs::$m::$f::<$T>(*x1, *x2, *x3, *x4, *x5))
    }};
    ($T:ty, $m:ident, $f:ident, 6, $a:expr) => {{
        let [x1, x2, x3, x4, x5, x6] = $a else {
            return None;
        };
        Some(ricemath_astro_obs::$m::$f::<$T>(
            *x1, *x2, *x3, *x4, *x5, *x6,
        ))
    }};
    ($T:ty, $m:ident, $f:ident, 8, $a:expr) => {{
        let [x1, x2, x3, x4, x5, x6, x7, x8] = $a else {
            return None;
        };
        Some(ricemath_astro_obs::$m::$f::<$T>(
            *x1, *x2, *x3, *x4, *x5, *x6, *x7, *x8,
        ))
    }};
}

macro_rules! table {
    ($T:ty, $name:expr, $args:expr; $($m:ident :: $f:ident / $n:tt),* $(,)?) => {
        match $name {
            $(stringify!($f) => arity!($T, $m, $f, $n, $args),)*
            _ => None,
        }
    };
}

/// Calls the public scalar function `name` with `args`; `None` when the name or the count is unknown.
pub(crate) fn call<T: CallTable>(name: &str, args: &[T]) -> Option<Result<T, Error>> {
    T::call(name, args)
}

/// Dispatch for one float type.
pub(crate) trait CallTable: Float {
    fn call(name: &str, args: &[Self]) -> Option<Result<Self, Error>>;
}

macro_rules! impl_table {
    ($T:ty) => {
        impl CallTable for $T {
            fn call(name: &str, args: &[Self]) -> Option<Result<Self, Error>> {
                table!($T, name, args;
                    airmass::airmass_plane_parallel/1, airmass::airmass_spherical/2,
                    chapman::airmass_exponential/2,
                    extinction::observed_magnitude/3, extinction::extra_atmospheric_magnitude/3,
                    extinction::transmission/2, extinction::extinction_from_optical_depth/1,
                    extinction::optical_depth_from_extinction/1,
                    extinction::optical_depth_power_law/4, extinction::angstrom_exponent/4,
                    extinction::rayleigh_optical_depth/5,
                    fluxdensity::ab_magnitude/1, fluxdensity::flux_density_from_ab/1,
                    fluxdensity::st_magnitude/1, fluxdensity::flux_density_from_st/1,
                    fluxdensity::flux_nu_from_lambda/2, fluxdensity::flux_lambda_from_nu/2,
                    horizon::zenith_distance/3, horizon::parallactic_angle/3,
                    horizon::hour_angle_at_zenith_distance/3, horizon::zenith_distance_rate/3,
                    horizon::parallactic_angle_rate/3,
                    magnitude::magnitude_from_flux_ratio/1, magnitude::flux_ratio_from_magnitude/1,
                    magnitude::magnitude_sum/2, magnitude::distance_modulus/1,
                    magnitude::distance_from_modulus/1, magnitude::absolute_magnitude/2,
                    magnitude::magnitude_per_pixel/2, magnitude::count_rate/2,
                    magnitude::surface_brightness/2, magnitude::apparent_magnitude/2,
                    magnitude::magnitude_error_from_snr/1,
                    ozone::ozone_column_from_dobson/1, ozone::ozone_optical_depth/2,
                    ozone::ozone_extinction_magnitude/2,
                    platescale::plate_scale/1, platescale::angular_size/2,
                    platescale::size_from_angle/2, platescale::focal_plane_angle/2,
                    platescale::focal_plane_offset/2, platescale::diffraction_limit/2,
                    refraction::refraction_from_apparent/2, refraction::refraction_from_true/2,
                    refraction::differential_refraction/3, refraction::refraction_tan_series/3,
                    refraction::refraction_shell_from_apparent/3,
                    refraction::refraction_shell_from_true/3,
                    seeing::dawes_limit/1, seeing::seeing_fwhm_fried/2, seeing::seeing_fwhm_power/3,
                    snr::signal_to_noise/6, snr::exposure_time/6, snr::limiting_source_rate/6,
                    snr::signal_to_noise_ccd/8, snr::exposure_time_ccd/8,
                    snr::limiting_source_rate_ccd/8,
                )
            }
        }
    };
}
impl_table!(f64);
impl_table!(f32);
