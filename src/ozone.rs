//! Ozone optical depth from a caller cross section, the ozone column in Dobson units, and the
//! extinction in magnitudes for an airmass.
//!
//! Row: `ASTROOBS-OZONE-RS`. Spec: `spec/ozone.yaml`. Reference values:
//! `tests/data/ozone.tsv` and `tests/data/ozone_f32.tsv`, made by `tools/oracle/gen_ozone.py`.
//!
//! The crate holds no cross-section data. The caller gives the absorption cross section of ozone
//! in **cm^2 per molecule** (one value, or a table of wavelength and cross section with any one
//! wavelength unit; the wavelength of the query is in the same unit). The column is in Dobson
//! units (DU) and the result is dimensionless.
//!
//! Derivations (no source text was read; no fitted constant is used):
//!
//! 1. One Dobson unit is a layer of pure gas 0.01 mm thick at 273.15 K and 101325 Pa. The number
//!    density of an ideal gas there is `n0 = p0 / (k T0)`. With the exact SI value
//!    `k = 1.380649e-23 J/K` this is `n0 = 2.686780...e25 m^-3`, so
//!    `1 DU = n0 * 1e-5 m = 101325e22 / (1380649 * 27315) cm^-2`, which is about `2.6868e16`
//!    molecules per cm^2. The constants are exact integers and the unit is built from them.
//! 2. Bouguer's law for an absorber: the vertical optical depth is the integral of
//!    `sigma n dz` along the vertical, which is `tau = sigma N` for a cross section `sigma` that
//!    does not change with height and the column `N`.
//! 3. The extinction of a source seen through the airmass `X` is `m - m0 = 2.5 log10(e) tau X`
//!    (the transmission is `exp(-tau X)`, and `-2.5 log10` of it is the shift in magnitudes).
//! 4. Linear interpolation of the table: for `x0 <= x <= x1`,
//!    `sigma = s0 + (s1 - s0) (x - x0) / (x1 - x0)`. The function does not extrapolate.
//!
//! Tolerance of the reference values: `k = 16` times `eps` times the value.

use crate::error::{Error, check_closed, check_finite, invalid, value};
use crate::float::Float;

/// Molecules per cm^2 in one Dobson unit: `101325e22 / (1380649 * 27315)`.
fn dobson_unit<T: Float>() -> T {
    let ten = T::from(10);
    let mut scale = T::ONE;
    for _ in 0..22 {
        scale = scale * ten;
    }
    let pressure = T::from(20265) * T::from(5);
    let boltzmann = T::from(138) * T::from(10_000) + T::from(649);
    pressure / (boltzmann * T::from(27_315)) * scale
}

/// Checks a value that is finite and at least 0.
fn check_nonneg<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_closed(name, v, T::ZERO, T::MAX, "must be finite and at least 0")
}

/// Changes an ozone column in Dobson units into molecules for each square centimetre.
///
/// An ozone column counts molecules above a unit of area.
///
/// The ozone column in molecules per cm^2 from a column in Dobson units.
///
/// `column = dobson * 101325e22 / (1380649 * 27315)`; see the module doc for the derivation of
/// one Dobson unit.
///
/// # Usage
///
/// Call `ozone_column_from_dobson(300.0)` for a typical total column. `dobson` is finite and at
/// least 0 (Dobson units). The result is in molecules per cm^2; 0 gives 0.
///
/// # Precision and provenance
///
/// All steps run in `T`; the constants are exact integers of the SI definitions. No source text
/// was read; the derivation is in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"dobson"` when `dobson` is not finite or is below 0;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::ozone::ozone_column_from_dobson;
/// assert_eq!(ozone_column_from_dobson(0.0_f64).unwrap(), 0.0);
/// let n = ozone_column_from_dobson(1.0_f64).unwrap();
/// assert!((n / 2.6867811e16 - 1.0).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// [`ozone_optical_depth`] combines this unit conversion with a
/// cross section. Use
/// [`ozone_optical_depth_from_table`] when you have a
/// table of cross sections. Read about [Dobson unit](https://en.wikipedia.org/wiki/Dobson_unit).
///
/// # See also
///
/// [`ozone_optical_depth`]: the optical depth of a column.
pub fn ozone_column_from_dobson<T: Float>(dobson: T) -> Result<T, Error> {
    check_nonneg("dobson", dobson)?;
    value(dobson * dobson_unit::<T>())
}

