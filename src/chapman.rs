//! The airmass of an exponential (isothermal) spherical atmosphere without refraction: the
//! Chapman grazing-incidence integral.
//!
//! Row: `AIRMASS-EXPONENTIAL`. Spec: `spec/chapman.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` and `values_f32.tsv`, function `airmass_exponential`.
//!
//! Lengths are in scale heights. With `r` the ratio of the planet radius to the scale height
//! and `c = cos z`, the density falls as `exp(-h)`. Along the straight ray at the distance `s`
//! the height is
//!
//! ```text
//! h(s) = sqrt(r^2 + s^2 + 2 r s c) - r
//!      = s (s + 2 r c) / (sqrt(r^2 + s^2 + 2 r s c) + r)
//! ```
//!
//! The second form does not cancel. The root is
//! `hypot(r + s c, s sqrt((1 - c) (1 + c)))`. The airmass is
//!
//! ```text
//! X = integral_0^inf exp(-h(s)) ds
//! ```
//!
//! and `X = 1` at `z = 0` (returned exactly).
//!
//! Method: the exp-sinh (double-exponential) rule. With `s = exp((pi / 2) sinh(u))` and
//! `w(u) = s (pi / 2) cosh(u)`, `X = integral_-inf^inf exp(-h(s)) w(u) du`, summed by the
//! trapezoid rule with the step `h0 = 1/2` over `u = k h0` (`k` from 0 upwards and downwards
//! until a term is below `1e-20` of the sum), then halved up to 8 times. Each level adds only
//! the new odd points and stops when two levels agree to `4 eps` of the sum. Loops have fixed
//! limits; an exhausted limit gives the last level. `NoValue` only when the result is not finite.
//!
//! Tolerance of the fixtures: `k = 128` times `eps` times the condition scale (a quadrature).
//! Hard cases: `zenith = pi/2` with `r` up to `1e6` (`X` near `sqrt(pi r / 2)`), `r = 0.01`
//! (a thick atmosphere), and the f32 value of `T::FRAC_PI_2` (above pi/2).

use crate::error::{Error, check_closed, check_radius_ratio, value};
use crate::float::Float;

/// Halvings of the first trapezoid step `1/2`.
const LEVELS: u16 = 8;
/// Most terms taken on one side of one level (the index stays inside `u16`).
const MAX_TERMS: u16 = 1 << 13;

/// Cosine of the zenith distance and the positive sine, for one ray.
struct Ray<T: Float> {
    r: T,
    c: T,
    sin_factor: T,
}

