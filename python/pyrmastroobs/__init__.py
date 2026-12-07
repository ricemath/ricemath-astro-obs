"""Binding of ricemath-astro-obs: the pyo3 module when it is present, else the ctypes layer.

See docs/python.md and docs/c-api.md. Both layers have the same functions, signatures and
error classes; `BACKEND` names the layer in use ("pyo3" or "ctypes").
"""

from ._types import Kind, LibraryNotFoundError, LineFit

try:
    from . import _native_pyo3 as _backend
except ImportError:
    _backend = None

if _backend is not None:
    from ._native_pyo3 import (
        AstroObsError,
        InvalidInputError,
        NoValueError,
        NullPointerError,
        PanicError,
        UnknownError,
    )

    BACKEND = "pyo3"
    # The function names are those of the ctypes table; each one exists in the pyo3 module.
    FUNCTIONS = {
        name: getattr(_backend, name)
        for name in dir(_backend)
        if not name.startswith("_")
        and callable(getattr(_backend, name))
        and not isinstance(getattr(_backend, name), type)
    }
    try:
        from importlib.metadata import PackageNotFoundError
        from importlib.metadata import version as _dist_version

        __version__ = _dist_version("pyrmastroobs")
    except PackageNotFoundError:
        __version__ = "unknown"
else:
    from ._errors import (
        AstroObsError,
        InvalidInputError,
        NoValueError,
        NullPointerError,
        PanicError,
        UnknownError,
    )
    from ._functions import FUNCTIONS
    from ._native import version

    BACKEND = "ctypes"
    __version__ = version()

__all__ = [
    "BACKEND",
    "AstroObsError",
    "InvalidInputError",
    "Kind",
    "LibraryNotFoundError",
    "LineFit",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
]
# The function names come from a table, so they join the export list at run time.
globals().update(FUNCTIONS, __all__=[*__all__, *FUNCTIONS])
