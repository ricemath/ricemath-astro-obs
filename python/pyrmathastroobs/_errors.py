"""Errors of the C library: one class per kind of status code."""

from ._native import LIB, Detail
from ._types import Kind

_NUMBER_FIELDS = (
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
)


class AstroObsError(Exception):
    """A failed call: status code and the detail struct of that call."""

    line: int | None = None
    start: int | None = None
    end: int | None = None

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy the fields of the detail; a number field not marked in `set` is None."""
        self.status = status
        self.kind = LIB.rm_astroobs_error_kind(status)
        self.kind_name = (LIB.rm_astroobs_error_kind_name(status) or b"").decode("ascii")
        self.name = detail.field.decode("utf-8", "replace")
        self.reason = detail.reason.decode("utf-8", "replace")
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, field in _NUMBER_FIELDS:
            setattr(self, field, getattr(detail, field) if detail.set & bit else None)
        super().__init__(f"{self.kind_name} (status {status}): {self.name}: {self.reason}")


class InvalidInputError(AstroObsError, ValueError):
    """An input is outside its domain."""


class NoValueError(AstroObsError, ArithmeticError):
    """The inputs are valid but the result does not exist."""


class NullPointerError(AstroObsError):
    """A required pointer was null."""


class PanicError(AstroObsError):
    """The library caught a panic."""


class UnknownError(AstroObsError):
    """A status of a kind that this package does not know."""


_CLASSES = {
    Kind.INVALID_INPUT: InvalidInputError,
    Kind.NO_VALUE: NoValueError,
    Kind.NULL_POINTER: NullPointerError,
    Kind.PANIC: PanicError,
    Kind.UNKNOWN_ERROR: UnknownError,
}


def check(code: int, detail: Detail) -> None:
    """Raise the error class of a nonzero status code."""
    if code != Kind.OK:
        kind = LIB.rm_astroobs_error_kind(code)
        raise _CLASSES.get(kind, UnknownError)(code, detail)
