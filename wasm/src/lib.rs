//! WebAssembly module for `ricemath-astro-obs`: a plain C ABI with numbered calls.
//!
//! The host writes the argument list (f64 values) into the module memory, calls one function by
//! its number and reads the result list. Nothing is imported. See `docs/wasm.md`.
mod measured;
pub mod settings_api;

use core::cell::RefCell;
use core::ffi::{CStr, c_char};

use ricemath_astro_obs::{
    Error, Float, airmass, chapman, extinction, fluxdensity, horizon, magnitude, ozone, platescale,
    refraction, seeing, snr,
};
use ricemath_astro_obs::{dust, spectrum};
use ricemath_astro_obs_capi::{RmAstroobsErrorDetail, fault_of};

pub use ricemath_astro_obs_capi::Fault as CoreFault;

/// Status of a call that the module rejects (wrong count, unknown or not yet added number).
pub const RM_ASTROOBS_WASM_BAD_CALL: i32 = 100;
/// The largest argument list, in values.
pub const MAX_VALUES: usize = 16_777_216;

/// Names of the functions. The index is the function number: the C export lines of the C library
/// first, then the functions that have no C export, in module order.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 67] = [
    c"airmass_plane_parallel", c"airmass_spherical", c"airmass_exponential",
    c"refraction_from_apparent", c"refraction_from_true", c"differential_refraction",
    c"refraction_tan_series", c"zenith_distance", c"parallactic_angle",
    c"hour_angle_at_zenith_distance", c"observed_magnitude", c"extra_atmospheric_magnitude",
    c"transmission", c"extinction_from_optical_depth", c"optical_depth_from_extinction",
    c"magnitude_from_flux_ratio", c"flux_ratio_from_magnitude", c"magnitude_sum",
    c"distance_modulus", c"distance_from_modulus", c"absolute_magnitude", c"magnitude_per_pixel",
    c"count_rate", c"ab_magnitude", c"flux_density_from_ab", c"st_magnitude",
    c"flux_density_from_st", c"flux_nu_from_lambda", c"flux_lambda_from_nu", c"plate_scale",
    c"angular_size", c"size_from_angle", c"focal_plane_angle", c"focal_plane_offset",
    c"diffraction_limit", c"signal_to_noise", c"exposure_time", c"limiting_source_rate",
    c"langley_fit",
    // Numbers 39 and up: no C export yet; the module calls the core function.
    c"optical_depth_power_law", c"angstrom_exponent", c"rayleigh_optical_depth",
    c"zenith_distance_rate", c"parallactic_angle_rate", c"magnitude_total",
    c"surface_brightness", c"apparent_magnitude", c"magnitude_error_from_snr",
    c"refraction_shell_from_apparent", c"refraction_shell_from_true", c"signal_to_noise_ccd",
    c"exposure_time_ccd", c"limiting_source_rate_ccd",
    // Numbers 53 to 55: the seeing and Dawes-limit functions (C exports of the same names).
    c"dawes_limit", c"seeing_fwhm_fried", c"seeing_fwhm_power",
    c"ozone_column_from_dobson", c"ozone_optical_depth", c"ozone_extinction_magnitude",
    c"ozone_cross_section_interpolated", c"ozone_optical_depth_from_table",
    // Numbers 61 to 66: the six interpolative air mass formulas.
    c"airmass_young_irvine", c"airmass_hardie", c"airmass_rozenberg",
    c"airmass_kasten_young", c"airmass_young", c"airmass_pickering",
];

/// Names of the dust and spectrum functions, numbers 67 to 82. They have text-valued fixture
/// columns, so they are listed apart from the replayed functions above.
#[rustfmt::skip]
pub const SPECTRAL_NAMES: [&CStr; 16] = [
    c"dust_extinction_ratio", c"dust_extinction_coefficient", c"dust_extinction_magnitude",
    c"flux_corrected_for_extinction", c"colour_excess_from_line_ratio", c"stellar_colour_excess",
    c"air_refractivity", c"air_wavelength_from_vacuum", c"vacuum_wavelength_from_air",
    c"velocity_from_redshift", c"redshift_from_velocity", c"velocity_from_wavelength",
    c"line_width_km_s", c"line_width_intrinsic", c"k_correction_power_law", c"log10_nu_l_nu",
];

/// The name of a function number: `FUNCTION_NAMES` first, then `SPECTRAL_NAMES`.
#[must_use]
pub fn name_of(i: usize) -> Option<&'static CStr> {
    FUNCTION_NAMES
        .get(i)
        .or_else(|| SPECTRAL_NAMES.get(i.checked_sub(FUNCTION_NAMES.len())?))
        .copied()
}

/// The curve of a number: 0 CCM 1989, 1 CCM with the O'Donnell 1994 optical part, 2 Calzetti 2000, 3 SMC bar (Gordon 2003).
fn curve_of(n: f64) -> Result<dust::DustCurve, Fault> {
    Ok(match n.to_bits() {
        b if b == 0.0f64.to_bits() => dust::CCM89.into(),
        b if b == 1.0f64.to_bits() => dust::CCM89_ODONNELL94.into(),
        b if b == 2.0f64.to_bits() => dust::CALZETTI00.into(),
        b if b == 3.0f64.to_bits() => dust::SMC_BAR_G03.into(),
        _ => return Err(Fault::BadCall("unknown curve number (0 to 3)")),
    })
}

/// The air set of a number: 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999.
fn set_of(n: f64) -> Result<&'static spectrum::AirIndexSet, Fault> {
    Ok(match n.to_bits() {
        b if b == 0.0f64.to_bits() => &spectrum::AIR_CIDDOR_1996,
        b if b == 1.0f64.to_bits() => &spectrum::AIR_PECK_REEDER,
        b if b == 2.0f64.to_bits() => &spectrum::AIR_EDLEN_1953,
        b if b == 3.0f64.to_bits() => &spectrum::AIR_IUGG_1999,
        _ => return Err(Fault::BadCall("unknown air set number (0 to 3)")),
    })
}

