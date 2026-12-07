"""Types that the ctypes layer and the pyo3 module share; this module does not load the C library."""

import dataclasses
import enum


class Kind(enum.IntEnum):
    """Kind of a status code: its low byte."""

    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


@dataclasses.dataclass(frozen=True)
class LineFit:
    """Fitted line, magnitude = intercept + slope * airmass."""

    slope: float
    intercept: float


class LibraryNotFoundError(OSError):
    """The C library is in none of the three places."""
