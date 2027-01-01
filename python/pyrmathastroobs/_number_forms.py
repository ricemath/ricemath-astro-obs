"""Type dispatch for the generated number catalogue, with no optional imports."""

import ctypes
import functools
import importlib
import inspect
import math
import sys
from collections.abc import Callable, Mapping, Sequence
from fractions import Fraction
from typing import TYPE_CHECKING, Any, SupportsIndex

from ._number_forms_data import FORMS

if TYPE_CHECKING:
    from ._errors import AstroObsError


class _Ratio(ctypes.Structure):
    """Signed 64-bit fraction passed by value to the C ABI."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))
    num: int
    den: int


def _is_float32(value: object) -> bool:
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _is_array(value: object) -> bool:
    numpy = sys.modules.get("numpy")
    return isinstance(value, Sequence) or (numpy is not None and isinstance(value, numpy.ndarray))


def _selector(key: str, value: object) -> ctypes.c_void_p | ctypes.c_int32:
    if key == "used":
        block = getattr(value, "block_", None)
        return ctypes.c_void_p() if block is None else ctypes.cast(block, ctypes.c_void_p)
    if not isinstance(value, SupportsIndex):
        message = "selector must be an integer"
        raise TypeError(message)
    return ctypes.c_int32(value.__index__())


def _checked_float(value: int | Fraction) -> float:
    converted = float(value)
    if isinstance(value, int) and int(converted) != value:
        message = "integer is not exactly representable in a float"
        raise ValueError(message)
    if isinstance(value, Fraction) and not math.isfinite(converted):
        message = "fraction is outside the float range"
        raise OverflowError(message)
    return converted


def _ratio(value: int | Fraction) -> _Ratio:
    fraction = Fraction(value)
    if not (-(2**63) <= fraction.numerator < 2**63 and fraction.denominator < 2**63):
        message = "fraction does not fit the signed 64-bit C ratio"
        raise OverflowError(message)
    return _Ratio(fraction.numerator, fraction.denominator)


def _native_call(symbol: str, values: list[Any], *, exact: bool, single: bool) -> float | Fraction:
    # Import lazily: plain calls continue through the selected backend.
    errors = importlib.import_module("._errors", __package__)
    native = importlib.import_module("._native", __package__)
    LIB, Detail = native.LIB, native.Detail

    scalar = _Ratio if exact else ctypes.c_float if single else ctypes.c_double
    function = getattr(LIB, symbol)
    function.argtypes = [
        *(
            type(v) if isinstance(v, _Ratio | ctypes.c_int32 | ctypes.c_void_p) else ctypes.c_float
            for v in values
        ),
        ctypes.POINTER(scalar),
        ctypes.POINTER(Detail),
    ]
    function.restype = ctypes.c_int32
    out, detail = scalar(), Detail()
    code = function(*values, ctypes.byref(out), ctypes.byref(detail))
    try:
        errors.check(code, detail)
    except errors.AstroObsError as error:
        _raise_backend_error(error)
    return Fraction(out.num, out.den) if isinstance(out, _Ratio) else out.value


def _raise_backend_error(error: "AstroObsError") -> None:
    package = sys.modules[__name__.rpartition(".")[0]]
    error_type = vars(package).get(type(error).__name__, type(error))
    if error_type is type(error):
        raise error
    fields = ("expected", "found", "index", "expected_value", "found_value")
    numbers = {key: getattr(error, key) for key in fields}
    raise error_type(error.status, error.name, error.reason, **numbers) from None


def _wrap(plain: Callable[..., Any], name: str, *, explicit: bool = False) -> Callable[..., Any]:
    real, single_symbol, ratio_symbol, _integer_symbol, exact = FORMS[name]
    if explicit:
        single_symbol = ratio_symbol = None
    signature = inspect.signature(plain)
    array = name in {
        "langley_fit",
        "magnitude_total",
        "ozone_cross_section_interpolated",
        "ozone_optical_depth_from_table",
    }

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = list(bound.arguments.values())
        numbers = [x for v in values for x in (v if array and _is_array(v) else (v,))]
        if any(isinstance(v, bool) for v in numbers):
            message = "bool is not a real argument"
            raise TypeError(message)
        reals = numbers if array else [v for k, v in bound.arguments.items() if k in real]
        if reals and single_symbol and all(_is_float32(v) for v in reals):
            if array:
                functions = importlib.import_module("._functions", __package__).FUNCTIONS
                return functions[name + "_f32"](*args, **kwargs)
            native = [
                float(v) if k in real else _selector(k, v) for k, v in bound.arguments.items()
            ]
            return _native_call(single_symbol, native, exact=False, single=True)
        if (
            not array
            and reals
            and ratio_symbol
            and all(isinstance(v, int | Fraction) for v in reals)
        ):
            native = [
                _ratio(v) if k in real else _selector(k, v) for k, v in bound.arguments.items()
            ]
            return _native_call(ratio_symbol, native, exact=exact, single=False)
        # Mixed floats and exact values follow the original float call after checked conversion.
        for key, value in bound.arguments.items():
            if array and _is_array(value):
                bound.arguments[key] = [
                    _checked_float(v) if isinstance(v, int | Fraction) else v for v in value
                ]
            elif (array or key in real) and isinstance(value, int | Fraction):
                bound.arguments[key] = _checked_float(value)
        return plain(*bound.args, **bound.kwargs)

    return call


def _wrap_all(functions: Mapping[str, Callable[..., Any]]) -> dict[str, Callable[..., Any]]:
    """Install generated dispatch while keeping the existing public name set."""
    return {
        name: _wrap(function, name.removesuffix("_f32"), explicit=name.endswith("_f32"))
        if name.removesuffix("_f32") in FORMS
        else function
        for name, function in functions.items()
    }
