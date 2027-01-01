"""Binding of ricemath-astro-obs: the pyo3 module when it is present, else the ctypes layer.

See docs/python.md and docs/c-api.md. Both layers have the same functions, signatures and
error classes; `BACKEND` names the layer in use ("pyo3" or "ctypes").
"""

import importlib
from importlib.metadata import PackageNotFoundError
from importlib.metadata import version as _dist_version

from ._types import Kind, LibraryNotFoundError, LineFit

try:
    _backend = importlib.import_module(f"{__name__}._native_pyo3")
except ImportError:
    _backend = None

if _backend is not None:
    AstroObsError = _backend.AstroObsError
    InvalidInputError = _backend.InvalidInputError
    NoValueError = _backend.NoValueError
    NullPointerError = _backend.NullPointerError
    PanicError = _backend.PanicError
    UnknownError = _backend.UnknownError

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
        __version__ = _dist_version("pyrmathastroobs")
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

from ._number_forms import _wrap_all
from ._uncertain import NearLimitWarning, wrap_all

FUNCTIONS = wrap_all(_wrap_all(FUNCTIONS))

# The settings record: at import it reads the file named by RICEMATH_CONFIG and the variables
# RICEMATH_ASTROOBS_* (see docs/python.md). They are attributes of the package, not in `__all__`.
try:
    from ._settings import Settings as Settings
    from ._settings import load_env_file as load_env_file
    from ._settings import settings as settings
    from ._settings import wrap_settings
except LibraryNotFoundError:  # the pyo3 backend without the C library: no settings object
    pass
else:
    FUNCTIONS = wrap_settings(FUNCTIONS)

try:
    from ._batch import BATCH_FUNCTIONS
except (LibraryNotFoundError, AttributeError):  # no C library, or one without the batch calls
    BATCH_FUNCTIONS = {}
else:
    # The batch calls are attributes of the package, not in `FUNCTIONS` or `__all__` (they take
    # buffers, not numbers, so the scalar checks of the export list do not apply).
    globals().update(BATCH_FUNCTIONS)

__all__ = [
    "AstroObsError",
    "InvalidInputError",
    "Kind",
    "LibraryNotFoundError",
    "LineFit",
    "NearLimitWarning",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
]
# The function names come from a table, so they join the export list at run time.
globals().update(FUNCTIONS, __all__=[*__all__, *FUNCTIONS])
