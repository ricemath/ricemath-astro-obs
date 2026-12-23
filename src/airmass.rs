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

/// Returns how much air a star's light crosses when you treat the air as a flat sheet.
///
/// Airmass compares the air along a ray with the air straight overhead.
///
/// The airmass `sec z` of a plane-parallel atmosphere at the zenith distance `zenith` (radians).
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
/// # How it fits
///
/// Near the horizon, use [`airmass_spherical`] or
/// [`airmass_exponential`](crate::chapman::airmass_exponential) instead. Get the zenith distance
/// from [`zenith_distance`](crate::horizon::zenith_distance). Read about
/// [Airmass](https://en.wikipedia.org/wiki/Air_mass_(astronomy)).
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

/// Returns how much air a star's light crosses when the air is a round shell of equal density
/// around the planet.
///
/// Airmass compares the air along a ray with the air straight overhead.
///
/// The airmass of a homogeneous spherical atmosphere at the zenith distance `zenith`
/// (radians), for the ratio `radius_ratio` of the planet radius to the height of the
/// atmosphere.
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
/// # Examples
///
/// ```
/// use ricemath_astro_obs::airmass_spherical;
/// // The Earth with a homogeneous atmosphere of 8.4 km: r = 6371 / 8.4.
/// let x = airmass_spherical(0.0_f64, 6371.0 / 8.4).unwrap();
/// assert!((x - 1.0).abs() <= 2.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// For air that thins with height, use
/// [`airmass_exponential`](crate::chapman::airmass_exponential). For a flat sheet, use
/// [`airmass_plane_parallel`].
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

use crate::uncertain::{Limit, Measured, Propagated, Uncertain, UncertainError, narrow, propagate};

/// The plane-parallel airmass 1 / cos(zenith) with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`airmass_plane_parallel`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::airmass::airmass_plane_parallel_propagate;
/// let p = airmass_plane_parallel_propagate([0.5], [0.01; 1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 1);
/// ```
///
/// # How it fits
///
/// This form of [`airmass_plane_parallel`] carries a standard deviation with each number.
///
/// # See also
///
/// [`airmass_plane_parallel`], the plain call; [`Measured`] and [`Uncertain`].
pub fn airmass_plane_parallel_propagate(
    value: [f64; 1],
    std_dev: [f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    const LIMITS: [Limit; 1] = [Limit {
        name: "zenith",
        lo: 0.0,
        hi: core::f64::consts::FRAC_PI_2,
    }];
    let v = value;
    let x = airmass_plane_parallel(v[0])?;
    let gradient = {
        let c = libm::cos(v[0]);
        [libm::sin(v[0]) / (c * c)]
    };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The plane-parallel airmass 1 / cos(zenith) with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`airmass_plane_parallel`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::airmass::airmass_plane_parallel_u;
/// let y = airmass_plane_parallel_u(Measured::new(0.5, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`airmass_plane_parallel`] carries a standard deviation with each number.
///
/// # See also
///
/// [`airmass_plane_parallel`], the plain call; [`Measured`] and [`Uncertain`].
pub fn airmass_plane_parallel_u(zenith: Measured<f64>) -> Result<Uncertain<f64>, UncertainError> {
    airmass_plane_parallel_propagate([zenith.value()], [zenith.std_dev()], None).map(|p| p.output)
}

/// The plane-parallel airmass 1 / cos(zenith) with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`airmass_plane_parallel`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::airmass::airmass_plane_parallel_u_f32;
/// let y = airmass_plane_parallel_u_f32(Measured::new(0.5_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`airmass_plane_parallel`] carries a standard deviation with each number.
///
/// # See also
///
/// [`airmass_plane_parallel`], the plain call; [`Measured`] and [`Uncertain`].
pub fn airmass_plane_parallel_u_f32(
    zenith: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = airmass_plane_parallel(zenith.value())?;
    let p = airmass_plane_parallel_propagate(
        [f64::from(zenith.value()).min(core::f64::consts::FRAC_PI_2)],
        [f64::from(zenith.std_dev())],
        None,
    )?;
    narrow(x, p.output)
}

/// The airmass of a homogeneous spherical atmosphere with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`airmass_spherical`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::airmass::airmass_spherical_propagate;
/// let p = airmass_spherical_propagate([0.5, 758.0], [0.01; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`airmass_spherical`] carries a standard deviation with each number.
///
/// # See also
///
/// [`airmass_spherical`], the plain call; [`Measured`] and [`Uncertain`].
pub fn airmass_spherical_propagate(
    value: [f64; 2],
    std_dev: [f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    const LIMITS: [Limit; 2] = [
        Limit {
            name: "zenith",
            lo: 0.0,
            hi: core::f64::consts::FRAC_PI_2,
        },
        Limit {
            name: "radius_ratio",
            lo: 0.0,
            hi: f64::INFINITY,
        },
    ];
    let v = value;
    let x = airmass_spherical(v[0], v[1])?;
    let gradient = {
        let (s, c, r) = (libm::sin(v[0]), libm::cos(v[0]), v[1]);
        let root = libm::hypot(r * c, libm::sqrt(2.0 * r + 1.0));
        let w = r * c * c + 1.0;
        let dr = if c >= 0.0 {
            s * s / (root * (w + c * root))
        } else {
            w / root - c
        };
        [r * x * s / root, dr]
    };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The airmass of a homogeneous spherical atmosphere with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`airmass_spherical`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::airmass::airmass_spherical_u;
/// let y = airmass_spherical_u(Measured::new(0.5, 0.01).unwrap(), Measured::new(758.0, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`airmass_spherical`] carries a standard deviation with each number.
///
/// # See also
///
/// [`airmass_spherical`], the plain call; [`Measured`] and [`Uncertain`].
pub fn airmass_spherical_u(
    zenith: Measured<f64>,
    radius_ratio: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    airmass_spherical_propagate(
        [zenith.value(), radius_ratio.value()],
        [zenith.std_dev(), radius_ratio.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The airmass of a homogeneous spherical atmosphere with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`airmass_spherical`]; the standard deviation comes from the exact
/// partial derivatives. An input within 2 standard deviations of its limit gives a `near_limit`
/// warning.
///
/// # Errors
///
/// The error of the plain call, a negative, infinite or NaN standard deviation, or a derivative
/// that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// use ricemath_astro_obs::airmass::airmass_spherical_u_f32;
/// let y = airmass_spherical_u_f32(Measured::new(0.5_f32, 0.01).unwrap(), Measured::new(758.0_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`airmass_spherical`] carries a standard deviation with each number.
///
/// # See also
///
/// [`airmass_spherical`], the plain call; [`Measured`] and [`Uncertain`].
pub fn airmass_spherical_u_f32(
    zenith: Measured<f32>,
    radius_ratio: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = airmass_spherical(zenith.value(), radius_ratio.value())?;
    let p = airmass_spherical_propagate(
        [
            f64::from(zenith.value()).min(core::f64::consts::FRAC_PI_2),
            f64::from(radius_ratio.value()),
        ],
        [
            f64::from(zenith.std_dev()),
            f64::from(radius_ratio.std_dev()),
        ],
        None,
    )?;
    narrow(x, p.output)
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
