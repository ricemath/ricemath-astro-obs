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
/// # References
/// - Method: `docs/methods/airmass.md#airmass_plane_parallel` (kind: definition).
/// - No source text was read for this function.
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
/// The inputs are checked in argument order: the first invalid input is the one named.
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
/// # References
/// - Method: `docs/methods/airmass.md#airmass_spherical` (kind: derived).
/// - No source text was read for this function.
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
/// # References
/// - Same method and sources as [`airmass_plane_parallel`].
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
/// # References
/// - Same method and sources as [`airmass_plane_parallel`].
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
/// # References
/// - Same method and sources as [`airmass_plane_parallel`].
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
/// # References
/// - Same method and sources as [`airmass_spherical`].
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
/// # References
/// - Same method and sources as [`airmass_spherical`].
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
/// # References
/// - Same method and sources as [`airmass_spherical`].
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

// Interpolative formulas. Source: the article "Air mass (astronomy)" of Wikipedia, section
// "Interpolative formulas", read via the task text on 2026-12-24. Each function names the paper
// that the article gives for its formula; the equations are the ones in that section.

/// Returns the decimal `whole + 0.groups` as `T`, for coefficients with few digits.
///
/// Each group holds four decimal digits after the point, from the left; the sum is evaluated
/// from the last group so that each step divides by 10000 once.
fn dec<T: Float>(whole: u16, groups: &[u16]) -> T {
    let mut frac = T::ZERO;
    for g in groups.iter().rev() {
        frac = (frac + T::from(*g)) / T::from(10000_u16);
    }
    T::from(whole) + frac
}

/// Returns the angle of `deg` whole degrees, in radians.
fn degrees<T: Float>(deg: u16) -> T {
    T::from(deg) * T::PI / T::from(180_u16)
}

/// Returns how much air a star's light crosses, by the Young and Irvine (1967) fit for a true
/// zenith angle.
///
/// The airmass is `X = s (1 - 0.0012 (s^2 - 1))` with `s = sec z`.
///
/// `zenith` is in radians, finite and in `[0, 80 degrees]`. Use only a true zenith angle (the
/// angle to the geometric position, before refraction). Near the horizon the fit is refused:
/// above 80 degrees the article gives no use of this form.
///
/// # Usage
///
/// Use for a true zenith angle up to 80 degrees. The result is dimensionless. For an apparent
/// zenith angle use [`airmass_hardie`], [`airmass_rozenberg`] or [`airmass_pickering`].
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`; the coefficient `0.0012` is built from the exact decimal
/// `12 / 10000`. Provenance: the fit is that of Young and Irvine (1967) as given in the article
/// "Air mass (astronomy)" of Wikipedia, section "Interpolative formulas" (read via the task
/// text, 2026-12-24). Its accuracy is stated in `docs/expansion/air-mass-formulas.md`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"zenith"` when `zenith` is not finite or is outside `[0, 80 degrees]`;
/// [`Error::NoValue`] when the result is not finite.
///
/// # How it fits
///
/// For a true zenith angle up to 80 degrees, use this fit; near the horizon use [`airmass_spherical`] or [`airmass_exponential`](crate::chapman::airmass_exponential).
///
/// # See also
///
/// the other interpolative formulas: [`airmass_hardie`], [`airmass_rozenberg`], [`airmass_kasten_young`], [`airmass_young`], [`airmass_pickering`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::airmass_young_irvine;
/// let x = airmass_young_irvine(0.0_f64).unwrap();
/// assert!((x - 1.0).abs() < 1e-12);
/// ```
/// # References
/// - Method: `docs/methods/airmass.md#airmass_young_irvine` (kind: published).
/// - Young, A. T.; Irvine, W. M. (1967), Multicolor photoelectric photometry of the brighter planets. I. Program and Procedure, The Astronomical Journal 72, 945, doi 10.1086/110366; locator: missing; not read; only named (see-also).
/// - Wikipedia contributors (2026), Air mass (astronomy), <https://en.wikipedia.org/wiki/Air_mass_(astronomy)>; locator: section "Interpolative formulas"; taken from another work that was read (formula).
pub fn airmass_young_irvine<T: Float>(zenith: T) -> Result<T, Error> {
    check_closed(
        "zenith",
        zenith,
        T::ZERO,
        degrees(80),
        "must be finite and in [0, 80 degrees]",
    )?;
    let s = T::ONE / zenith.cos();
    let s2 = s * s;
    value(s * (T::ONE - dec::<T>(0, &[12]) * (s2 - T::ONE)))
}