/// The velocity convention of a number: 0 radio, 1 optical, 2 relativistic.
fn convention_of(n: f64) -> Result<spectrum::VelocityConvention, Fault> {
    Ok(match n.to_bits() {
        b if b == 0.0f64.to_bits() => spectrum::VelocityConvention::Radio,
        b if b == 1.0f64.to_bits() => spectrum::VelocityConvention::Optical,
        b if b == 2.0f64.to_bits() => spectrum::VelocityConvention::Relativistic,
        _ => return Err(Fault::BadCall("unknown convention number (0 to 2)")),
    })
}

/// Calls an `f64` core function: the arguments and the result are rounded to the lane type.
fn wide<T: Lane, const N: usize>(
    args: &[f64],
    out: &mut Vec<f64>,
    names: &[&str],
    f: impl FnOnce([f64; N]) -> Result<f64, Error>,
) -> Result<(), Fault> {
    scalar::<T, N>(args, out, names, |a| {
        f(a.map(Float::to_f64)).map(T::from_f64)
    })
}

/// Calls a core function whose first argument is a selector number (curve, air set or convention).
fn selected<T: Lane, const N: usize, S>(
    args: &[f64],
    out: &mut Vec<f64>,
    names: &[&str],
    pick: impl FnOnce(f64) -> Result<S, Fault>,
    f: impl FnOnce(S, [f64; N]) -> Result<f64, Error>,
) -> Result<(), Fault> {
    let (first, rest) = args
        .split_first()
        .ok_or(Fault::BadCall("wrong argument count"))?;
    let chosen = pick(*first)?;
    wide::<T, N>(rest, out, names, |a| f(chosen, a))
}

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The module rejects the call; the text tells why.
    BadCall(&'static str),
    /// The core function returned an error.
    Core(CoreFault),
}

/// A float type of the calls: `f64`, or `f32` that rounds each argument.
pub trait Lane: Float {
    /// The argument as this type (rounded for `f32`).
    fn from_f64(x: f64) -> Self;
}

impl Lane for f64 {
    fn from_f64(x: f64) -> Self {
        x
    }
}

impl Lane for f32 {
    fn from_f64(x: f64) -> Self {
        round_to_f32(x)
    }
}

/// Rounds `x` to the nearest `f32` (ties to even) with integer arithmetic on the bits.
fn round_to_f32(x: f64) -> f32 {
    const MANTISSA: u64 = (1 << 52) - 1;
    let bits = x.to_bits();
    let negative = bits >> 63 == 1;
    let abs = bits & !(1 << 63);
    let exp = abs >> 52;
    let magnitude = if exp == 0x7ff {
        if abs & MANTISSA == 0 {
            f32::INFINITY
        } else {
            f32::NAN
        }
    } else if exp >= 1151 {
        f32::INFINITY
    } else if exp >= 897 {
        // Normal range: re-bias the exponent and drop 29 mantissa bits; a carry rolls over.
        let combined = abs - (896 << 52);
        f32::from_bits(
            u32::try_from(round_shift(combined, 29))
                .unwrap_or(0x7f80_0000)
                .min(0x7f80_0000),
        )
    } else if exp == 0 || exp < 872 {
        0.0
    } else {
        // Subnormal range: the unit is 2^-149.
        let significand = (1 << 52) | (abs & MANTISSA);
        f32::from_bits(u32::try_from(round_shift(significand, 926 - exp)).unwrap_or(0))
    };
    if negative { -magnitude } else { magnitude }
}

/// `value >> shift`, rounded to nearest with ties to even.
fn round_shift(value: u64, shift: u64) -> u64 {
    let quotient = value >> shift;
    let rest = value & ((1 << shift) - 1);
    let half = 1 << (shift - 1);
    if rest > half || (rest == half && quotient & 1 == 1) {
        quotient + 1
    } else {
        quotient
    }
}

/// Calls a core function on exactly `N` arguments; `names` are the argument names and `out`.
fn scalar<T: Lane, const N: usize>(
    args: &[f64],
    out: &mut Vec<f64>,
    names: &[&str],
    f: impl FnOnce([T; N]) -> Result<T, Error>,
) -> Result<(), Fault> {
    let a: [f64; N] = args
        .try_into()
        .map_err(|_| Fault::BadCall("wrong argument count"))?;
    let value = f(a.map(T::from_f64)).map_err(|e| Fault::Core(fault_of(&e, names)))?;
    out.push(value.to_f64());
    Ok(())
}

/// The fit of a line: the list is the length of the airmass list, the airmasses, the magnitudes.
fn langley<T: Lane>(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let bad = Fault::BadCall("wrong argument count");
    let (&len, rest) = args.split_first().ok_or(bad)?;
    // The length is a whole number in the f64 list; a fraction or a negative value is rejected.
    let mut n = 0_usize;
    let mut counter = 0.0_f64;
    while counter < len && n <= rest.len() {
        counter += 1.0;
        n += 1;
    }
    if counter.to_bits() != len.to_bits() || n > rest.len() {
        return Err(bad);
    }
    let (x, y) = rest.split_at(n);
    let x: Vec<T> = x.iter().copied().map(T::from_f64).collect();
    let y: Vec<T> = y.iter().copied().map(T::from_f64).collect();
    let names = [
        "airmass",
        "airmass_len",
        "magnitude",
        "magnitude_len",
        "out",
    ];
    let line = extinction::langley_fit(&x, &y).map_err(|e| Fault::Core(fault_of(&e, &names)))?;
    out.extend([line.slope.to_f64(), line.intercept.to_f64()]);
    Ok(())
}

