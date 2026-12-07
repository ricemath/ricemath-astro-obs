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
__all__ = [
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
