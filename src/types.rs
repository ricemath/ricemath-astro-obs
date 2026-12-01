//! The result types of the functions.
//!
//! Design point C5 (`PLAN.md`). The types are plain `Copy` structs with public fields. They are
//! in the seed so that every row and the tests can name them now.

/// A straight line `y = intercept + slope x` fitted by least squares.
///
/// `extinction::langley_fit` gives it for the magnitudes of a star against the airmass: the
/// slope is the extinction coefficient (magnitudes per airmass) and the intercept is the
/// magnitude above the atmosphere (airmass 0).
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