/// Returns how much air a star's light crosses, by the Hardie (1962) fit for an apparent zenith
/// angle.
///
/// With `s = sec z` and `t = s - 1`, the airmass is `X = s - 0.0018167 t - 0.002875 t^2 -
/// 0.0008083 t^3`.
///
/// `zenith` is in radians, finite and in `[0, 85 degrees]`. It is the apparent zenith angle
/// (after refraction). The article gives 85 degrees as the limit of use of this form.
///
/// # Usage
///
/// Use for an apparent zenith angle up to 85 degrees. The result is dimensionless. Above
/// 85 degrees the fit is refused; use [`airmass_rozenberg`] or [`airmass_kasten_young`].
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`; the coefficients are exact decimals. Provenance: the fit is
/// that of Hardie (1962) as given in the article "Air mass (astronomy)" of Wikipedia, section
/// "Interpolative formulas" (read via the task text, 2026-12-24).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"zenith"` when `zenith` is not finite or is outside `[0, 85 degrees]`;
/// [`Error::NoValue`] when the result is not finite.
///
/// # How it fits
///
/// For an apparent zenith angle up to 85 degrees, use this fit; closer to the horizon use [`airmass_exponential`](crate::chapman::airmass_exponential).
///
/// # See also
///
/// the other interpolative formulas: [`airmass_young_irvine`], [`airmass_rozenberg`], [`airmass_kasten_young`], [`airmass_young`], [`airmass_pickering`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::airmass_hardie;
/// let x = airmass_hardie(0.0_f64).unwrap();
/// assert!((x - 1.0).abs() < 1e-12);
/// ```
/// # References
/// - Method: `docs/methods/airmass.md#airmass_hardie` (kind: published).
/// - Wikipedia contributors (2026), Air mass (astronomy), <https://en.wikipedia.org/wiki/Air_mass_(astronomy)>; locator: section "Interpolative formulas"; taken from another work that was read (formula).
pub fn airmass_hardie<T: Float>(zenith: T) -> Result<T, Error> {
    check_closed(
        "zenith",
        zenith,
        T::ZERO,
        degrees(85),
        "must be finite and in [0, 85 degrees]",
    )?;
    let s = T::ONE / zenith.cos();
    let t = s - T::ONE;
    value(
        s - dec::<T>(0, &[18, 1670]) * t
            - dec::<T>(0, &[28, 7500]) * t * t
            - dec::<T>(0, &[8, 830]) * t * t * t,
    )
}

/// Returns how much air a star's light crosses, by the Rozenberg (1966) fit for an apparent
/// zenith angle.
///
/// The airmass is `X = 1 / (cos z + 0.025 exp(-11 cos z))`.
///
/// `zenith` is in radians, finite and in `[0, pi/2]`. It is the apparent zenith angle.
///
/// # Usage
///
/// Use for an apparent zenith angle from the zenith to the horizon. The result is dimensionless.
/// At the horizon the formula gives 40 exactly (`cos z` is zero there, so the value is
/// `1 / 0.025`).
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`; the coefficient `0.025` is the exact decimal `25 / 1000`.
/// Provenance: the fit is that of Rozenberg (1966) as given in the article "Air mass
/// (astronomy)" of Wikipedia, section "Interpolative formulas" (read via the task text,
/// 2026-12-24).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"zenith"` when `zenith` is not finite or is outside `[0, pi/2]`;
/// [`Error::NoValue`] when the result is not finite.
///
/// # How it fits
///
/// For an apparent zenith angle over the whole sky, use this fit; it is an alternative to [`airmass_kasten_young`] and [`airmass_pickering`].
///
/// # See also
///
/// the other interpolative formulas: [`airmass_young_irvine`], [`airmass_hardie`], [`airmass_kasten_young`], [`airmass_young`], [`airmass_pickering`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::airmass_rozenberg;
/// let x = airmass_rozenberg(core::f64::consts::FRAC_PI_2).unwrap();
/// assert!((x - 40.0).abs() < 1e-9);
/// ```
/// # References
/// - Method: `docs/methods/airmass.md#airmass_rozenberg` (kind: published).
/// - Wikipedia contributors (2026), Air mass (astronomy), <https://en.wikipedia.org/wiki/Air_mass_(astronomy)>; locator: section "Interpolative formulas"; taken from another work that was read (formula).
pub fn airmass_rozenberg<T: Float>(zenith: T) -> Result<T, Error> {
    check_closed(
        "zenith",
        zenith,
        T::ZERO,
        T::FRAC_PI_2,
        "must be finite and in [0, pi/2]",
    )?;
    let c = zenith.cos();
    value(T::ONE / (c + dec::<T>(0, &[250]) * (-(T::from(11_u16) * c)).exp()))
}

