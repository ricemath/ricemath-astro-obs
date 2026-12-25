# pyrmathastroobs: notes for Python users

## Number types

Each scalar input accepts a Python `float` or `int`.
Each scalar result is a Python `float`.

```python
import pyrmathastroobs as astro

assert astro.magnitude_sum(10, 10) == astro.magnitude_sum(10.0, 10.0)
assert type(astro.magnitude_sum(10, 10)) is float
```

## The f32 forms

Each function has a second form with the suffix `_f32`, for example `airmass_spherical_f32`.
This form rounds the inputs to f32 and calculates in f32.
It returns the f32 result as a Python `float`.

```python
import pyrmathastroobs as astro

print(astro.airmass_spherical(1.2, 758.0))
print(astro.airmass_spherical_f32(1.2, 758.0))
```

## Sequences and buffers

`langley_fit` takes two sequences, and `magnitude_total` takes one sequence.
You can give a list, a tuple, an `array.array` or a `memoryview`.
The pyo3 module reads a buffer of the matching item type directly.
It converts other items one by one.
These functions do not return an array.
The package does not need NumPy.

```python
import array

import pyrmathastroobs as astro

total = astro.magnitude_total([10.0, 11.0])
assert astro.magnitude_total((10.0, 11.0)) == total
assert astro.magnitude_total(array.array("d", [10.0, 11.0])) == total
assert astro.magnitude_total(memoryview(array.array("d", [10.0, 11.0]))) == total
```

## NaN and infinity

A NaN or infinite input raises `InvalidInputError`.

```python
import pyrmathastroobs as astro

try:
    astro.airmass_plane_parallel(float("nan"))
except astro.InvalidInputError as error:
    print(error.name, error.reason)
```

## Exceptions

A failed calculation raises a subclass of `AstroObsError`.

| Exception | Also a subclass of | Rust error | C status kind |
|---|---|---|---|
| `InvalidInputError` | `ValueError` | `Error::InvalidInput` | 1 |
| `NoValueError` | `ArithmeticError` | `Error::NoValue` | 2 |
| `NullPointerError` | none | none | 3 |
| `PanicError` | none | none (a caught panic) | 4 |
| `UnknownError` | none | another `Error` | 5 |

The `kind` field holds the status kind, and `Kind` names the values.
For a bad parameter, `position` is its index from zero.
The `status` field is then `kind + 256 * (position + 1)`.
A missing argument raises `TypeError`, not `AstroObsError`.

```python
import pyrmathastroobs as astro

try:
    astro.distance_modulus(-1.0)
except ValueError as error:
    assert error.kind == astro.Kind.INVALID_INPUT
    assert error.status == error.kind + 256 * (error.position + 1)
    print(error)
```

## Keyword arguments and defaults

You can give each argument by position or by name.
No parameter has a default value.

```python
import pyrmathastroobs as astro

value = astro.observed_magnitude(magnitude=12.0, coefficient=0.2, airmass=1.5)
assert value == astro.observed_magnitude(12.0, 0.2, 1.5)
```

## Threads and the GIL

The pyo3 module releases the GIL while it calculates.
It converts the inputs before it releases the GIL.
The ctypes layer also releases the GIL during a call to the C library.
The C library keeps no state.

## pyo3 module or ctypes layer

The package uses the compiled pyo3 module when it can import it.
If it cannot, it uses the ctypes layer.
The ctypes layer needs the [C library](python-install.md#use-a-self-built-c-library).
Both have the same function names and error classes.
`BACKEND` tells you which one is in use: `"pyo3"` or `"ctypes"`.

```python
import pyrmathastroobs as astro

print(astro.BACKEND)
```

## Version

With the pyo3 module, `__version__` is the version of the installed distribution.
It is `"unknown"` when Python finds no installed distribution.
With the ctypes layer, `__version__` is the version of the C library.

## Differences from the Rust API

- All functions are in the package itself. The Rust crate puts them in modules such as `airmass`.
- A Rust function returns a `Result`. A Python function returns the value or raises an exception.
- Rust selects f32 or f64 by type. Python selects f32 by the `_f32` name.
- A Rust slice input is a Python sequence or buffer.
- The function names and units stay the same. Angles are radians.

## Line fit result

`langley_fit` returns a `LineFit` with the fields `slope` and `intercept`.
`LineFit` is a frozen dataclass, not a tuple, so you cannot unpack it.

```python
import pyrmathastroobs as astro

fit = astro.langley_fit([1.0, 2.0, 3.0], [10.2, 10.4, 10.6])
print(fit.slope, fit.intercept)
```

## Source package and free-threaded Python

The source package is built with `maturin sdist`; it holds the Rust sources of the library, `capi/` and `python/pyo3/`, and no built file. The pyo3 module links the `capi` crate and keeps every exported C function in its own file (`python/pyo3/src/keep.rs`, written by `tools/gen_keep.py`), so the ctypes layer loads that file as its last choice when no separate C library exists. Free-threaded wheels (3.14t) use `--no-default-features --features free-threaded`, which declares the module with `gil_used = false`; the abi3 wheels cannot serve that build.
