//! The pyo3 module `pyrmathastroobs._native_pyo3`: the exception classes of the package.
//!
//! The classes have the names, bases, fields and status numbers of the classes of
//! `python/pyrmathastroobs/_errors.py` (the ctypes layer). A Rust [`Error`] gets the status code
//! that the C library gives it, and the class that the ctypes layer raises for that status.
//! The public functions are in [`functions`], one f64 and one f32 form each.

mod functions;
mod keep;

use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use ricemath_astro_obs::Error;

/// Full name of the module.
const MODULE: &str = "pyrmathastroobs._native_pyo3";

/// Status kind of an invalid input (`RM_ASTROOBS_INVALID_INPUT`).
const INVALID_INPUT: i32 = 1;
/// Status kind of a missing value (`RM_ASTROOBS_NO_VALUE`).
const NO_VALUE: i32 = 2;
/// Status kind of a caught panic (`RM_ASTROOBS_PANIC`).
const PANIC: i32 = 4;
/// Status kind of an error that this package does not know (`RM_ASTROOBS_UNKNOWN_ERROR`).
const UNKNOWN_ERROR: i32 = 5;

/// Python source of the exception classes: the same names, bases and fields as `_errors.py`.
/// The kind and kind name are those of `rm_astroobs_error_kind` and `rm_astroobs_error_kind_name`.
const ERRORS_SOURCE: &core::ffi::CStr = cr#"
_KIND_NAMES = ("ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error")
_NUMBER_FIELDS = ("expected", "found", "index", "expected_value", "found_value")


class AstroObsError(Exception):
    """A failed call: status code and the details of that call."""

    __module__ = "pyrmathastroobs._native_pyo3"

    def __init__(self, status, name="", reason="", **numbers):
        """Copy the details; a number field that is not given is None."""
        self.status = status
        self.kind = status & 255
        self.kind_name = _KIND_NAMES[self.kind] if self.kind < len(_KIND_NAMES) else "unknown"
        self.name = name
        self.reason = reason
        self.position = (status >> 8) - 1 if status >= 256 else None
        for field in _NUMBER_FIELDS:
            setattr(self, field, numbers.get(field))
        super().__init__(f"{self.kind_name} (status {status}): {self.name}: {self.reason}")


class InvalidInputError(AstroObsError, ValueError):
    """An input is outside its domain."""

    __module__ = "pyrmathastroobs._native_pyo3"


class NoValueError(AstroObsError, ArithmeticError):
    """The inputs are valid but the result does not exist."""

    __module__ = "pyrmathastroobs._native_pyo3"


class NullPointerError(AstroObsError):
    """A required pointer was null."""

    __module__ = "pyrmathastroobs._native_pyo3"


class PanicError(AstroObsError):
    """The library caught a panic."""

    __module__ = "pyrmathastroobs._native_pyo3"


class UnknownError(AstroObsError):
    """A status of a kind that this package does not know."""

    __module__ = "pyrmathastroobs._native_pyo3"


_CLASSES = {
    1: InvalidInputError,
    2: NoValueError,
    3: NullPointerError,
    4: PanicError,
    5: UnknownError,
}


def _class_of(status):
    """The class of a nonzero status code: the class of its kind."""
    return _CLASSES.get(status & 255, UnknownError)
"#;

/// Names that the module takes from [`ERRORS_SOURCE`].
const EXPORTS: [&str; 8] = [
    "AstroObsError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "_CLASSES",
    "_class_of",
];

/// Status code of `kind` for the parameter `name` in `params`; the kind alone if `name` is not
/// there. The same rule as the C library: the kind plus 256 times the parameter position plus 1.
fn at(kind: i32, name: &str, params: &[&str]) -> i32 {
    params
        .iter()
        .position(|p| *p == name)
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}

/// Status code of a core error; `params` are the parameter names of the function.
fn error_code(e: &Error, params: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => at(INVALID_INPUT, name, params),
        Error::NoValue { .. } => NO_VALUE,
        _ => UNKNOWN_ERROR,
    }
}

/// Exception of `status`, with the argument name and the reason.
fn status_error(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyErr {
    let made = py.import(MODULE).and_then(|m| {
        let class = m.getattr("_class_of")?.call1((status,))?;
        class.call1((status, name, reason))
    });
    match made {
        Ok(value) => PyErr::from_value(value),
        Err(e) => e,
    }
}

/// Exception of a core error: the class that the ctypes layer raises for the same status code.
fn to_py_err(py: Python<'_>, e: &Error, params: &[&str]) -> PyErr {
    let (name, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", "unknown error"),
    };
    status_error(py, error_code(e, params), name, reason)
}

/// Parameter names of [`raise_status`].
const CHECK_PARAMS: [&str; 4] = ["p0", "p1", "p2", "p3"];

/// Raise the exception of the status code `status`, for the parity tests.
///
/// A status of kind 1 or 2 is made from a Rust [`Error`] (an invalid input of the parameter at
/// the position of the status, or a missing value) and goes through the error mapping. A status
/// of another kind has no Rust error and raises the class of its kind directly.
///
/// # Errors
///
/// Always: the exception of `status`.
#[pyfunction]
#[pyo3(name = "_raise_status")]
fn raise_status(py: Python<'_>, status: i32) -> PyResult<()> {
    let kind = status & 255;
    let position = usize::try_from((status >> 8) - 1).ok();
    let name = position
        .and_then(|p| CHECK_PARAMS.get(p).copied())
        .unwrap_or("x");
    let error = match kind {
        INVALID_INPUT => Some(Error::InvalidInput {
            name,
            reason: "parity check",
        }),
        NO_VALUE => Some(Error::NoValue {
            reason: "parity check",
        }),
        _ => None,
    };
    Err(match error {
        Some(e) => to_py_err(py, &e, &CHECK_PARAMS),
        None if kind == 0 => PyRuntimeError::new_err("status 0 is not an error"),
        None => status_error(py, status, "", "parity check"),
    })
}

/// The module `pyrmathastroobs._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(feature = "free-threaded", pymodule(name = "_native_pyo3", gil_used = false))]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let errors = PyModule::from_code(
        py,
        ERRORS_SOURCE,
        c"pyrmathastroobs/_native_pyo3_errors.py",
        c"pyrmathastroobs._native_pyo3_errors",
    )?;
    for name in EXPORTS {
        m.add(name, errors.getattr(name)?)?;
    }
    let sys_modules = py.import("sys")?.getattr("modules")?;
    let sys_modules = sys_modules.cast::<PyDict>()?;
    sys_modules
        .del_item("pyrmathastroobs._native_pyo3_errors")
        .ok();
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    functions::add(m)
}
