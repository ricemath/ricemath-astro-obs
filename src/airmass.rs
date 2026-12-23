//! The airmass of a plane-parallel and of a homogeneous spherical atmosphere, without
//! refraction.
//!
//! Row: seed. Spec: `spec/airmass.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `airmass_plane_parallel` and `airmass_spherical`.
//!
//! The airmass is the path length of a straight ray through the atmosphere, relative to the
//! path at the zenith. For a homogeneous shell of height `H` over a sphere of radius `R`, with
//! `r = R / H` and `c = cos z`, the chord from the surface to the top of the shell is
//!
//! ```text
//! X = sqrt((r c)^2 + 2 r + 1) - r c
//!   = (2 r + 1) / (sqrt((r c)^2 + 2 r + 1) + r c)          (c >= 0, used here)
//! ```
//!
//! The first form cancels when `r c` is large (about three digits for the Earth, `r` near
//! 760, near the zenith); the quotient form does not cancel for `c >= 0`. For `c < 0` (a zenith
//! distance just above pi/2 after the rounding of `T::FRAC_PI_2` in `f32`) the first form is the
//! sum of two positive terms and is used. `sqrt((r c)^2 + 2 r + 1)` is
//! `hypot(r c, sqrt(2 r + 1))`: no overflow of the square. As `r` rises the result tends to the
//! plane-parallel `sec z`; at the horizon it is `sqrt(2 r + 1)`.

use crate::error::{Error, check_closed, check_half_open, check_radius_ratio, value};
use crate::float::Float;

/// Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it
/// for stars away from the horizon. The result is the airmass `sec z` for the zenith distance
/// `zenith` (radians).
///
/// `zenith` is finite, at least 0 and less than `T::FRAC_PI_2`. Method in the module doc.
///
/// # Usage
///
/// Use for a flat atmosphere away from the horizon; use
/// [`airmass_spherical`] when curvature matters.
/// `zenith` is a finite angle in radians in `[0, T::FRAC_PI_2)`; the result is dimensionless.
/// Do not pass altitude or degrees. The horizon itself is excluded.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// [`Error::InvalidInput`] `"zenith"` when `zenith` is outside its range; [`Error::NoValue`]
/// when the result is above the largest value of the type.
///
/// # How it fits
///
/// Near the horizon, use [`airmass_spherical`] or
/// [`airmass_exponential`](crate::airmass_exponential) instead. Get the zenith distance from
/// [`zenith_distance`](crate::zenith_distance). Pass the airmass to
/// [`observed_magnitude`](crate::observed_magnitude) or [`transmission`](crate::transmission).
/// Background: [Air mass (astronomy)](https://en.wikipedia.org/wiki/Air_mass_(astronomy)).
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::airmass_plane_parallel;
/// let x = airmass_plane_parallel(core::f64::consts::FRAC_PI_3).unwrap();
/// assert!((x - 2.0).abs() < 1e-15);
/// let e = airmass_plane_parallel(core::f64::consts::FRAC_PI_2).unwrap_err();
/// assert!(matches!(e, ricemath_astro_obs::Error::InvalidInput { name: "zenith", .. }));
/// ```
///
/// # See also
///
/// [`airmass_spherical`]: uniform spherical shell;
/// [`airmass_exponential`](crate::airmass_exponential): exponential spherical atmosphere.
pub fn airmass_plane_parallel<T: Float>(zenith: T) -> Result<T, Error> {
    check_half_open(
        "zenith",
        zenith,
        T::ZERO,
        T::FRAC_PI_2,
        "must be finite, at least 0 and less than pi/2",
    )?;
    value(T::ONE / zenith.cos())
}

/// Tells you how much air a star's light crosses when the air is a round shell of equal density
/// around the planet. Use it when the star is close to the horizon. `zenith` is in radians.
/// `radius_ratio` is the planet radius divided by the height of the shell.
///
/// `zenith` is finite and in `[0, T::FRAC_PI_2]`; `radius_ratio` is finite, greater than 0 and at
/// most `T::MAX / 4`. Method in the module doc.
///
/// # Usage
///
/// Use for a uniform-density spherical shell, including the horizon; use
/// [`airmass_exponential`](crate::airmass_exponential) for density that falls with height.
/// `zenith` is finite in `[0, T::FRAC_PI_2]` radians; `radius_ratio = R / H` is
/// finite in `(0, T::MAX / 4]`. The result is dimensionless.
/// Use the same length unit for radius and shell height, not the height alone.
/// Bounds are rounded to the type; `f32` includes an angle just above exact pi/2.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: No source text was read for this item (see `PROVENANCE.md`): it is written from the mathematics in the spec and cites no page, equation or DOI.
/// # Errors
///
/// [`Error::InvalidInput`] `"zenith"` or `"radius_ratio"` when an input is outside its range;
/// [`Error::NoValue`] when the result is not finite.
///
/// # How it fits
///
/// For air that thins with height, use [`airmass_exponential`](crate::airmass_exponential). For
/// a flat sheet, use [`airmass_plane_parallel`]. Pass the result to
/// [`observed_magnitude`](crate::observed_magnitude) or [`transmission`](crate::transmission).
/// Background: [Air mass (astronomy)](https://en.wikipedia.org/wiki/Air_mass_(astronomy)).
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::airmass_spherical;
/// // The Earth with a homogeneous atmosphere of 8.4 km: r = 6371 / 8.4.
/// let x = airmass_spherical(0.0_f64, 6371.0 / 8.4).unwrap();
/// assert!((x - 1.0).abs() <= 2.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`airmass_plane_parallel`]: flat-atmosphere limit;
/// [`airmass_exponential`](crate::airmass_exponential): density decreases with height.
pub fn airmass_spherical<T: Float>(zenith: T, radius_ratio: T) -> Result<T, Error> {
    check_closed(
        "zenith",
        zenith,
        T::ZERO,
        T::FRAC_PI_2,
        "must be finite and in [0, pi/2]",
    )?;
    check_radius_ratio(radius_ratio)?;
    let c = zenith.cos();
    let rc = radius_ratio * c;
    let top = T::TWO * radius_ratio + T::ONE;
    let root = rc.hypot(top.sqrt());
    let x = if c >= T::ZERO {
        top / (root + rc)
    } else {
        root - rc
    };
    value(x)
}

#[cfg(test)]
mod tests {
    use super::{airmass_plane_parallel, airmass_spherical};
    use crate::float::Float;

    #[test]
    fn zenith_gives_one() {
        assert_eq!(airmass_plane_parallel(0.0_f64), Ok(1.0));
        assert_eq!(airmass_plane_parallel(0.0_f32), Ok(1.0));
        for r in [1e-3_f64, 1.0, 758.0, 1e6, 1e300] {
            let x = airmass_spherical(0.0, r).unwrap();
            assert!(Float::abs(x - 1.0) <= 2.0 * f64::EPSILON, "r={r}: {x}");
        }
    }

    #[test]
    fn horizon_and_the_branch_below_it() {
        // f32: FRAC_PI_2 rounds above pi/2, so cos is slightly negative there.
        let z = <f32 as Float>::FRAC_PI_2;
        assert!(Float::cos(z) < 0.0);
        let x = airmass_spherical(z, 1e30_f32).unwrap();
        assert!(x > 8.7e22 && x < 8.8e22, "{x}");
        let h = airmass_spherical(<f64 as Float>::FRAC_PI_2, 4.0).unwrap();
        assert!(Float::abs(h - 3.0) < 1e-14, "{h}");
    }
}