/// Returns the optical depth of ozone for one wavelength, when you give the cross section of the
/// molecule and the column.
///
/// Optical depth measures how opaque the air is. A cross section is the effective area of a
/// molecule for absorbing light.
///
/// The vertical optical depth of ozone `tau = sigma N` for a cross section in cm^2 per molecule
/// and a column in Dobson units.
///
/// # Usage
///
/// Call `ozone_optical_depth(sigma, 300.0)`; `cross_section` is the caller's value at the
/// wavelength of interest in cm^2 per molecule (finite, at least 0), `dobson` the column in
/// Dobson units (finite, at least 0). The result is dimensionless. Column 0 gives 0.
///
/// # Precision and provenance
///
/// All steps run in `T`. No source text was read; the relation is derived in the module doc.
/// The crate holds no cross-section data.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"cross_section"` or `"dobson"` when an input is not finite or is
/// below 0; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::ozone::ozone_optical_depth;
/// assert_eq!(ozone_optical_depth(3.0e-21_f64, 0.0).unwrap(), 0.0);
/// let tau = ozone_optical_depth(3.0e-21_f64, 300.0).unwrap();
/// assert!((tau / 0.024 - 1.0).abs() < 0.01);
/// ```
///
/// # How it fits
///
/// Use [`ozone_column_from_dobson`] for the unit step. Pass
/// the optical depth to [`ozone_extinction_magnitude`] or
/// [`transmission`](crate::extinction::transmission). Read about [optical
/// depth](https://en.wikipedia.org/wiki/Optical_depth).
///
/// # See also
///
/// [`ozone_optical_depth_from_table`]: the cross section from a table;
/// [`ozone_extinction_magnitude`]: the extinction in magnitudes.
pub fn ozone_optical_depth<T: Float>(cross_section: T, dobson: T) -> Result<T, Error> {
    check_nonneg("cross_section", cross_section)?;
    check_nonneg("dobson", dobson)?;
    value(cross_section * (dobson * dobson_unit::<T>()))
}

/// Reads the cross section of ozone at a wavelength from your table, with a straight line between
/// two table points.
///
/// A cross section is the effective area of a molecule for absorbing light.
///
/// The cross section at `wavelength` by linear interpolation of a caller table.
///
/// # Usage
///
/// Call `ozone_cross_section_interpolated(&wavelengths, &cross_sections, wavelength)`. The two
/// slices have the same length, at least 2; `wavelengths` is finite and strictly increasing, in
/// any one unit; `cross_sections` is finite and at least 0 (cm^2 per molecule); `wavelength` is
/// in the unit of the table and in `[first, last]` (no extrapolation). The result has the unit
/// of the cross sections.
///
/// # Precision and provenance
///
/// All steps run in `T`; `sigma = s0 + (s1 - s0) (x - x0) / (x1 - x0)` (module doc). A query at a
/// table wavelength gives that table value exactly.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"wavelengths"` (fewer than 2 values, not finite, not strictly
/// increasing), `"cross_sections"` (length differs, not finite or below 0) or `"wavelength"`
/// (not finite or outside the table); [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::ozone::ozone_cross_section_interpolated;
/// let w = [500.0_f64, 600.0, 700.0];
/// let s = [2.0e-21, 4.0e-21, 3.0e-21];
/// assert_eq!(ozone_cross_section_interpolated(&w, &s, 600.0).unwrap(), 4.0e-21);
/// let mid = ozone_cross_section_interpolated(&w, &s, 550.0).unwrap();
/// assert!((mid - 3.0e-21).abs() < 1e-33);
/// ```
///
/// # How it fits
///
/// Pass the result to [`ozone_optical_depth`].
/// [`ozone_optical_depth_from_table`] does both steps
/// in one call. Read about [linear
/// interpolation](https://en.wikipedia.org/wiki/Linear_interpolation).
///
/// # See also
///
/// [`ozone_optical_depth_from_table`]: the optical depth from the same table.
pub fn ozone_cross_section_interpolated<T: Float>(
    wavelengths: &[T],
    cross_sections: &[T],
    wavelength: T,
) -> Result<T, Error> {
    if wavelengths.len() < 2 {
        return Err(invalid("wavelengths", "needs at least 2 values"));
    }
    if cross_sections.len() != wavelengths.len() {
        return Err(invalid(
            "cross_sections",
            "must have the length of wavelengths",
        ));
    }
    for w in wavelengths.windows(2) {
        if let [a, b] = *w {
            check_finite("wavelengths", a)?;
            check_finite("wavelengths", b)?;
            if a >= b {
                return Err(invalid("wavelengths", "must be strictly increasing"));
            }
        }
    }
    for s in cross_sections {
        check_nonneg("cross_sections", *s)?;
    }
    check_finite("wavelength", wavelength)?;
    for (w, s) in wavelengths.windows(2).zip(cross_sections.windows(2)) {
        if let ([x0, x1], [s0, s1]) = (w, s) {
            let (x0, x1, s0, s1) = (*x0, *x1, *s0, *s1);
            if wavelength < x0 {
                break;
            }
            if wavelength <= x1 {
                if wavelength == x0 {
                    return Ok(s0);
                }
                if wavelength == x1 {
                    return Ok(s1);
                }
                return value(s0 + (s1 - s0) * ((wavelength - x0) / (x1 - x0)));
            }
        }
    }
    Err(invalid("wavelength", "must be inside the table"))
}

