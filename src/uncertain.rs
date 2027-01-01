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
//!
//! `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable`, `Field` and `Fraction` are the shared types of
//! `ricemath-core` (alias `num_core`), so a measured value goes between the ricemath libraries with no conversion.

use core::fmt;

use crate::error::Error;

pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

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

impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(e: num_core::measured::UncertainError) -> Self {
        match e {
            num_core::measured::UncertainError::BadStdDev { input } => Self::BadStdDev { input },
            num_core::measured::UncertainError::BadCorrelation { reason } => {
                Self::BadCorrelation { reason }
            }
            num_core::measured::UncertainError::Unavailable(u) => Self::Unavailable(u),
            _ => Self::BadStdDev { input: "" },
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

/// The correlation of inputs `i` and `j`: the matrix cell, or the identity when there is none.
fn correlation_at<const N: usize>(correlation: Option<&[[f64; N]; N]>, i: usize, j: usize) -> f64 {
    match correlation {
        Some(r) => cell(r, i, j),
        None if i == j => 1.0,
        None => 0.0,
    }
}

/// The combined standard deviation `sqrt(sum g_i g_j s_i s_j r_ij)`, summed in index order.
/// A term with a zero deviation or a zero correlation adds nothing and is skipped. When the plain
/// sum overflows, the result is `m * sqrt(sum (g_i s_i / m)(g_j s_j / m) r_ij)` with `m` the largest
/// `|g_i s_i|`, so that no product overflows. When `m` is not finite the non-finite result is
/// returned for the caller to report.
fn combined_sd<const N: usize>(
    gradient: &[f64; N],
    std_dev: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
) -> f64 {
    let mut var = 0.0_f64;
    for (i, (gi, si)) in gradient.iter().zip(std_dev.iter()).enumerate() {
        for (j, (gj, sj)) in gradient.iter().zip(std_dev.iter()).enumerate() {
            let r = correlation_at(correlation, i, j);
            if *si == 0.0 || *sj == 0.0 || r == 0.0 {
                continue;
            }
            var += gi * gj * si * sj * r;
        }
    }
    if var.is_finite() {
        return libm::sqrt(var.max(0.0));
    }
    let mut m = 0.0_f64;
    for (g, s) in gradient.iter().zip(std_dev.iter()) {
        let t = libm::fabs(g * s);
        if t > m {
            m = t;
        }
    }
    if !m.is_finite() {
        return libm::sqrt(var);
    }
    let mut scaled = 0.0_f64;
    for (i, (gi, si)) in gradient.iter().zip(std_dev.iter()).enumerate() {
        for (j, (gj, sj)) in gradient.iter().zip(std_dev.iter()).enumerate() {
            let r = correlation_at(correlation, i, j);
            if *si == 0.0 || *sj == 0.0 || r == 0.0 {
                continue;
            }
            scaled += (gi * si / m) * (gj * sj / m) * r;
        }
    }
    m * libm::sqrt(scaled.max(0.0))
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
    let sd = combined_sd(&gradient, &std_dev, correlation);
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

/// Derivative handling and additional warnings for a propagated result.
#[derive(Clone, Copy)]
pub(crate) struct PropagationPolicy<'a, const N: usize> {
    pub(crate) reasons: &'a [&'static str; N],
    pub(crate) tolerant: bool,
    pub(crate) extra: Option<&'static str>,
}

/// The shared end of a `_u` or `_propagate` call of the functions with a seam or a point without a
/// single slope. With `tolerant` (the `_u` forms) a derivative that is not finite is not used when
/// its input is exact; with a standard deviation above 0 it makes the output unavailable, with a
/// reason that names the input. `extra` names an input for a `near_limit` warning that the limits
/// of the inputs do not show.
pub(crate) fn propagate_with<const N: usize>(
    limits: &[Limit; N],
    policy: PropagationPolicy<'_, N>,
    x: f64,
    gradient: [f64; N],
    value: [f64; N],
    std_dev: [f64; N],
    correlation: Option<&[[f64; N]; N]>,
) -> Result<Propagated<f64, N>, UncertainError> {
    let PropagationPolicy {
        reasons,
        tolerant,
        extra,
    } = policy;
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

/// Rounds an `f64` standard deviation once to `f32`; the value is the plain `f32` result.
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
                Measured::new(1.0, s).map_err(UncertainError::from),
                Err(UncertainError::BadStdDev { input: "" })
            );
        }
        assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    }
}

#[cfg(test)]
mod overflow_tests {
    use super::{Limit, propagate};

    const OPEN: [Limit; 2] = [
        Limit {
            name: "a",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
        Limit {
            name: "b",
            lo: f64::NEG_INFINITY,
            hi: f64::INFINITY,
        },
    ];

    #[test]
    fn zero_deviation_with_a_huge_slope_keeps_the_other_term() {
        let p = propagate(&OPEN, 0.0, [1e200, 1.0], [1.0, 1.0], [0.0, 1.0], None).unwrap();
        assert_eq!(p.output.std_dev, 1.0);
    }

    #[test]
    fn two_huge_slopes_with_negative_correlation_give_the_true_value() {
        let r = [[1.0, -0.5], [-0.5, 1.0]];
        let p = propagate(&OPEN, 0.0, [1e200, 1e200], [1.0, 1.0], [1.0, 1.0], Some(&r)).unwrap();
        assert!((p.output.std_dev - 1e200).abs() <= 1e185);
        assert_ne!(p.output.std_dev, 0.0);
    }

    #[test]
    fn ordinary_case_is_unchanged() {
        let p = propagate(&OPEN, 0.0, [2.0, 3.0], [1.0, 1.0], [0.5, 0.25], None).unwrap();
        assert_eq!(p.output.std_dev, 1.25);
    }
}