/// Returns how much air a star's light crosses when the air gets thinner with height, as real air
/// does.
///
/// Airmass compares the air along a ray with the air straight overhead. A scale height is the
/// height over which air density falls by a factor of e.
///
/// The airmass of an exponential (isothermal) spherical atmosphere at the zenith distance
/// `zenith` (radians), for the ratio `radius_ratio` of the planet radius to the scale height.
///
/// Lengths are in scale heights. With `r = radius_ratio` and `c = cos(zenith)` the density
/// falls as `exp(-h)` and
///
/// ```text
/// X = integral_0^inf exp(-h(s)) ds,
/// h(s) = s (s + 2 r c) / (sqrt(r^2 + s^2 + 2 r s c) + r).
/// ```
///
/// The integral is the exp-sinh quadrature of the module doc. At `zenith = 0` the result is 1.
///
/// `zenith` is finite and in `[0, T::FRAC_PI_2]`. `radius_ratio` is finite, greater than 0 and
/// at most `T::MAX / 4`.
///
/// # Usage
///
/// Use for an isothermal atmosphere whose density decreases exponentially; use
/// [`airmass_spherical`](crate::airmass_spherical) for a uniform-density shell.
/// `zenith` is finite in `[0, T::FRAC_PI_2]` radians; `radius_ratio = R / H` is
/// finite in `(0, T::MAX / 4]`, with `H` the scale height. The result is dimensionless.
/// Do not substitute the total atmosphere height for its scale height.
/// Bounds are rounded to the type; the `f32` horizon is slightly above exact pi/2.
///
/// # Precision and provenance
/// Evaluation: all steps run in `T`, no `f64` coefficient; for `f32` each step is `f32`-rounded.
/// Provenance: The finite form follows Chapman (1931) as a usual source; that text was not read and no page, equation or DOI is cited. The code is written from the mathematics in the spec.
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
/// use ricemath_astro_obs::airmass_exponential;
/// // At the zenith the integral is exactly 1.
/// assert_eq!(airmass_exponential(0.0_f64, 758.0).unwrap(), 1.0);
/// ```
///
/// # How it fits
///
/// This is the most realistic of the three airmass functions. Compare it with
/// [`airmass_spherical`](crate::airmass::airmass_spherical) and
/// [`airmass_plane_parallel`](crate::airmass::airmass_plane_parallel). Read about [Chapman
/// function](https://en.wikipedia.org/wiki/Chapman_function).
///
/// # See also
///
/// [`airmass_spherical`](crate::airmass_spherical): uniform-density shell;
/// [`airmass_plane_parallel`](crate::airmass_plane_parallel): flat-atmosphere limit.
/// # References
/// - Method: `docs/methods/chapman.md#airmass_exponential` (kind: derived).
/// - Chapman, S. (1931), The absorption and dissociative or ionizing effect of monochromatic radiation in an atmosphere on a rotating earth, Proceedings of the Physical Society 43(1), 26-45, doi 10.1088/0959-5309/43/1/305; locator: missing; not read; only named (formula).
pub fn airmass_exponential<T: Float>(zenith: T, radius_ratio: T) -> Result<T, Error> {
    check_closed(
        "zenith",
        zenith,
        T::ZERO,
        T::FRAC_PI_2,
        "must be finite and in [0, pi/2]",
    )?;
    check_radius_ratio(radius_ratio)?;
    if zenith <= T::ZERO {
        return Ok(T::ONE);
    }
    let c = zenith.cos();
    let sin_factor = ((T::ONE - c) * (T::ONE + c)).max(T::ZERO).sqrt();
    let ray = Ray {
        r: radius_ratio,
        c,
        sin_factor,
    };
    value(quadrature(&ray))
}

/// Exp-sinh trapezoid sum, step `1/2`, halved at most [`LEVELS`] times.
fn quadrature<T: Float>(ray: &Ray<T>) -> T {
    let mut spacing = T::HALF;
    let mut sum = spacing * integrand(T::ZERO, ray);
    sum = both_sides(sum, 1, 1, spacing, ray);
    for _ in 0..LEVELS {
        let previous = sum;
        spacing = spacing * T::HALF;
        sum = previous * T::HALF;
        sum = both_sides(sum, 1, 2, spacing, ray);
        if (sum - previous).abs() <= T::from(4) * T::EPSILON * sum.abs() {
            return sum;
        }
    }
    sum
}

/// Both sides of the transformed integral, at indices `index, index + stride, ...`.
fn both_sides<T: Float>(sum: T, index: u16, stride: u16, spacing: T, ray: &Ray<T>) -> T {
    let sum = extend_side(sum, index, stride, T::ONE, spacing, ray);
    extend_side(sum, index, stride, -T::ONE, spacing, ray)
}

/// Adds `spacing * g(sign * k * spacing)` until a term is below `1e-20` of the running sum.
fn extend_side<T: Float>(
    mut sum: T,
    mut index: u16,
    stride: u16,
    sign: T,
    spacing: T,
    ray: &Ray<T>,
) -> T {
    let ratio = tail_ratio::<T>();
    for _ in 0..MAX_TERMS {
        let u = sign * T::from(index) * spacing;
        let term = spacing * integrand(u, ray);
        sum = sum + term;
        if term.abs() <= ratio * sum.abs() {
            break;
        }
        let Some(next) = index.checked_add(stride) else {
            break;
        };
        index = next;
    }
    sum
}

/// `1e-20`. Exact in `f64`; the nearest value in `f32` (far below `f32::EPSILON`).
fn tail_ratio<T: Float>() -> T {
    let hundred = T::from(100);
    let e4 = hundred * hundred;
    let e8 = e4 * e4;
    let e16 = e8 * e8;
    T::ONE / (e16 * e4)
}

