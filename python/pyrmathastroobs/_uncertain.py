"""Uncertain scalar inputs for the plain functions, without a dependency on any uncertainty package.

A plain call runs first. Only when it meets a value that is not a number (a ctypes ArgumentError
or a TypeError) does this module look for the numeric attributes `nominal` and `std_dev` of the
arguments. The standard deviations go to the C `_propagate` function of the same name, with the
correlations from `covariance` when a value offers it. Each available result is built with the
operators of the caller's type as `value + sum(g[i] * (x[i] - x[i].nominal))`.
"""

import ctypes
import functools
import importlib
import inspect
import numbers
import warnings
from collections.abc import Callable, Mapping, Sequence
from typing import Any

# The note of the C ABI: kind + 256 * (input position + 1); kind 1 near_limit, kind 2 unavailable.
NOTE_NEAR_LIMIT = 1
NOTE_UNAVAILABLE = 2
# Functions that take arrays: not in scope for uncertain values.
BATCH = frozenset(
    {
        "langley_fit",
        "magnitude_total",
        "ozone_cross_section_interpolated",
        "ozone_optical_depth_from_table",
    }
)
# Functions without a `_propagate` export in the C ABI keep their plain behavior.


class NearLimitWarning(UserWarning):
    """An input is within two standard deviations of a limit or a seam of the formula."""


def library() -> ctypes.CDLL:
    """Return the C library; tests replace this function with a double."""
    native = importlib.import_module("._native", __package__)  # lazy: the plain path never loads it

    return native.LIB  # type: ignore[no-any-return]


def _is_number(x: object) -> bool:
    return isinstance(x, numbers.Real) and not isinstance(x, bool)


def is_measured(x: object) -> bool:
    """Return True when x has a numeric `nominal` and a numeric `std_dev`."""
    nominal = getattr(x, "nominal", None)
    deviation = getattr(x, "std_dev", None)
    return _is_number(nominal) and _is_number(deviation)


def unavailable_reason(note: int, names: Sequence[str]) -> str:
    """Printable text of a note."""
    kind, position = note & 255, (note >> 8) - 1
    word = {NOTE_NEAR_LIMIT: "near a limit", NOTE_UNAVAILABLE: "unavailable"}.get(kind, "unknown")
    where = names[position] if 0 <= position < len(names) else "?"
    return f"{word}: input {where}"


def _correlation(measured: list[object]) -> list[float] | None:
    """Row-major correlation from `covariance(other)` of the values, or None for identity."""
    count = len(measured)
    matrix = [1.0 if i == j else 0.0 for i in range(count) for j in range(count)]
    found = False
    for i, a in enumerate(measured):
        cov = getattr(a, "covariance", None)
        if not callable(cov):
            continue
        for j, b in enumerate(measured):
            if i == j:
                continue
            c: Any = cov(b)
            if not _is_number(c) or c == 0:
                continue
            scale = float(a.std_dev) * float(b.std_dev)  # type: ignore[attr-defined]
            if scale > 0:
                matrix[i * count + j] = float(c) / scale
                found = True
    return matrix if found else None