/// Ozone tables are encoded as two lengths, both slices, then scalar arguments.
fn ozone_table<T: Lane>(args: &[f64], out: &mut Vec<f64>, depth: bool) -> Result<(), Fault> {
    let bad = Fault::BadCall("wrong argument count");
    let (&nx, rest) = args.split_first().ok_or(bad)?;
    let (&ny, rest) = rest.split_first().ok_or(bad)?;
    let length = |value: f64| -> Result<usize, Fault> {
        let mut n = 0_usize;
        let mut count = 0.0_f64;
        while count < value && n <= rest.len() {
            n += 1;
            count += 1.0;
        }
        if count.to_bits() != value.to_bits() || n > rest.len() {
            return Err(bad);
        }
        Ok(n)
    };
    let (nx, ny) = (length(nx)?, length(ny)?);
    let (x, rest) = rest.split_at_checked(nx).ok_or(bad)?;
    let (y, tail) = rest.split_at_checked(ny).ok_or(bad)?;
    let x: Vec<T> = x.iter().copied().map(T::from_f64).collect();
    let y: Vec<T> = y.iter().copied().map(T::from_f64).collect();
    let names = [
        "wavelengths",
        "wavelengths_len",
        "cross_sections",
        "cross_sections_len",
        "wavelength",
        "dobson",
        "out",
    ];
    let value = if depth {
        let &[w, d] = tail else {
            return Err(bad);
        };
        ozone::ozone_optical_depth_from_table(&x, &y, T::from_f64(w), T::from_f64(d))
    } else {
        let &[w] = tail else {
            return Err(bad);
        };
        ozone::ozone_cross_section_interpolated(&x, &y, T::from_f64(w))
    }
    .map_err(|e| Fault::Core(fault_of(&e, &names)))?;
    out.push(value.to_f64());
    Ok(())
}

