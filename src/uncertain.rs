//! Numbers with an uncertainty: the types of the `_u` and `_propagate` calls.
//!
//! A caller who does not need uncertainty never meets this module: the plain calls do not change.
//! A measured number is a value and a standard deviation (`Measured`). A `_u` function takes one
//! `Measured` for each real input, in the order of the plain function, and returns the plain value
//! with its standard deviation. The standard deviation comes from the exact partial derivatives:
//! variance = sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`, with r the identity when no
//! correlation matrix is given.
//!
//! A nominal value within 2 standard deviations of a limit of an input gives the full result and a
//! `near_limit` warning that names the input. A nominal value outside the range is an error, as in
//! the plain call. The `f32` forms calculate the derivatives in `f64`; the value is the plain `f32`
//! result.

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// One measured number: a value and its standard deviation (same unit as the value).
///
/// Usage: build it with [`Measured::new`] (checks the standard deviation) or [`Measured::exact`].
///
/// # Examples
///
/// ```
/// use ricemath_astro_obs::uncertain::Measured;
/// let m = Measured::new(1.5_f64, 0.1).unwrap();
/// assert_eq!(m.value(), 1.5);
/// assert!(Measured::new(1.5_f64, -0.1).is_err());
/// ```
///
/// See also: [`Uncertain`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A pair that the caller has checked (a `const` for the defaults of `settings`).
    pub(crate) const fn from_parts(value: T, std_dev: T) -> Self {
        Self { value, std_dev }
    }

    /// Checks that `std_dev` is not negative, infinite or NaN. The value is not checked here: the
    /// function that receives it checks the range, as the plain call does.
    ///
    /// # Usage
    ///
    /// Use to make one measured input of a `_u` function. `std_dev` has the unit of `value`.
    ///
    /// # Errors
    ///
    /// Returns [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::uncertain::Measured;
    /// assert!(Measured::new(1.5_f64, 0.1).is_ok());
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::exact`].
    /// # References
    /// - Method: `docs/methods/uncertain.md#measurednew` (kind: definition).
    /// - No source text was read for this function.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number: the standard deviation is 0.
    ///
    /// # Usage
    ///
    /// Use for an input that has no uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`].
    /// # References
    /// - Method: `docs/methods/uncertain.md#measuredexact` (kind: definition).
    /// - No source text was read for this function.
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The nominal value.
    ///
    /// # Usage
    ///
    /// Reads the value that was given to the constructor.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::std_dev`].
    /// # References
    /// - Method: `docs/methods/uncertain.md#measuredvalue` (kind: definition).
    /// - No source text was read for this function.
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Reads the standard deviation that was given to the constructor.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::uncertain::Measured;
    /// assert_eq!(Measured::new(1.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::value`].
    /// # References
    /// - Method: `docs/methods/uncertain.md#measuredstd_dev` (kind: definition).
    /// - No source text was read for this function.
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value +/- 2 standard deviations leaves the range of an input.
    NearLimit,
}

/// A warning that names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind of the warning.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}

/// A result with its standard deviation and an optional warning.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value; the same bits as the plain result.
    pub value: T,
    /// The standard deviation of the value.
    pub std_dev: T,
    /// A `near_limit` warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        match self.warning {
            Some(w) => write!(f, " (warning: {w})"),
            None => Ok(()),
        }
    }
}

/// An output that has no correct standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error of the uncertain calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The input; empty when unknown.
        input: &'static str,
    },
    /// The correlation matrix is not symmetric, has a diagonal other than 1, or is not positive
    /// semidefinite.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gives an error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output: the output and the full gradient (the
/// partial derivative of the output with respect to each input, also of an exact input).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivatives, in the order of the inputs.
    pub gradient: [T; N],
}

/// The range of one input; an infinite bound is no limit.
pub(crate) struct Limit {
    pub(crate) name: &'static str,
    pub(crate) lo: f64,
    pub(crate) hi: f64,
}

const TOL: f64 = 1e-12;

/// One matrix cell; an index outside the matrix reads as NaN, which no check accepts.
fn cell<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(f64::NAN)
}

fn set_cell<const N: usize>(m: &mut [[f64; N]; N], i: usize, j: usize, v: f64) {
    if let Some(c) = m.get_mut(i).and_then(|row| row.get_mut(j)) {
        *c = v;
    }
}

fn exactly_equal(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) == Some(core::cmp::Ordering::Equal)
}

fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        if !exactly_equal(cell(r, i, i), 1.0) {
            return bad("has a diagonal other than 1");
        }
        for j in 0..i {
            let x = cell(r, i, j);
            if !x.is_finite() || !exactly_equal(x, cell(r, j, i)) {
                return bad("is not symmetric");
            }
            if x.abs() > 1.0 + TOL {
                return bad("is not positive semidefinite");
            }
        }
    }
    // Cholesky with a tolerance: a zero pivot needs a zero column below it.
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = cell(r, j, j);
        for k in 0..j {
            d -= cell(&l, j, k) * cell(&l, j, k);
        }
        if d < -TOL {
            return bad("is not positive semidefinite");
        }
        let pivot = if d > TOL { libm::sqrt(d) } else { 0.0 };
        set_cell(&mut l, j, j, pivot);
        for i in (j + 1)..N {
            let mut s = cell(r, i, j);
            for k in 0..j {
                s -= cell(&l, i, k) * cell(&l, j, k);
            }
            if pivot > 0.0 {
                set_cell(&mut l, i, j, s / pivot);
            } else if s.abs() > 1e-9 {
                return bad("is not positive semidefinite");
            }
        }
    }
    Ok(())
}

/// Builds the result of one output: checks the standard deviations and the correlation matrix,
/// adds the `near_limit` warning and the standard deviation from the full gradient.
pub(crate) fn propagate<const N: usize>(
    limits: &[Limit; N],
    x: f64,
    gradient: [f64; N],
    value: [f64; N],
    std_dev: [f64; N],
    correlation: Option<&[[f64; N]; N]>,
) -> Result<Propagated<f64, N>, UncertainError> {
    for (s, lim) in std_dev.iter().zip(limits.iter()) {
        if !(s.is_finite() && *s >= 0.0) {
            return Err(UncertainError::BadStdDev { input: lim.name });
        }
    }
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    if gradient.iter().any(|g| !g.is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "a derivative is not finite",
        }));
    }
    let mut var = 0.0_f64;
    for (i, (gi, si)) in gradient.iter().zip(std_dev.iter()).enumerate() {
        for (j, (gj, sj)) in gradient.iter().zip(std_dev.iter()).enumerate() {
            let r = match correlation {
                Some(r) => cell(r, i, j),
                None if i == j => 1.0,
                None => 0.0,
            };
            var += gi * gj * si * sj * r;
        }
    }
    let sd = libm::sqrt(var.max(0.0));
    if !sd.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite",
        }));
    }
    let mut warning = None;
    for ((v, s), lim) in value.iter().zip(std_dev.iter()).zip(limits.iter()) {
        if v - 2.0 * s < lim.lo || v + 2.0 * s > lim.hi {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: lim.name,
            });
            break;
        }
    }
    Ok(Propagated {
        output: Uncertain {
            value: x,
            std_dev: sd,
            warning,
        },
        gradient,
    })
}

/// Rounds an `f64` standard deviation once to `f32`; the value is the plain `f32` result.
/// The shared end of a `_u` or `_propagate` call of the functions with a seam or a point without a
/// single slope. With `tolerant` (the `_u` forms) a derivative that is not finite is not used when
/// its input is exact; with a standard deviation above 0 it makes the output unavailable, with a
/// reason that names the input. `extra` names an input for a `near_limit` warning that the limits
/// of the inputs do not show.
#[expect(
    clippy::too_many_arguments,
    reason = "kept: one shared end for all the uncertain forms; a parameter struct would change every caller outside this row; each argument is a distinct part of the call"
)]
pub(crate) fn propagate_with<const N: usize>(
    limits: &[Limit; N],
    reasons: &[&'static str; N],
    x: f64,
    gradient: [f64; N],
    value: [f64; N],
    std_dev: [f64; N],
    correlation: Option<&[[f64; N]; N]>,
    tolerant: bool,
    extra: Option<&'static str>,
) -> Result<Propagated<f64, N>, UncertainError> {
    let mut g = gradient;
    if tolerant && std_dev.iter().all(|s| s.is_finite() && *s >= 0.0) {
        for ((gi, s), reason) in g.iter_mut().zip(std_dev.iter()).zip(reasons.iter()) {
            if !gi.is_finite() {
                if *s > 0.0 {
                    return Err(UncertainError::Unavailable(Unavailable { reason }));
                }
                *gi = 0.0;
            }
        }
    }
    let mut p = propagate(limits, x, g, value, std_dev, correlation)?;
    if p.output.warning.is_none() {
        if let Some(input) = extra {
            p.output.warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input,
            });
        }
    }
    Ok(p)
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "kept: the one rounding of an f64 result to f32 is the intent and no checked conversion rounds the same way"
)]
pub(crate) fn narrow(x: f32, p: Uncertain<f64>) -> Result<Uncertain<f32>, UncertainError> {
    let std_dev = p.std_dev as f32;
    if !std_dev.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite in f32",
        }));
    }
    Ok(Uncertain {
        value: x,
        std_dev,
        warning: p.warning,
    })
}

#[cfg(test)]
mod tests {
    use super::{Measured, UncertainError};

    #[test]
    fn measured_checks_std_dev() {
        for s in [-1.0_f64, f64::INFINITY, f64::NAN] {
            assert_eq!(
                Measured::new(1.0, s),
                Err(UncertainError::BadStdDev { input: "" })
            );
        }
        assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    }
}