/// `exp(-h(s)) * w(u)` at `s = exp((pi / 2) sinh u)`, or 0 when that product underflows.
fn integrand<T: Float>(u: T, ray: &Ray<T>) -> T {
    let half_pi = T::FRAC_PI_2;
    let sinh_u = u.sinh();
    let cosh_u = u.cosh();
    if !(sinh_u.is_finite() && cosh_u.is_finite()) {
        return T::ZERO;
    }
    // `s > T::MAX` only after `exp(-h)` has underflowed for every allowed `r` (`r <= MAX/4`).
    let s = (half_pi * sinh_u).exp();
    if !s.is_finite() {
        return T::ZERO;
    }
    let y = (-height(s, ray)).exp() * (s * half_pi * cosh_u);
    if y.is_finite() { y } else { T::ZERO }
}

/// Height in scale heights. Quotient form; the root does not square a large product.
fn height<T: Float>(s: T, ray: &Ray<T>) -> T {
    let root = (ray.r + s * ray.c).hypot(s * ray.sin_factor);
    s * (s + T::TWO * ray.r * ray.c) / (root + ray.r)
}

use crate::uncertain::{Limit, Measured, Propagated, Uncertain, UncertainError, narrow, propagate};

/// The airmass of an exponential atmosphere with the gradient (low-level form).
///
/// # Usage
///
/// Arrays of value and standard deviation and an optional correlation matrix (symmetric, diagonal 1,
/// positive semidefinite). The gradient holds every partial derivative, also of an exact input.
/// The value has the bits of the plain [`airmass_exponential`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::chapman::airmass_exponential_propagate;
/// let p = airmass_exponential_propagate([0.5, 758.0], [0.01; 2], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
///
/// # How it fits
///
/// This form of [`airmass_exponential`] carries a standard deviation with each number.
///
/// # See also
///
/// [`airmass_exponential`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`airmass_exponential`].
pub fn airmass_exponential_propagate(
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
    let x = airmass_exponential(v[0], v[1])?;
    let gradient = { gradient(v[0], v[1]) };
    propagate(&LIMITS, x, gradient, value, std_dev, correlation)
}

/// The airmass of an exponential atmosphere with its standard deviation.
///
/// # Usage
///
/// One `Measured` for each input, in the order of the plain function.
/// The value has the bits of the plain [`airmass_exponential`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::chapman::airmass_exponential_u;
/// let y = airmass_exponential_u(Measured::new(0.5, 0.01).unwrap(), Measured::new(758.0, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`airmass_exponential`] carries a standard deviation with each number.
///
/// # See also
///
/// [`airmass_exponential`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`airmass_exponential`].
pub fn airmass_exponential_u(
    zenith: Measured<f64>,
    radius_ratio: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    airmass_exponential_propagate(
        [zenith.value(), radius_ratio.value()],
        [zenith.std_dev(), radius_ratio.std_dev()],
        None,
    )
    .map(|p| p.output)
}