/// Calls the function `function` on `args` and appends the result values to `out`.
///
/// The argument order is that of the core function; a result struct gives its fields in field
/// order; a slice argument is the rest of the list. A function number that a later part adds is
/// a `BadCall` until then.
///
/// # Errors
///
/// `Fault::BadCall` for a wrong count, an unknown number or a list above [`MAX_VALUES`];
/// `Fault::Core` for a core error.
#[rustfmt::skip]
pub fn call<T: Lane>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("the argument list is too long"));
    }
    match function {
        56 => scalar::<T, 1>(args, out, &["dobson", "out"], |[d]| ozone::ozone_column_from_dobson(d)),
        57 => scalar::<T, 2>(args, out, &["cross_section", "dobson", "out"], |[s, d]| ozone::ozone_optical_depth(s, d)),
        58 => scalar::<T, 2>(args, out, &["optical_depth", "airmass", "out"], |[t, a]| ozone::ozone_extinction_magnitude(t, a)),
        59 => ozone_table::<T>(args, out, false),
        60 => ozone_table::<T>(args, out, true),
        61 => scalar::<T, 1>(args, out, &["zenith", "out"], |[z]| airmass::airmass_young_irvine(z)),
        62 => scalar::<T, 1>(args, out, &["zenith", "out"], |[z]| airmass::airmass_hardie(z)),
        63 => scalar::<T, 1>(args, out, &["zenith", "out"], |[z]| airmass::airmass_rozenberg(z)),
        64 => scalar::<T, 1>(args, out, &["zenith", "out"], |[z]| airmass::airmass_kasten_young(z)),
        65 => scalar::<T, 1>(args, out, &["zenith", "out"], |[z]| airmass::airmass_young(z)),
        66 => scalar::<T, 1>(args, out, &["zenith", "out"], |[z]| airmass::airmass_pickering(z)),
        0 => scalar::<T, 1>(args, out, &["zenith", "out"], |[z]| airmass::airmass_plane_parallel(z)),
        1 => scalar::<T, 2>(args, out, &["zenith", "radius_ratio", "out"], |[z, r]| airmass::airmass_spherical(z, r)),
        2 => scalar::<T, 2>(args, out, &["zenith", "radius_ratio", "out"], |[z, r]| chapman::airmass_exponential(z, r)),
        7 => scalar::<T, 3>(args, out, &["hour_angle", "declination", "latitude", "out"], |[h, d, l]| horizon::zenith_distance(h, d, l)),
        8 => scalar::<T, 3>(args, out, &["hour_angle", "declination", "latitude", "out"], |[h, d, l]| horizon::parallactic_angle(h, d, l)),
        9 => scalar::<T, 3>(args, out, &["zenith", "declination", "latitude", "out"], |[z, d, l]| horizon::hour_angle_at_zenith_distance(z, d, l)),
        10 => scalar::<T, 3>(args, out, &["magnitude", "coefficient", "airmass", "out"], |[m, c, a]| extinction::observed_magnitude(m, c, a)),
        11 => scalar::<T, 3>(args, out, &["magnitude", "coefficient", "airmass", "out"], |[m, c, a]| extinction::extra_atmospheric_magnitude(m, c, a)),
        12 => scalar::<T, 2>(args, out, &["optical_depth", "airmass", "out"], |[t, a]| extinction::transmission(t, a)),
        13 => scalar::<T, 1>(args, out, &["optical_depth", "out"], |[t]| extinction::extinction_from_optical_depth(t)),
        14 => scalar::<T, 1>(args, out, &["coefficient", "out"], |[c]| extinction::optical_depth_from_extinction(c)),
        23 => scalar::<T, 1>(args, out, &["flux_density", "out"], |[f]| fluxdensity::ab_magnitude(f)),
        24 => scalar::<T, 1>(args, out, &["magnitude", "out"], |[m]| fluxdensity::flux_density_from_ab(m)),
        25 => scalar::<T, 1>(args, out, &["flux_density", "out"], |[f]| fluxdensity::st_magnitude(f)),
        26 => scalar::<T, 1>(args, out, &["magnitude", "out"], |[m]| fluxdensity::flux_density_from_st(m)),
        27 => scalar::<T, 2>(args, out, &["flux_density", "wavelength", "out"], |[f, w]| fluxdensity::flux_nu_from_lambda(f, w)),
        28 => scalar::<T, 2>(args, out, &["flux_density", "wavelength", "out"], |[f, w]| fluxdensity::flux_lambda_from_nu(f, w)),
        38 => langley::<T>(args, out),
        39 => scalar::<T, 4>(args, out, &["tau_ref", "wavelength", "wavelength_ref", "exponent", "out"], |[t, w, r, e]| extinction::optical_depth_power_law(t, w, r, e)),
        40 => scalar::<T, 4>(args, out, &["tau_1", "wavelength_1", "tau_2", "wavelength_2", "out"], |[t1, w1, t2, w2]| extinction::angstrom_exponent(t1, w1, t2, w2)),
        41 => scalar::<T, 5>(args, out, &["tau_ref", "wavelength", "wavelength_ref", "pressure", "pressure_ref", "out"], |[t, w, r, p, q]| extinction::rayleigh_optical_depth(t, w, r, p, q)),
        42 => scalar::<T, 3>(args, out, &["hour_angle", "declination", "latitude", "out"], |[h, d, l]| horizon::zenith_distance_rate(h, d, l)),
        43 => scalar::<T, 3>(args, out, &["hour_angle", "declination", "latitude", "out"], |[h, d, l]| horizon::parallactic_angle_rate(h, d, l)),
        15 => scalar::<T, 1>(args, out, &["ratio", "out"], |[ratio]| magnitude::magnitude_from_flux_ratio(ratio)),
        16 => scalar::<T, 1>(args, out, &["magnitude_difference", "out"], |[magnitude_difference]| magnitude::flux_ratio_from_magnitude(magnitude_difference)),
        17 => scalar::<T, 2>(args, out, &["magnitude_1", "magnitude_2", "out"], |[magnitude_1, magnitude_2]| magnitude::magnitude_sum(magnitude_1, magnitude_2)),
        18 => scalar::<T, 1>(args, out, &["distance_pc", "out"], |[distance_pc]| magnitude::distance_modulus(distance_pc)),
        19 => scalar::<T, 1>(args, out, &["modulus", "out"], |[modulus]| magnitude::distance_from_modulus(modulus)),
        20 => scalar::<T, 2>(args, out, &["magnitude", "distance_pc", "out"], |[magnitude, distance_pc]| magnitude::absolute_magnitude(magnitude, distance_pc)),
        21 => scalar::<T, 2>(args, out, &["surface_brightness", "pixel_area", "out"], |[surface_brightness, pixel_area]| magnitude::magnitude_per_pixel(surface_brightness, pixel_area)),
        22 => scalar::<T, 2>(args, out, &["magnitude", "zero_point", "out"], |[magnitude, zero_point]| magnitude::count_rate(magnitude, zero_point)),
        44 => {
            let magnitudes: Vec<T> = args.iter().copied().map(T::from_f64).collect();
            let value = magnitude::magnitude_total(&magnitudes)
                .map_err(|e| Fault::Core(fault_of(&e, &["magnitudes", "out"])))?;
            out.push(value.to_f64());
            Ok(())
        },
        45 => scalar::<T, 2>(args, out, &["magnitude", "pixel_area", "out"], |[magnitude, pixel_area]| magnitude::surface_brightness(magnitude, pixel_area)),
        46 => scalar::<T, 2>(args, out, &["absolute", "distance_pc", "out"], |[absolute, distance_pc]| magnitude::apparent_magnitude(absolute, distance_pc)),
        47 => scalar::<T, 1>(args, out, &["snr", "out"], |[snr]| magnitude::magnitude_error_from_snr(snr)),
        29 => scalar::<T, 1>(args, out, &["focal_length", "out"], |[focal_length]| platescale::plate_scale(focal_length)),
        30 => scalar::<T, 2>(args, out, &["size", "focal_length", "out"], |[size, focal_length]| platescale::angular_size(size, focal_length)),
        31 => scalar::<T, 2>(args, out, &["angle", "focal_length", "out"], |[angle, focal_length]| platescale::size_from_angle(angle, focal_length)),
        32 => scalar::<T, 2>(args, out, &["offset", "focal_length", "out"], |[offset, focal_length]| platescale::focal_plane_angle(offset, focal_length)),
        33 => scalar::<T, 2>(args, out, &["angle", "focal_length", "out"], |[angle, focal_length]| platescale::focal_plane_offset(angle, focal_length)),
        34 => scalar::<T, 2>(args, out, &["wavelength", "aperture", "out"], |[wavelength, aperture]| platescale::diffraction_limit(wavelength, aperture)),
        3 => scalar::<T, 2>(args, out, &["apparent_zenith", "index", "out"], |[apparent_zenith, index]| refraction::refraction_from_apparent(apparent_zenith, index)),
        4 => scalar::<T, 2>(args, out, &["true_zenith", "index", "out"], |[true_zenith, index]| refraction::refraction_from_true(true_zenith, index)),
        5 => scalar::<T, 3>(args, out, &["true_zenith", "index_1", "index_2", "out"], |[true_zenith, index_1, index_2]| refraction::differential_refraction(true_zenith, index_1, index_2)),
        6 => scalar::<T, 3>(args, out, &["apparent_zenith", "a", "b", "out"], |[apparent_zenith, a, b]| refraction::refraction_tan_series(apparent_zenith, a, b)),
        48 => scalar::<T, 3>(args, out, &["apparent_zenith", "index", "radius_ratio", "out"], |[apparent_zenith, index, radius_ratio]| refraction::refraction_shell_from_apparent(apparent_zenith, index, radius_ratio)),
        49 => scalar::<T, 3>(args, out, &["true_zenith", "index", "radius_ratio", "out"], |[true_zenith, index, radius_ratio]| refraction::refraction_shell_from_true(true_zenith, index, radius_ratio)),
        35 => scalar::<T, 6>(args, out, &["source_rate", "sky_rate", "dark_rate", "read_noise", "pixels", "exposure", "out"], |[source_rate, sky_rate, dark_rate, read_noise, pixels, exposure]| snr::signal_to_noise(source_rate, sky_rate, dark_rate, read_noise, pixels, exposure)),
        36 => scalar::<T, 6>(args, out, &["snr", "source_rate", "sky_rate", "dark_rate", "read_noise", "pixels", "out"], |[snr, source_rate, sky_rate, dark_rate, read_noise, pixels]| snr::exposure_time(snr, source_rate, sky_rate, dark_rate, read_noise, pixels)),
        37 => scalar::<T, 6>(args, out, &["snr", "exposure", "sky_rate", "dark_rate", "read_noise", "pixels", "out"], |[snr, exposure, sky_rate, dark_rate, read_noise, pixels]| snr::limiting_source_rate(snr, exposure, sky_rate, dark_rate, read_noise, pixels)),
        50 => scalar::<T, 8>(args, out, &["source_rate", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels", "exposure", "out"], |[source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure]| snr::signal_to_noise_ccd(source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure)),
        51 => scalar::<T, 8>(args, out, &["snr", "source_rate", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels", "out"], |[snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels]| snr::exposure_time_ccd(snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels)),
        52 => scalar::<T, 8>(args, out, &["snr", "exposure", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels", "out"], |[snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels]| snr::limiting_source_rate_ccd(snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels)),
        53 => scalar::<T, 1>(args, out, &["aperture", "out"], |[aperture]| seeing::dawes_limit(aperture)),
        54 => scalar::<T, 2>(args, out, &["wavelength", "r0", "out"], |[wavelength, r0]| seeing::seeing_fwhm_fried(wavelength, r0)),
        55 => scalar::<T, 3>(args, out, &["fwhm_ref", "wavelength", "reference_wavelength", "out"], |[fwhm_ref, wavelength, reference_wavelength]| seeing::seeing_fwhm_power(fwhm_ref, wavelength, reference_wavelength)),
        67..=82 => call_dust_spectrum::<T>(function, args, out),
        _ => Err(Fault::BadCall("unknown or not yet added function number")),
    }
}

/// Numbers 67 to 82: the dust and spectrum functions.
#[rustfmt::skip]
fn call_dust_spectrum<T: Lane>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        67 => selected::<T, 2, _>(args, out, &["wavelength_um", "r_v", "out"], curve_of, |c, [w, r]| dust::dust_extinction_ratio(&c, w, r)),
        68 => selected::<T, 2, _>(args, out, &["wavelength_um", "r_v", "out"], curve_of, |c, [w, r]| dust::dust_extinction_coefficient(&c, w, r)),
        69 => selected::<T, 3, _>(args, out, &["wavelength_um", "r_v", "colour_excess", "out"], curve_of, |c, [w, r, e]| dust::dust_extinction_magnitude(&c, w, r, e)),
        70 => wide::<T, 2>(args, out, &["flux", "extinction_magnitude", "out"], |[f, a]| dust::flux_corrected_for_extinction(f, a)),
        71 => wide::<T, 4>(args, out, &["observed_ratio", "intrinsic_ratio", "k_numerator", "k_denominator", "out"], |[o, i, n, d]| dust::colour_excess_from_line_ratio(o, i, n, d)),
        72 => wide::<T, 2>(args, out, &["nebular_colour_excess", "stellar_to_nebular", "out"], |[e, f]| dust::stellar_colour_excess(e, f)),
        73 => selected::<T, 1, _>(args, out, &["vacuum_wavelength", "out"], set_of, |s, [w]| spectrum::air_refractivity(s, w)),
        74 => selected::<T, 1, _>(args, out, &["vacuum_wavelength", "out"], set_of, |s, [w]| spectrum::air_wavelength_from_vacuum(s, w)),
        75 => selected::<T, 1, _>(args, out, &["air_wavelength", "out"], set_of, |s, [w]| spectrum::vacuum_wavelength_from_air(s, w)),
        76 => selected::<T, 1, _>(args, out, &["redshift", "out"], convention_of, |c, [z]| spectrum::velocity_from_redshift(c, z)),
        77 => selected::<T, 1, _>(args, out, &["velocity_km_s", "out"], convention_of, |c, [v]| spectrum::redshift_from_velocity(c, v)),
        78 => selected::<T, 2, _>(args, out, &["wavelength", "rest_wavelength", "out"], convention_of, |c, [w, r]| spectrum::velocity_from_wavelength(c, w, r)),
        79 => wide::<T, 2>(args, out, &["width", "wavelength", "out"], |[w, l]| spectrum::line_width_km_s(w, l)),
        80 => wide::<T, 2>(args, out, &["observed_width", "instrumental_width", "out"], |[o, i]| spectrum::line_width_intrinsic(o, i)),
        81 => wide::<T, 2>(args, out, &["redshift", "spectral_index", "out"], |[z, a]| spectrum::k_correction_power_law(z, a)),
        82 => wide::<T, 3>(args, out, &["flux_density_jy", "wavelength", "luminosity_distance_pc", "out"], |[f, w, d]| spectrum::log10_nu_l_nu(f, w, d)),
        _ => Err(Fault::BadCall("unknown or not yet added function number")),
    }
}

/// The module state: the argument list, the result list and the detail of the last call.
struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmAstroobsErrorDetail,
}

fn blank(code: i32) -> RmAstroobsErrorDetail {
    RmAstroobsErrorDetail {
        code,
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

std::thread_local! {
    static STATE: RefCell<State> = const {
        RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: RmAstroobsErrorDetail {
            code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0,
            found_value: 0.0, field: [0; 32], reason: [0; 128],
        } })
    };
}

/// An address in the module memory as the `u32` that the host uses.
fn address<P>(p: *const P) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

fn run<T: Lane>(function: u32) -> i32 {
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let state = &mut *guard;
        state.result.clear();
        state.detail = blank(0);
        match call::<T>(function, &state.args, &mut state.result) {
            Ok(()) => 0,
            Err(fault) => {
                state.result.clear();
                if let Fault::Core(f) = fault {
                    state.detail = f.detail();
                } else if let Fault::BadCall(why) = fault {
                    state.detail = blank(RM_ASTROOBS_WASM_BAD_CALL);
                    for (d, b) in state.detail.reason.iter_mut().zip(why.bytes().take(127)) {
                        *d = c_char::from_ne_bytes([b]);
                    }
                }
                state.detail.code
            }
        }
    })
}

