"""Batch calls: one plain function over the rows of a table, through the C library.

Each input is any buffer of doubles (`array.array("d")`, a numpy array, a `memoryview`). The call
returns an `array.array("d")`, or fills `out` when it is given (a writable buffer of doubles with
the same length). An element with an invalid input is NaN in the result and the call raises the
error of the plain function, with `index` set to the first such element.
"""

import ctypes
from array import array
from collections.abc import Callable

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
    if view.format not in {"d", "=d", "<d", ">d"} or view.ndim != 1 or not view.c_contiguous:
        message = f"{name} must be a one-dimensional contiguous buffer of doubles"
        raise TypeError(message)
    return view


def _address(view: memoryview, *, writable: bool) -> ctypes.Array[ctypes.c_double]:
    kind = ctypes.c_double * len(view)
    if writable:
        return kind.from_buffer(view)
    return kind.from_buffer_copy(view) if view.readonly else kind.from_buffer(view)


def _make(name: str, inputs: tuple[str, ...]) -> Callable[..., array]:
    function = getattr(LIB, f"rm_astroobs_{name}")
    pointer = ctypes.POINTER(ctypes.c_double)
    function.argtypes = [pointer] * len(inputs) + [
        ctypes.c_size_t,
        pointer,
        ctypes.POINTER(Detail),
    ]
    function.restype = ctypes.c_int32

    def call(*args: object, out: object = None) -> array:
        if len(args) != len(inputs):
            message = f"{name} takes {len(inputs)} inputs: {', '.join(inputs)}"
            raise TypeError(message)
        views = [_doubles(a, n) for a, n in zip(args, inputs, strict=True)]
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
        check(code, detail)
        return result

    call.__name__ = call.__qualname__ = name
    call.__doc__ = f"C function rm_astroobs_{name}; inputs: {', '.join(inputs)}; see docs/c-api.md."
    return call


BATCH_FUNCTIONS: dict[str, Callable[..., array]] = {
    name: _make(name, inputs) for name, inputs in _INPUTS.items()
}
