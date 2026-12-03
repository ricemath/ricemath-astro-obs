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

globals().update(FUNCTIONS)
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
__all__ += list(FUNCTIONS)