/// The airmass of an exponential atmosphere with its standard deviation, for `f32`.
///
/// # Usage
///
/// The derivatives are calculated in `f64`; the value is the plain `f32` result and the standard
/// deviation is rounded once at the end.
/// The value has the bits of the plain [`airmass_exponential`]; the standard deviation comes from the exact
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
/// use ricemath_astro_obs::chapman::airmass_exponential_u_f32;
/// let y = airmass_exponential_u_f32(Measured::new(0.5_f32, 0.01).unwrap(), Measured::new(758.0_f32, 0.01).unwrap()).unwrap();
/// assert!(y.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// This form of [`airmass_exponential`] carries a standard deviation with each number.
///
/// # See also
///
/// [`airmass_exponential`], the plain call; [`Measured`] and [`Uncertain`].
/// # References
/// - Same method and sources as [`airmass_exponential`].
pub fn airmass_exponential_u_f32(
    zenith: Measured<f32>,
    radius_ratio: Measured<f32>,
) -> Result<Uncertain<f32>, UncertainError> {
    let x = airmass_exponential(zenith.value(), radius_ratio.value())?;
    let p = airmass_exponential_propagate(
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

/// The exp-sinh rule on `[-6, 6]` with step 1/32 for the integrals of `dX/dr` and `dX/dc`, with
/// `h = sqrt(r^2 + s^2 + 2 r s c) - r`, `dh/dr = -s^2 (1 - c^2) / (rho (r + s c + rho))` and
/// `dh/dc = r s / rho`. The derivative of the integral is the integral of the derivative.
fn gradient(zenith: f64, r: f64) -> [f64; 2] {
    let (c, sin) = (libm::cos(zenith), libm::sin(zenith));
    let half_pi = core::f64::consts::FRAC_PI_2;
    let (mut dr, mut dc) = (0.0_f64, 0.0_f64);
    let step = 1.0 / 32.0;
    for k in -192_i32..=192 {
        let u = f64::from(k) * step;
        let s = libm::exp(half_pi * libm::sinh(u));
        let w = s * half_pi * libm::cosh(u) * step;
        let rho = libm::hypot(r + s * c, s * sin);
        let h = s * (s + 2.0 * r * c) / (rho + r);
        let e = libm::exp(-h) * w;
        if !e.is_finite() {
            continue;
        }
        let dh_dr = -s * s * sin * sin / (rho * (r + s * c + rho));
        dr -= e * dh_dr;
        dc -= e * (r * s / rho);
    }
    [-dc * sin, dr]
}

#[rustfmt::skip]
#[path = "generated/chapman.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{Ray, extend_side, integrand, quadrature, tail_ratio};

    #[test]
    fn hyperbolic_overflow_tails_are_positive_zero_f32() {
        // Given either tail near hyperbolic overflow, when evaluated, then its weight is zero.
        for center in [88.0_f32, 89.0, 90.0, f32::MAX] {
            for bits in [center.to_bits() - 1, center.to_bits(), center.to_bits() + 1] {
                let u = f32::from_bits(bits);
                assert_zero_tails(u);
            }
        }
        assert_zero_tails(f32::NAN);
    }

    #[test]
    fn hyperbolic_overflow_tails_are_positive_zero_f64() {
        // Given either tail near hyperbolic overflow, when evaluated, then its weight is zero.
        for center in [709.0_f64, 710.0, 711.0, f64::MAX] {
            for bits in [center.to_bits() - 1, center.to_bits(), center.to_bits() + 1] {
                let u = f64::from_bits(bits);
                assert_zero_tails(u);
            }
        }
        assert_zero_tails(f64::NAN);
    }

    fn assert_zero_tails<T: crate::float::Float>(u: T) {
        for r in [T::ONE, T::MAX / T::from(4)] {
            for c in [T::ZERO, T::ONE] {
                let ray = Ray {
                    r,
                    c,
                    sin_factor: T::ONE - c,
                };
                for tail in [u, -u] {
                    assert_eq!(integrand(tail, &ray).to_f64().to_bits(), 0.0_f64.to_bits());
                }
            }
        }
    }

    #[test]
    fn tail_threshold_is_the_documented_decimal() {
        // Given either supported precision, when the tail ratio is formed, then it is 1e-20.
        assert_eq!(tail_ratio::<f64>().to_bits(), 1e-20_f64.to_bits());
        assert_eq!(tail_ratio::<f32>().to_bits(), 1e-20_f32.to_bits());
    }

    #[test]
    fn tiny_spacing_does_not_stop_after_the_first_term() {
        // Given a tiny spacing and a positive integrand near u=0, when a side is extended,
        // then multiple positive terms contribute even when the running sum is tiny.
        let ray = Ray {
            r: 1.0_f64,
            c: 1.0,
            sin_factor: 0.0,
        };
        let spacing = 1e-30_f64;
        let first = spacing * integrand(spacing, &ray);
        let sum = extend_side(0.0, 1, 1, 1.0, spacing, &ray);
        assert!(sum > 2.0 * first);
    }
    #[test]
    fn vertical_ray_quadrature_has_unit_integral() {
        // Given a vertical ray, its density is exp(-s), whose integral is exactly one.
        // When the quadrature is used directly, then it retains that normalization.
        let ray = Ray {
            r: 1.0_f64,
            c: 1.0,
            sin_factor: 0.0,
        };
        let got = quadrature(&ray);
        assert!(libm::fabs(got - 1.0) <= 2.0 * f64::EPSILON);
    }
}