/// Returns how much air a star's light crosses, by the Kasten and Young (1989) fit for an
/// apparent zenith angle.
///
/// With `z_deg` the zenith angle in degrees, the airmass is
/// `X = 1 / (cos z + 0.50572 (96.07995 - z_deg)^-1.6364)`.
///
/// `zenith` is in radians, finite and in `[0, pi/2]`. It is the apparent zenith angle.
///
/// # Usage
///
/// Use for an apparent zenith angle from the zenith to the horizon. The result is dimensionless.
/// At the horizon the value is about 38.
///
/// # Precision and provenance
/// Evaluation: the degree value is `zenith * 180 / pi` in `T`; the coefficients are exact
/// decimals. Provenance: the fit is that of Kasten and Young (1989) as given in the article
/// "Air mass (astronomy)" of Wikipedia, section "Interpolative formulas" (read via the task
/// text, 2026-12-24).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"zenith"` when `zenith` is not finite or is outside `[0, pi/2]`;
/// [`Error::NoValue`] when the result is not finite.
///
/// # How it fits
///
/// For an apparent zenith angle over the whole sky, use this fit; it is an alternative to [`airmass_rozenberg`] and [`airmass_pickering`].
///
/// # See also
///
/// the other interpolative formulas: [`airmass_young_irvine`], [`airmass_hardie`], [`airmass_rozenberg`], [`airmass_young`], [`airmass_pickering`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::airmass_kasten_young;
/// let x = airmass_kasten_young(core::f64::consts::FRAC_PI_2).unwrap();
/// assert!((x - 37.9).abs() < 0.1);
/// ```
/// # References
/// - Method: `docs/methods/airmass.md#airmass_kasten_young` (kind: published).
/// - Kasten, F.; Young, A. T. (1989), Revised optical air mass tables and approximation formula, Applied Optics 28(22), 4735, doi 10.1364/ao.28.004735; locator: missing; not read; only named (see-also).
/// - Wikipedia contributors (2026), Air mass (astronomy), <https://en.wikipedia.org/wiki/Air_mass_(astronomy)>; locator: section "Interpolative formulas"; taken from another work that was read (formula).
pub fn airmass_kasten_young<T: Float>(zenith: T) -> Result<T, Error> {
    check_closed(
        "zenith",
        zenith,
        T::ZERO,
        T::FRAC_PI_2,
        "must be finite and in [0, pi/2]",
    )?;
    let c = zenith.cos();
    let z_deg = zenith * T::from(180_u16) / T::PI;
    let base = dec::<T>(96, &[799, 5000]) - z_deg;
    let term = (-(dec::<T>(1, &[6364]) * base.ln())).exp();
    value(T::ONE / (c + dec::<T>(0, &[5057, 2000]) * term))
}

