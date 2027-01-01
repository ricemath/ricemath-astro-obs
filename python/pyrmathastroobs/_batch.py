"""Batch calls: one plain function over the rows of a table, through the C library.

Each input is any buffer of doubles (`array.array("d")`, a numpy array, a `memoryview`). The call
returns an `array.array("d")`, or fills `out` when it is given (a writable buffer of doubles with
the same length). An element with an invalid input is NaN in the result and the call raises the
error of the plain function, with `index` set to the first such element.
"""

import ctypes
import sys
from array import array
from collections.abc import Callable
from itertools import starmap
from typing import Any

from ._errors import check
from ._native import LIB, Detail

_INPUTS = {
    "airmass_plane_parallel_batch": ("zenith",),
    "observed_magnitude_batch": ("magnitude", "coefficient", "airmass"),
    "signal_to_noise_batch": (
        "source_rate",
        "sky_rate",
        "dark_rate",
        "read_noise",
        "pixels",
        "exposure",
    ),
}


def _doubles(buffer: object, name: str) -> memoryview:
    view = memoryview(buffer)  # type: ignore[call-overload]
    native = "<d" if sys.byteorder == "little" else ">d"
    if view.format not in {"d", "=d", native} or view.ndim != 1:
        message = f"{name} must be a one-dimensional native buffer of doubles"
        raise TypeError(message)
    return view


def _address(view: memoryview, *, writable: bool) -> ctypes.Array[ctypes.c_double]:
    kind = ctypes.c_double * len(view)
    if writable:
        # C writes to aligned storage even if the caller buffer starts at an unaligned byte.
        return kind()
    # An output buffer can also be an input; copying prevents overlapping Rust slices.
    return kind.from_buffer_copy(view.tobytes())


def _make(name: str, inputs: tuple[str, ...]) -> Callable[..., Any]:
    function = getattr(LIB, f"rm_astroobs_{name}")
    pointer = ctypes.POINTER(ctypes.c_double)
    function.argtypes = [pointer] * len(inputs) + [
        ctypes.c_size_t,
        pointer,
        ctypes.POINTER(Detail),
    ]
    function.restype = ctypes.c_int32

    def call(*args: object, out: object = None) -> object:
        if len(args) != len(inputs):
            message = f"{name} takes {len(inputs)} inputs: {', '.join(inputs)}"
            raise TypeError(message)
        views = list(starmap(_doubles, zip(args, inputs, strict=True)))
        size = len(views[0])
        if any(len(v) != size for v in views):
            message = "the inputs must have the same length"
            raise ValueError(message)
        if out is None:
            result = array("d", bytes(8 * size))
            target = memoryview(result)
        else:
            result = out  # type: ignore[assignment]
            target = _doubles(out, "out")
            if len(target) != size or target.readonly:
                message = "out must be writable and have the length of the inputs"
                raise ValueError(message)
        arrays = [_address(v, writable=False) for v in views]
        destination = _address(target, writable=True)
        detail = Detail()
        code = function(
            *[ctypes.cast(a, pointer) for a in arrays],
            size,
            ctypes.cast(destination, pointer),
            ctypes.byref(detail),
        )
        if target.c_contiguous:
            target.cast("B")[:] = memoryview(destination).cast("B")
        else:
            for index, value in enumerate(destination):
                target[index] = value
        check(code, detail)
        return result

    call.__name__ = name
    return call


BATCH_FUNCTIONS: dict[str, Callable[..., Any]] = {
    name: _make(name, inputs) for name, inputs in _INPUTS.items()
}
