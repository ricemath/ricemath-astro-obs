//! The result types of the functions.
//!
//! Design point C5 (`PLAN.md`). The types are plain `Copy` structs with public fields. They are
//! in the seed so that every row and the tests can name them now.

/// A straight line `y = intercept + slope x` fitted by least squares.
///
/// `extinction::langley_fit` gives it for the magnitudes of a star against the airmass: the
/// slope is the extinction coefficient (magnitudes per airmass) and the intercept is the
/// magnitude above the atmosphere (airmass 0).
///
/// Precision and provenance: both fields are in the caller's type `T` (`f32` or `f64`), computed
/// in `T` by `langley_fit`. Written from the least-squares normal equations; no source text was
/// read.
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::LineFit;
/// let fit = LineFit { slope: 0.15_f64, intercept: 10.0 };
/// // Magnitude at airmass 2: intercept + slope * 2 = 10.3 (extinction in mag per airmass).
/// assert!((fit.intercept + fit.slope * 2.0 - 10.3).abs() < 1e-12);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineFit<T> {
    /// The slope `dy / dx`.
    pub slope: T,
    /// The value of the line at `x = 0`.
    pub intercept: T,
}

#[cfg(test)]
mod tests {
    use super::LineFit;

    #[test]
    fn types_are_plain_data() {
        let f = LineFit {
            slope: 0.15_f64,
            intercept: 10.0,
        };
        let copy = f;
        assert_eq!(f, copy);
        let g = LineFit {
            slope: 0.15_f32,
            intercept: 10.0,
        };
        assert_ne!(g.slope, g.intercept);
    }
}