/// Returns how much air a star's light crosses, by the Young (1994) fit for a true zenith angle.
///
/// With `c = cos z`, the airmass is
/// `X = (1.002432 c^2 + 0.148386 c + 0.0096467) / (c^3 + 0.149864 c^2 + 0.0102963 c + 0.000303978)`.
///
/// `zenith` is in radians, finite and in `[0, pi/2]`. It is the true zenith angle.
///
/// # Usage
///
/// Use for a true zenith angle from the zenith to the horizon. The result is dimensionless. At
/// the horizon the value is about 32, not a limit of the fit.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`; the coefficients are exact decimals. Provenance: the fit is
/// that of Young (1994) as given in the article "Air mass (astronomy)" of Wikipedia, section
/// "Interpolative formulas" (read via the task text, 2026-12-24).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"zenith"` when `zenith` is not finite or is outside `[0, pi/2]`;
/// [`Error::NoValue`] when the result is not finite.
///
/// # How it fits
///
/// For a true zenith angle over the whole sky, use this fit; it is an alternative to [`airmass_young_irvine`] up to 80 degrees.
///
/// # See also
///
/// the other interpolative formulas: [`airmass_young_irvine`], [`airmass_hardie`], [`airmass_rozenberg`], [`airmass_kasten_young`], [`airmass_pickering`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::airmass_young;
/// let x = airmass_young(0.0_f64).unwrap();
/// assert!((x - 1.0).abs() < 1e-6);
/// ```
/// # References
/// - Method: `docs/methods/airmass.md#airmass_young` (kind: published).
/// - Young, A. T. (1994), Air mass and refraction, Applied Optics 33(6), 1108, doi 10.1364/ao.33.001108; locator: missing; not read; only named (see-also).
/// - Wikipedia contributors (2026), Air mass (astronomy), <https://en.wikipedia.org/wiki/Air_mass_(astronomy)>; locator: section "Interpolative formulas"; taken from another work that was read (formula).
pub fn airmass_young<T: Float>(zenith: T) -> Result<T, Error> {
    check_closed(
        "zenith",
        zenith,
        T::ZERO,
        T::FRAC_PI_2,
        "must be finite and in [0, pi/2]",
    )?;
    let c = zenith.cos();
    let c2 = c * c;
    let c3 = c2 * c;
    let num =
        dec::<T>(1, &[24, 3200]) * c2 + dec::<T>(0, &[1483, 8600]) * c + dec::<T>(0, &[96, 4670]);
    let den = c3
        + dec::<T>(0, &[1498, 6400]) * c2
        + dec::<T>(0, &[102, 9630]) * c
        + dec::<T>(0, &[3, 397, 8000]);
    value(num / den)
}

/// Returns how much air a star's light crosses, by the Pickering (2002) fit for an apparent
/// zenith angle.
///
/// With `h = 90 - z_deg` in degrees, the airmass is
/// `X = 1 / sin(h + 244 / (165 + 47 h^1.1))`, where the argument of the sine is in degrees.
///
/// `zenith` is in radians, finite and in `[0, pi/2]`. It is the apparent zenith angle.
///
/// # Usage
///
/// Use for an apparent zenith angle from the zenith to the horizon. The result is dimensionless.
/// At the horizon the value is about 38.8.
///
/// # Precision and provenance
/// Evaluation: the sine argument is converted from degrees to radians in `T`; the coefficients
/// are exact. Provenance: the fit is that of Pickering (2002) as given in the article "Air mass
/// (astronomy)" of Wikipedia, section "Interpolative formulas" (read via the task text,
/// 2026-12-24).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"zenith"` when `zenith` is not finite or is outside `[0, pi/2]`;
/// [`Error::NoValue`] when the result is not finite.
///
/// # How it fits
///
/// For an apparent zenith angle over the whole sky, use this fit; it is an alternative to [`airmass_rozenberg`] and [`airmass_kasten_young`].
///
/// # See also
///
/// the other interpolative formulas: [`airmass_young_irvine`], [`airmass_hardie`], [`airmass_rozenberg`], [`airmass_kasten_young`], [`airmass_young`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::airmass_pickering;
/// let x = airmass_pickering(0.0_f64).unwrap();
/// assert!((x - 1.0).abs() < 1e-6);
/// ```
/// # References
/// - Method: `docs/methods/airmass.md#airmass_pickering` (kind: published).
/// - Wikipedia contributors (2026), Air mass (astronomy), <https://en.wikipedia.org/wiki/Air_mass_(astronomy)>; locator: section "Interpolative formulas"; taken from another work that was read (formula).
pub fn airmass_pickering<T: Float>(zenith: T) -> Result<T, Error> {
    check_closed(
        "zenith",
        zenith,
        T::ZERO,
        T::FRAC_PI_2,
        "must be finite and in [0, pi/2]",
    )?;
    let z_deg = zenith * T::from(180_u16) / T::PI;
    let h = (T::from(90_u16) - z_deg).max(T::ZERO);
    let h_pow = (dec::<T>(1, &[1000]) * h.ln()).exp();
    let arg_deg = h + T::from(244_u16) / (T::from(165_u16) + T::from(47_u16) * h_pow);
    value(T::ONE / (arg_deg * T::PI / T::from(180_u16)).sin())
}

#[rustfmt::skip]
#[path = "generated/airmass.rs"]
mod forms;
pub use forms::*;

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