/// Sets the length of the argument list (zero values) and returns its address; 0 if too long.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_args(count: u32) -> u32 {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        state.args.clear();
        state.result.clear();
        match usize::try_from(count) {
            Ok(n) if n <= MAX_VALUES => {
                state.args.resize(n, 0.0);
                address(state.args.as_ptr())
            }
            _ => 0,
        }
    })
}

/// Measured call in f64: the argument list is the values, then the standard deviations. The
/// result list is described in `measured.rs`. Returns 0, a C status code or 100. When the
/// standard deviation is unavailable the status is 0 and the reason is in the detail record.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_call_u(function: u32) -> i32 {
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let state = &mut *guard;
        state.result.clear();
        state.detail = blank(0);
        match measured::call_u(function, &state.args, &mut state.result) {
            Ok(reason) => {
                if let Some(text) = reason {
                    for (d, b) in state.detail.reason.iter_mut().zip(text.bytes().take(127)) {
                        *d = c_char::from_ne_bytes([b]);
                    }
                }
                0
            }
            Err(fault) => {
                state.result.clear();
                if let Fault::Core(f) = fault {
                    state.detail = f.detail();
                } else if let Fault::BadCall(why) = fault {
                    state.detail = blank(RM_ASTROOBS_WASM_BAD_CALL);
                    for (d, b) in state.detail.reason.iter_mut().zip(why.bytes().take(127)) {
                        *d = c_char::from_ne_bytes([b]);
                    }
                }
                state.detail.code
            }
        }
    })
}

