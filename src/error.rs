//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error. The rules of the crate map to the helpers so:
//!
//! ```text
//! finite                       check_finite(name, v)
//! greater than 0               check_positive(name, v)
//! at least 0                   check_closed(name, v, T::ZERO, T::MAX, reason)
//! at least 1 (an index)        check_closed(name, v, T::ONE, T::MAX, reason)
//! zenith in [0, pi/2]          check_closed(name, v, T::ZERO, T::FRAC_PI_2, reason)
//! zenith in [0, pi/2)          check_half_open(name, v, T::ZERO, T::FRAC_PI_2, reason)
//! latitude in [-pi/2, pi/2]    check_closed(name, v, -T::FRAC_PI_2, T::FRAC_PI_2, reason)
//! radius ratio                 check_radius_ratio(v)   (name "radius_ratio")
//! ```
//!
//! A rule that is not here is written with [`invalid`], for example
//! `if !(angle.is_finite() && angle.abs() < T::FRAC_PI_2) { return Err(invalid("angle", "must be finite and less than pi/2 in size")); }`.
//! The bounds are the constants of [`Float`] rounded to the type (`T::FRAC_PI_2` of `f32` is
//! above the exact pi/2, that of `f64` below it); the fixtures use the same rounded bounds.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
///
/// Precision and provenance: the type holds only static strings and is the same for `f32` and
/// `f64`. It is written from the design point C3 of `PLAN.md`; no source text was read.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::{airmass_plane_parallel, Error};
/// // A zenith distance above pi/2 is an invalid input, named by its argument.
/// let e = airmass_plane_parallel(2.0_f64).unwrap_err();
/// assert!(matches!(e, Error::InvalidInput { name: "zenith", .. }));
/// // Display prefixes the kind: "invalid input zenith: ...".
/// assert!(e.to_string().starts_with("invalid input zenith: "));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: `NaN`, infinite, or outside its domain (for example a zenith
    /// distance above pi/2, or a focal length that is not greater than 0).
    InvalidInput {
        /// The name of the argument (for example `"zenith"`, `"index"`, `"airmass"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example a ray that
    /// cannot leave the atmosphere, an object that never reaches a zenith distance, or a result
    /// above the largest value of the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error of the input `name`: [`Error::InvalidInput`] with `reason`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error of valid inputs without a value: [`Error::NoValue`] with `reason`.
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks that `v` is finite and in the closed interval `[lo, hi]`.
pub(crate) fn check_closed<T: Float>(
    name: &'static str,
    v: T,
    lo: T,
    hi: T,
    reason: &'static str,
) -> Result<(), Error> {
    check_finite(name, v)?;
    if v >= lo && v <= hi {
        Ok(())
    } else {
        Err(invalid(name, reason))
    }
}

/// Checks that `v` is finite and in the interval `[lo, hi)`.
pub(crate) fn check_half_open<T: Float>(
    name: &'static str,
    v: T,
    lo: T,
    hi: T,
    reason: &'static str,
) -> Result<(), Error> {
    check_finite(name, v)?;
    if v >= lo && v < hi {
        Ok(())
    } else {
        Err(invalid(name, reason))
    }
}

/// Checks the ratio of the planet radius to the height of the atmosphere (name
/// `"radius_ratio"`): finite, greater than 0 and at most `T::MAX / 4` (so that `2 r + 1` is
/// finite).
pub(crate) fn check_radius_ratio<T: Float>(v: T) -> Result<(), Error> {
    check_positive("radius_ratio", v)?;
    if v <= T::MAX / T::from(4) {
        Ok(())
    } else {
        Err(invalid(
            "radius_ratio",
            "must be at most a quarter of the largest value",
        ))
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (design point C3: a result above
/// the largest value of the type).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(no_value("the result is not a finite value of the type"))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_closed, check_finite, check_half_open, check_positive, check_radius_ratio,
        invalid, no_value, value,
    };
    use crate::float::Float;

    #[test]
    fn checks() {
        assert_eq!(check_finite("m", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("m", f32::NAN),
            Err(Error::InvalidInput { name: "m", .. })
        ));
        assert!(check_finite("m", f64::NEG_INFINITY).is_err());
    }

    #[test]
    fn range_checks() {
        assert_eq!(check_positive("f", 1e-300_f64), Ok(()));
        for bad in [0.0_f64, -1.0, f64::NAN, f64::INFINITY] {
            assert!(check_positive("f", bad).is_err());
        }
        let half_pi = <f32 as Float>::FRAC_PI_2;
        assert_eq!(check_closed("z", half_pi, 0.0, half_pi, "r"), Ok(()));
        assert_eq!(check_closed("z", 0.0, 0.0, half_pi, "r"), Ok(()));
        for bad in [-1e-30_f32, 1.58, f32::NAN] {
            assert!(matches!(
                check_closed("z", bad, 0.0, half_pi, "r"),
                Err(Error::InvalidInput { name: "z", .. })
            ));
        }
        assert!(check_half_open("z", half_pi, 0.0, half_pi, "r").is_err());
        assert_eq!(check_half_open("z", 0.0_f64, 0.0, 1.0, "r"), Ok(()));
        assert!(check_half_open("z", f64::INFINITY, 0.0, f64::INFINITY, "r").is_err());
        assert_eq!(check_radius_ratio(1e38_f64), Ok(()));
        assert!(check_radius_ratio(1e38_f32).is_err());
        assert!(check_radius_ratio(0.0_f64).is_err());
    }

    #[test]
    fn constructors() {
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
        assert_eq!(
            invalid("a", "b"),
            Error::InvalidInput {
                name: "a",
                reason: "b"
            }
        );
        assert_eq!(no_value("c"), Error::NoValue { reason: "c" });
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "zenith",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input zenith: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