def propagate(name: str, names: Sequence[str], args: Sequence[object]) -> object:
    """Call `rm_astroobs_<name>_propagate` and build the result in the caller's type."""
    _errors = importlib.import_module("._errors", __package__)  # lazy, as in `library`
    detail_class = importlib.import_module("._native", __package__).Detail

    lib = library()
    count = len(args)
    nominals = [float(a.nominal) if is_measured(a) else float(a) for a in args]  # type: ignore[arg-type]
    deviations = [float(a.std_dev) if is_measured(a) else 0.0 for a in args]
    values = (ctypes.c_double * count)(*nominals)
    devs = (ctypes.c_double * count)(*deviations)
    positions = [i for i, a in enumerate(args) if is_measured(a)]
    matrix = _correlation([args[i] for i in positions])
    corr = None
    if matrix is not None:
        # Expand the correlation of the measured inputs to all inputs (plain inputs are exact).
        full = [1.0 if i == j else 0.0 for i in range(count) for j in range(count)]
        for a, i in enumerate(positions):
            for b, j in enumerate(positions):
                full[i * count + j] = matrix[a * len(positions) + b]
        corr = (ctypes.c_double * (count * count))(*full)
    out_value, out_std, out_note = ctypes.c_double(), ctypes.c_double(), ctypes.c_int32()
    grad = (ctypes.c_double * count)()
    detail = Detail()
    function = getattr(lib, f"rm_astroobs_{name}_propagate")
    code = function(
        values,
        devs,
        corr,
        ctypes.byref(out_value),
        ctypes.byref(out_std),
        ctypes.byref(out_note),
        grad,
        ctypes.byref(detail),
    )
    _errors.check(code, detail)
    note = out_note.value
    kind = note & 255
    if kind == NOTE_UNAVAILABLE:
        message = f"{name}: result {unavailable_reason(note, names)}"
        raise _errors.NoValueError(2, _detail_with(detail_class, message))
    if kind == NOTE_NEAR_LIMIT:
        warnings.warn(
            NearLimitWarning(f"{name}: {unavailable_reason(note, names)}"),
            stacklevel=4,
        )
    result = out_value.value
    for i in positions:
        x = args[i]
        result = result + grad[i] * (x - x.nominal)  # type: ignore[attr-defined]
    return result


def _detail_with(detail_type: type, reason: str) -> ctypes.Structure:
    detail = detail_type()
    detail.reason = reason.encode("utf-8")[:127]
    return detail


def _fail_types() -> tuple[type[BaseException], ...]:
    return (TypeError, ctypes.ArgumentError)


def _contains_measured(value: object) -> int | None:
    """Index of the first measured element of a sequence, 0 for a measured scalar, else None."""
    if is_measured(value):
        return 0
    if isinstance(value, Sequence) and not isinstance(value, str | bytes):
        for index, item in enumerate(value):
            if is_measured(item):
                return index
    return None


class _BindError(Exception):
    """The arguments do not fit the signature; the original error stands."""


def _reject_batch(name: str, items: list[tuple[str, object]]) -> None:
    """Raise a TypeError naming the first batch argument that holds a measured element."""
    for key, value in items:
        index = _contains_measured(value)
        if index is not None:
            message = (
                f"{name}: argument {key!r} (element {index}) has an uncertainty; "
                "array and batch arguments accept plain numbers only"
            )
            raise TypeError(message) from None


def _can_propagate(base: str, items: list[tuple[str, object]]) -> bool:
    """Return True when an argument is measured, all are numbers or measured, and C has the function."""
    if not any(is_measured(v) for _, v in items):
        return False
    if not all(_is_number(v) or is_measured(v) for _, v in items):
        return False
    return hasattr(library(), f"rm_astroobs_{base}_propagate")


def _signature(plain: Callable[..., object]) -> inspect.Signature | None:
    try:
        return inspect.signature(plain)
    except (TypeError, ValueError):
        return None


def wrap(plain: Callable[..., object], name: str) -> Callable[..., object]:
    """Return `plain` with the uncertain path after the plain path met a non-number."""
    base = name.removesuffix("_f32")
    batch = base in BATCH
    failures = _fail_types()
    signature = _signature(plain)

    def fallback(
        args: tuple[object, ...], kwargs: dict[str, object], error: BaseException
    ) -> object:
        if signature is None:
            raise error
        try:
            bound = signature.bind(*args, **kwargs)
        except TypeError:
            raise _BindError from None
        items = list(bound.arguments.items())
        if batch:
            _reject_batch(name, items)
            raise error
        if name != base or not _can_propagate(base, items):
            raise error
        return propagate(base, [k for k, _ in items], [v for _, v in items])

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        try:
            return plain(*args, **kwargs)
        except failures as error:
            try:
                return fallback(args, kwargs, error)
            except _BindError:
                raise error from None

    return call


def wrap_all(functions: Mapping[str, Callable[..., object]]) -> dict[str, Callable[..., object]]:
    """Wrap the f64 functions and the batch functions; the f32 lane stays plain."""
    wrapped = {}
    for key, function in functions.items():
        base = key.removesuffix("_f32")
        wrapped[key] = wrap(function, key) if (key == base or base in BATCH) else function
    return wrapped