/// Calls the `_with` form of a function with the record of a settings handle. The argument list
/// is the one of the plain function without the arguments that the record gives. Returns 0, a C
/// status code or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_call_with(handle: u32, function: u32) -> i32 {
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let state = &mut *guard;
        state.result.clear();
        state.detail = blank(0);
        match settings_api::call_with(handle, function, &state.args, &mut state.result) {
            Ok(()) => 0,
            Err(fault) => {
                state.result.clear();
                if let Fault::Core(f) = fault {
                    state.detail = f.detail();
                } else if let Fault::BadCall(why) = fault {
                    state.detail = blank(RM_ASTROOBS_WASM_BAD_CALL);
                    for (d, b) in state.detail.reason.iter_mut().zip(why.bytes().take(127)) {
                        *d = c_char::from_ne_bytes([b]);
                    }
                }
                state.detail.code
            }
        }
    })
}

/// Calls the function in f64; returns 0, a C status code or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}

/// Calls the function in f32: each argument is rounded to f32, the result is widened to f64.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}

/// Address of the result list (f64 values).
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_result_ptr() -> u32 {
    STATE.with(|cell| address(cell.borrow().result.as_ptr()))
}

/// Number of result values.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_result_len() -> u32 {
    STATE.with(|cell| u32::try_from(cell.borrow().result.len()).unwrap_or(0))
}

/// Address of the detail record of the last call (the C library layout, wasm32).
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_error_ptr() -> u32 {
    STATE.with(|cell| address(&raw const cell.borrow().detail))
}

/// Number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len() + SPECTRAL_NAMES.len()).unwrap_or(0)
}

/// Address of the name (0 at the end) of a function; 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(name_of)
        .map_or(0, |name| address(name.as_ptr()))
}

/// Address of the name (0 at the end) of the kind of a status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_status_name(status: i32) -> u32 {
    if status == RM_ASTROOBS_WASM_BAD_CALL {
        address(c"bad_call".as_ptr())
    } else {
        address(ricemath_astro_obs_capi::rm_astroobs_error_kind_name(status))
    }
}

