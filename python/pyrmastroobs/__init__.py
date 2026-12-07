"""Pure-Python ctypes binding of the ricemath-astro-obs C library; see docs/c-api.md."""

from ._errors import (
    AstroObsError,
    InvalidInputError,
    Kind,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)
from ._functions import FUNCTIONS, LineFit
from ._native import LibraryNotFoundError, version

__version__ = version()
# The function names come from a table, so the export list is built at run time.
_NAMES = [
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
globals().update(FUNCTIONS, __all__=[*_NAMES, *FUNCTIONS])