/// Returns the optical depth of ozone at a wavelength, when you give a table of cross sections and
/// the column.
///
/// Optical depth measures how opaque the air is. A cross section is the effective area of a
/// molecule for absorbing light.
///
/// The ozone optical depth at `wavelength` from a caller table of cross sections and a column in
/// Dobson units.
///
/// # Usage
///
/// Call `ozone_optical_depth_from_table(&wavelengths, &cross_sections, wavelength, dobson)`. The
/// table rules are those of [`ozone_cross_section_interpolated`]; `dobson` is finite and at
/// least 0. The result is dimensionless.
///
/// # Precision and provenance
///
/// The interpolation of the module doc, then `tau = sigma N`. No source text was read.
///
/// # Errors
///
/// The errors of [`ozone_cross_section_interpolated`], then of [`ozone_optical_depth`]
/// (`"dobson"`).
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::ozone::ozone_optical_depth_from_table;
/// let w = [500.0_f64, 600.0];
/// let s = [2.0e-21, 4.0e-21];
/// let tau = ozone_optical_depth_from_table(&w, &s, 550.0, 300.0).unwrap();
/// assert!((tau / 0.024 - 1.0).abs() < 0.01);
/// assert_eq!(ozone_optical_depth_from_table(&w, &s, 550.0, 0.0).unwrap(), 0.0);
/// ```
///
/// # How it fits
///
/// It is the same as
/// [`ozone_cross_section_interpolated`] followed by
/// [`ozone_optical_depth`]. Pass the result to
/// [`ozone_extinction_magnitude`] to get magnitudes. Read
/// about [linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation).
///
/// # See also
///
/// [`ozone_optical_depth`]: one cross section.
pub fn ozone_optical_depth_from_table<T: Float>(
    wavelengths: &[T],
    cross_sections: &[T],
    wavelength: T,
    dobson: T,
) -> Result<T, Error> {
    let sigma = ozone_cross_section_interpolated(wavelengths, cross_sections, wavelength)?;
    ozone_optical_depth(sigma, dobson)
}

/// Returns the dimming in magnitudes that an optical depth causes at an airmass.
///
/// A magnitude is a brightness number; a lower value means brighter light. Optical depth measures
/// opacity, and airmass compares the air along a ray with the air straight overhead.
///
/// The extinction in magnitudes `2.5 log10(e) tau X` of an optical depth `tau` at an airmass `X`.
///
/// # Usage
///
/// Call `ozone_extinction_magnitude(tau, airmass)`; `optical_depth` is finite and at least 0,
/// `airmass` is finite and at least 1. The result is in magnitudes; tau 0 gives 0.
///
/// # Precision and provenance
///
/// All steps run in `T`. The factor `2.5 log10(e)` follows from `exp(-tau X)` (module doc).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"optical_depth"` or `"airmass"` when an input is outside its range;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::ozone::ozone_extinction_magnitude;
/// assert_eq!(ozone_extinction_magnitude(0.0_f64, 1.5).unwrap(), 0.0);
/// let m = ozone_extinction_magnitude(0.1_f64, 2.0).unwrap();
/// assert!((m - 0.2171472409516259).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Get tau from [`ozone_optical_depth`] or
/// [`ozone_optical_depth_from_table`]. For the whole
/// extinction of the air, add this to the other losses with
/// [`extinction_from_optical_depth`](crate::extinction::extinction_from_optical_depth). Read about
/// [extinction](https://en.wikipedia.org/wiki/Extinction_(astronomy)).
///
/// # See also
///
/// [`ozone_optical_depth`]: the optical depth.
pub fn ozone_extinction_magnitude<T: Float>(optical_depth: T, airmass: T) -> Result<T, Error> {
    check_nonneg("optical_depth", optical_depth)?;
    check_closed(
        "airmass",
        airmass,
        T::ONE,
        T::MAX,
        "must be finite and at least 1",
    )?;
    value(T::from(5) * T::HALF * T::LOG10_E * (optical_depth * airmass))
}