/// Address of the version text (0 at the end).
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_version() -> u32 {
    address(concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr())
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use ricemath_astro_obs_capi as c;

    /// Every `f32` widened to `f64` rounds back to itself, and the midpoint ties go to even.
    #[test]
    fn round_to_f32_is_exact_on_f32_values() {
        for step in 0..=0x1_0000_u32 {
            let bits = step.wrapping_mul(0x7fff);
            let v = f32::from_bits(bits);
            if v.is_nan() {
                assert!(round_to_f32(f64::from(v)).is_nan());
            } else {
                assert_eq!(round_to_f32(f64::from(v)).to_bits(), bits);
            }
        }
        let one = f64::from(1.0_f32);
        let ulp = f64::from(f32::EPSILON);
        assert_eq!(round_to_f32(one + ulp / 2.0).to_bits(), 1.0_f32.to_bits());
        assert_eq!(round_to_f32(one + ulp / 2.0 + ulp / 4.0), 1.0_f32 + f32::EPSILON);
        assert_eq!(round_to_f32(f64::MAX), f32::INFINITY);
        assert_eq!(round_to_f32(1e-60), 0.0);
    }

    /// Both types: one valid call gives the bits of the core function called directly.
    macro_rules! bits {
        ($n:expr, $core:path, $($a:literal),+) => {{
            let mut out = Vec::new();
            call::<f64>($n, &[$($a),+], &mut out).unwrap();
            let want: f64 = $core($($a),+).unwrap();
            assert_eq!((out.len(), out[0].to_bits()), (1, want.to_bits()));
            let mut out = Vec::new();
            call::<f32>($n, &[$($a),+], &mut out).unwrap();
            let want: f32 = $core($($a),+).unwrap();
            assert_eq!(out[0].to_bits(), f64::from(want).to_bits());
        }};
    }

    // Given valid arguments, when dispatched in either lane, then the core bits match.
    #[test]
    fn magnitude_gives_core_bits() {
        use ricemath_astro_obs::magnitude as m;
        bits!(15, m::magnitude_from_flux_ratio, 2.3);
        bits!(16, m::flux_ratio_from_magnitude, 1.7);
        bits!(17, m::magnitude_sum, 12.3, 13.7);
        bits!(18, m::distance_modulus, 123.4);
        bits!(19, m::distance_from_modulus, 5.7);
        bits!(20, m::absolute_magnitude, 12.3, 123.4);
        bits!(21, m::magnitude_per_pixel, 21.3, 2.7);
        bits!(22, m::count_rate, 20.3, 25.7);
    }

    #[test]
    fn magnitude_extensions_give_core_bits() {
        use ricemath_astro_obs::magnitude as m;
        bits!(45, m::surface_brightness, 20.3, 2.7);
        bits!(46, m::apparent_magnitude, 5.3, 123.4);
        bits!(47, m::magnitude_error_from_snr, 12.3);
        for args in [&[12.3, 13.7, 15.1][..], &[-300.0][..], &[-300.0, -290.0][..]] {
            let mut out = Vec::new();
            call::<f64>(44, args, &mut out).unwrap();
            assert_eq!(out.len(), 1);
            assert_eq!(out[0].to_bits(), m::magnitude_total(args).unwrap().to_bits());
            let rounded: Vec<f32> = args.iter().copied().map(round_to_f32).collect();
            out.clear();
            call::<f32>(44, args, &mut out).unwrap();
            assert_eq!(out.len(), 1);
            assert_eq!(out[0].to_bits(), f64::from(m::magnitude_total(&rounded).unwrap()).to_bits());
        }
    }

    #[test]
    fn platescale_gives_core_bits() {
        use ricemath_astro_obs::platescale as p;
        bits!(29, p::plate_scale, 1234.5);
        bits!(30, p::angular_size, 2.3, 1234.5);
        bits!(31, p::size_from_angle, 0.3, 1234.5);
        bits!(32, p::focal_plane_angle, -2.3, 1234.5);
        bits!(33, p::focal_plane_offset, -0.3, 1234.5);
        bits!(34, p::diffraction_limit, 0.00055, 123.4);
    }

    #[test]
    fn refraction_gives_core_bits() {
        use ricemath_astro_obs::refraction as r;
        bits!(3, r::refraction_from_apparent, 0.7, 1.000_293);
        bits!(4, r::refraction_from_true, 0.7, 1.000_293);
        bits!(5, r::differential_refraction, 0.7, 1.000_293, 1.00031);
        bits!(6, r::refraction_tan_series, 0.7, 0.0003, 0.000_001);
        bits!(48, r::refraction_shell_from_apparent, 0.7, 1.000_293, 800.0);
        bits!(49, r::refraction_shell_from_true, 0.7, 1.000_293, 800.0);
    }

    #[test]
    fn snr_gives_core_bits() {
        use ricemath_astro_obs::snr as s;
        bits!(35, s::signal_to_noise, 123.4, 5.6, 0.7, 3.8, 9.1, 60.2);
        bits!(36, s::exposure_time, 12.3, 123.4, 5.6, 0.7, 3.8, 9.1);
        bits!(37, s::limiting_source_rate, 12.3, 60.2, 5.6, 0.7, 3.8, 9.1);
        bits!(50, s::signal_to_noise_ccd, 123.4, 5.6, 0.7, 3.8, 0.9, 9.1, 100.3, 60.2);
        bits!(51, s::exposure_time_ccd, 12.3, 123.4, 5.6, 0.7, 3.8, 0.9, 9.1, 100.3);
        bits!(52, s::limiting_source_rate_ccd, 12.3, 60.2, 5.6, 0.7, 3.8, 0.9, 9.1, 100.3);
    }

    // Given invalid inputs, when run, then both lanes expose the C status and input field.
    #[test]
    fn new_modules_report_core_errors() {
        for (function, args, position, field) in [
            (15, vec![-1.0], 1, "ratio"),
            (30, vec![2.0, -1.0], 2, "focal_length"),
            (3, vec![0.5, 0.5], 2, "index"),
            (35, vec![1.0, -1.0, 0.0, 0.0, 1.0, 1.0], 2, "sky_rate"),
            (44, vec![], 1, "magnitudes"),
            (44, vec![1.0, f64::NAN], 1, "magnitudes"),
        ] {
            for run in [run::<f64>, run::<f32>] {
                STATE.with(|cell| cell.borrow_mut().args = args.clone());
                let code = c::RM_ASTROOBS_INVALID_INPUT | (position << 8);
                assert_eq!(run(function), code);
                STATE.with(|cell| {
                    let state = cell.borrow();
                    assert_eq!(state.result.len(), 0);
                    assert_eq!(state.detail.code, code);
                    let actual: Vec<u8> = state.detail.field.iter().map(|b| b.to_ne_bytes()[0]).take_while(|b| *b != 0).collect();
                    assert_eq!(actual, field.as_bytes());
                });
            }
        }
    }

    // Given a preceding result, when a bad call runs, then status 100 clears that result.
    #[test]
    fn new_calls_reject_wrong_counts_and_unknown_numbers() {
        for run in [run::<f64>, run::<f32>] {
            for function in [3, 4, 5, 6, 15, 16, 17, 18, 19, 20, 21, 22, 29, 30, 31, 32, 33, 34, 35, 36, 37, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, u32::MAX] {
                STATE.with(|cell| {
                    let mut state = cell.borrow_mut();
                    state.args = vec![0.0];
                });
                assert_eq!(run(0), 0);
                assert_eq!(rm_astroobs_wasm_result_len(), 1);
                for count in [0, 9] {
                    STATE.with(|cell| cell.borrow_mut().args = vec![0.0; count]);
                    assert_eq!(run(function), RM_ASTROOBS_WASM_BAD_CALL);
                    assert_eq!(rm_astroobs_wasm_result_len(), 0);
                }
            }
        }
    }

    #[test]
    fn airmass_and_chapman_give_core_bits() {
        bits!(0, airmass::airmass_plane_parallel, 0.5);
        bits!(1, airmass::airmass_spherical, 0.5, 800.0);
        bits!(2, chapman::airmass_exponential, 0.5, 800.0);
        bits!(61, airmass::airmass_young_irvine, 0.5);
        bits!(62, airmass::airmass_hardie, 0.5);
        bits!(63, airmass::airmass_rozenberg, 0.5);
        bits!(64, airmass::airmass_kasten_young, 0.5);
        bits!(65, airmass::airmass_young, 0.5);
        bits!(66, airmass::airmass_pickering, 0.5);
    }

    #[test]
    fn extinction_gives_core_bits() {
        bits!(10, extinction::observed_magnitude, 12.5, 0.3, 2.0);
        bits!(11, extinction::extra_atmospheric_magnitude, 12.5, 0.3, 2.0);
        bits!(12, extinction::transmission, 0.2, 2.0);
        bits!(13, extinction::extinction_from_optical_depth, 0.2);
        bits!(14, extinction::optical_depth_from_extinction, 0.3);
        bits!(39, extinction::optical_depth_power_law, 0.2, 400.0, 550.0, 1.3);
        bits!(40, extinction::angstrom_exponent, 0.3, 400.0, 0.2, 550.0);
        bits!(41, extinction::rayleigh_optical_depth, 0.1, 400.0, 550.0, 900.0, 1013.0);
    }

    #[test]
    fn fluxdensity_gives_core_bits() {
        bits!(23, fluxdensity::ab_magnitude, 3631.0);
        bits!(24, fluxdensity::flux_density_from_ab, 20.0);
        bits!(25, fluxdensity::st_magnitude, 3.6e-9);
        bits!(26, fluxdensity::flux_density_from_st, 20.0);
        bits!(27, fluxdensity::flux_nu_from_lambda, 3.6e-9, 5500.0);
        bits!(28, fluxdensity::flux_lambda_from_nu, 3631.0, 5500.0);
    }

    #[test]
    fn horizon_gives_core_bits() {
        bits!(7, horizon::zenith_distance, 0.4, 0.2, 0.5);
        bits!(8, horizon::parallactic_angle, 0.4, 0.2, 0.5);
        bits!(9, horizon::hour_angle_at_zenith_distance, 1.0, 0.2, 0.5);
        bits!(42, horizon::zenith_distance_rate, 0.4, 0.2, 0.5);
        bits!(43, horizon::parallactic_angle_rate, 0.4, 0.2, 0.5);
    }

    #[test]
    fn langley_gives_slope_then_intercept() {
        let mut out = Vec::new();
        call::<f64>(38, &[3.0, 1.0, 1.5, 2.0, 10.3, 10.45, 10.6], &mut out).unwrap();
        let want = extinction::langley_fit::<f64>(&[1.0, 1.5, 2.0], &[10.3, 10.45, 10.6]).unwrap();
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].to_bits(), want.slope.to_bits());
        assert_eq!(out[1].to_bits(), want.intercept.to_bits());
        assert!(matches!(call::<f64>(38, &[4.0, 1.0], &mut out), Err(Fault::BadCall(_))));
        assert!(matches!(call::<f64>(38, &[0.5, 1.0], &mut out), Err(Fault::BadCall(_))));
    }

    /// The detail of the failing call: the module code equals the C code; returns the field.
    fn fault_field(function: u32, args: &[f64], c_code: i32) -> Vec<u8> {
        assert_ne!(c_code, 0, "function {function}");
        let mut out = Vec::new();
        let Err(Fault::Core(f)) = call::<f64>(function, args, &mut out) else { panic!("expected a core error") };
        assert_eq!((f.detail().code, out.len()), (c_code, 0));
        f.detail().field.iter().map(|b| b.to_ne_bytes()[0]).take_while(|b| *b != 0).collect()
    }

    #[test]
    fn core_errors_give_the_c_code_and_field() {
        let (mut o, null) = (0.0, core::ptr::null_mut());
        // SAFETY: `o` is a valid local for one write; `detail` is null, which is allowed.
        let code = unsafe { c::rm_astroobs_airmass_spherical(0.5, -1.0, &raw mut o, null) };
        assert_eq!(code & 255, c::RM_ASTROOBS_INVALID_INPUT);
        assert_eq!(fault_field(1, &[0.5, -1.0], code), b"radius_ratio");
        // SAFETY: as above.
        let code = unsafe { c::rm_astroobs_transmission(-1.0, 2.0, &raw mut o, null) };
        assert_eq!(fault_field(12, &[-1.0, 2.0], code), b"optical_depth");
        // SAFETY: as above.
        let code = unsafe { c::rm_astroobs_ab_magnitude(-1.0, &raw mut o, null) };
        assert_eq!(fault_field(23, &[-1.0], code), b"flux_density");
        // SAFETY: as above.
        let code = unsafe { c::rm_astroobs_zenith_distance(0.4, 3.0, 0.5, &raw mut o, null) };
        assert_eq!(fault_field(7, &[0.4, 3.0, 0.5], code), b"declination");
    }

    #[test]
    fn wrong_count_gives_100_and_an_empty_result() {
        rm_astroobs_wasm_args(5);
        assert_eq!(rm_astroobs_wasm_call(0), RM_ASTROOBS_WASM_BAD_CALL);
        assert_eq!(rm_astroobs_wasm_result_len(), 0);
        assert_eq!(rm_astroobs_wasm_call_f32(9999), RM_ASTROOBS_WASM_BAD_CALL);
        assert_eq!(rm_astroobs_wasm_call(3), RM_ASTROOBS_WASM_BAD_CALL);
        rm_astroobs_wasm_args(1);
        assert_eq!(rm_astroobs_wasm_call(0), 0);
        assert_eq!(rm_astroobs_wasm_result_len(), 1);
        let long = vec![0.0; MAX_VALUES + 1];
        assert!(matches!(call::<f64>(0, &long, &mut Vec::new()), Err(Fault::BadCall(_))));
    }

    #[test]
    fn function_names_count_matches_the_c_exports() {
        let source = include_str!("../../capi/src/lib.rs");
        let exported: Vec<&str> = source.lines()
            .filter(|l| ["scalar! {", "fit! {", "array! {", "table! {"].iter().any(|p| l.starts_with(p)))
            .filter_map(|l| l.split("rm_astroobs_").nth(1))
            .filter_map(|n| n.split(',').next())
            .collect();
        let names: Vec<&str> = FUNCTION_NAMES.iter().map(|n| n.to_str().unwrap()).collect();
        assert_eq!(exported.len(), names.len());
        for name in exported { assert!(names.contains(&name), "missing {name}"); }
    }
}
