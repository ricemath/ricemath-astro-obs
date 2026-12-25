"""The settings record of the C library, with its config text read from a file and the environment.

Python reads files and environment variables only. The text goes to the parser of the C library
(`rm_astroobs_settings_apply_yaml`, `_apply_env_text`, `_apply_env_var`); Python has no parser.
The order of the layers is: defaults, file (`RICEMATH_CONFIG`), environment
(`RICEMATH_ASTROOBS_*`), program (attributes and `apply_*` calls), argument (`settings=`).
"""

import ctypes
import functools
import inspect
import os
from collections.abc import Callable, Mapping
from pathlib import Path
from typing import Self

from ._errors import InvalidInputError, check
from ._native import LIB, Detail

CONFIG_ENV = "RICEMATH_CONFIG"
PREFIX = "RICEMATH_ASTROOBS_"
_C = ctypes


class _KeyInfo(_C.Structure):
    """Mirror of rm_astroobs_key_info."""

    _fields_ = (
        ("kind", _C.c_uint32),
        ("default_value", _C.c_double),
        ("min", _C.c_double),
        ("max", _C.c_double),
        ("key", _C.c_char * 32),
        ("default_name", _C.c_char * 32),
        ("unit", _C.c_char * 128),
        ("citation", _C.c_char * 128),
        ("locator", _C.c_char * 128),
        ("text", _C.c_char * 128),
    )


def _declare() -> None:
    """Set the argument and result types of the settings calls."""
    p, s, t, d = _C.c_void_p, _C.c_size_t, _C.c_char_p, _C.POINTER(Detail)
    table = {
        "default": [p, d],
        "get": [p, t, _C.POINTER(_C.c_double), d],
        "set": [p, t, _C.c_double, d],
        "set_named": [p, t, t, d],
        "get_named": [p, t, _C.c_char_p, s, _C.POINTER(s), d],
        "apply_yaml": [p, t, _C.POINTER(s), d],
        "apply_env_text": [p, t, _C.POINTER(s), d],
        "apply_env_var": [p, t, t, _C.POINTER(_C.c_int32), d],
        "write_yaml": [p, _C.c_char_p, s, _C.POINTER(s), d],
        "fingerprint": [p, _C.POINTER(_C.c_uint64), d],
        "validate": [p, d],
        "info": [s, _C.POINTER(_KeyInfo), d],
    }
    for name, types in table.items():
        function = getattr(LIB, f"rm_astroobs_settings_{name}")
        function.argtypes = types
        function.restype = _C.c_int32
    for name in ("size", "align", "key_count"):
        function = getattr(LIB, f"rm_astroobs_settings_{name}")
        function.argtypes = []
        function.restype = s


_declare()
_SIZE = LIB.rm_astroobs_settings_size()
_WORDS = -(-_SIZE // 8)
if LIB.rm_astroobs_settings_align() > 8:  # pragma: no cover - the block is 8-byte aligned
    message = "the settings block needs an alignment above 8 bytes"
    raise ImportError(message)


def _call(function: Callable[..., int], *args: object) -> None:
    """Call a settings function with a detail struct; a config error carries line and range."""
    detail = Detail()
    code = function(*args, _C.byref(detail))
    try:
        check(code, detail)
    except InvalidInputError as error:
        if detail.set & 4:
            error.line, error.start, error.end = detail.index, detail.expected, detail.found
        raise


def _keys() -> list[dict[str, object]]:
    """Read the table of keys of the C library."""
    rows = []
    for index in range(LIB.rm_astroobs_settings_key_count()):
        info = _KeyInfo()
        _call(LIB.rm_astroobs_settings_info, index, _C.byref(info))
        rows.append(
            {
                "key": info.key.decode(),
                "is_set": bool(info.kind),
                "default": info.default_value,
                "default_name": info.default_name.decode(),
                "unit": info.unit.decode(),
                "citation": info.citation.decode(),
                "locator": info.locator.decode(),
                "text": info.text.decode(),
                "min": info.min,
                "max": info.max,
            }
        )
    return rows


KEYS = _keys()
_BY_KEY = {row["key"]: row for row in KEYS}


def _attribute(key: str) -> str:
    return key.replace(".", "_")


class Settings:
    """The settings of the library: one attribute for each key, and config text.

    The attributes are named as the keys, with a dot written as an underscore
    (`dust_curve_r_v`). A key with a standard deviation has a second attribute with the ending
    `_sd`. A set key (`dust_curve`, `air_index`, `velocity_convention`) holds a name.
    """

    def __init__(self) -> None:
        self._block = (_C.c_uint64 * _WORDS)()
        _call(LIB.rm_astroobs_settings_default, self._block)
        self._source: dict[str, str] = {}

    # --- keys -------------------------------------------------------------------------------
    def get(self, key: str) -> float | str:
        """Value of a key; a key ending in `_sd` gives the standard deviation."""
        row = _BY_KEY.get(key)
        if row is not None and row["is_set"]:
            buffer = _C.create_string_buffer(64)
            length = _C.c_size_t()
            _call(
                LIB.rm_astroobs_settings_get_named,
                self._block,
                key.encode(),
                buffer,
                64,
                _C.byref(length),
            )
            return buffer.value.decode()
        out = _C.c_double()
        _call(LIB.rm_astroobs_settings_get, self._block, key.encode(), _C.byref(out))
        return out.value

    def set(self, key: str, value: float | str, *, source: str = "program") -> None:
        """Set a number (a key ending in `_sd` sets the standard deviation) or a set name."""
        before = self._values()
        if isinstance(value, str):
            _call(LIB.rm_astroobs_settings_set_named, self._block, key.encode(), value.encode())
        else:
            _call(LIB.rm_astroobs_settings_set, self._block, key.encode(), float(value))
        self._mark(before, source)

    def _values(self) -> dict[str, float | str]:
        values: dict[str, float | str] = {}
        for row in KEYS:
            key = str(row["key"])
            values[key] = self.get(key)
            if not row["is_set"] and key in _WITH_SD:
                values[key + "_sd"] = self.get(key + "_sd")
        return values

    def _mark(self, before: Mapping[str, float | str], source: str) -> None:
        """Mark each key whose value changed with the layer that changed it."""
        after = self._values()
        for name, value in after.items():
            if before[name] != value:
                self._source[name.removesuffix("_sd")] = source

    # --- config text ------------------------------------------------------------------------
    def apply_yaml(self, text: str, *, source: str = "program") -> int:
        """Apply `.yml` text; return the number of entries. A refused text changes nothing."""
        return self._apply(LIB.rm_astroobs_settings_apply_yaml, text, source)

    def apply_env_text(self, text: str, *, source: str = "program") -> int:
        """Apply `.env` text (lines `RICEMATH_ASTROOBS_KEY=value`)."""
        return self._apply(LIB.rm_astroobs_settings_apply_env_text, text, source)

    def apply_env_var(self, name: str, value: str, *, source: str = "program") -> bool:
        """Apply one variable; False when the name has no prefix `RICEMATH_ASTROOBS_`."""
        before = self._values()
        hit = _C.c_int32()
        _call(
            LIB.rm_astroobs_settings_apply_env_var,
            self._block,
            name.encode(),
            value.encode(),
            _C.byref(hit),
        )
        self._mark(before, source)
        return bool(hit.value)

    def _apply(self, function: Callable[..., int], text: str, source: str) -> int:
        before = self._values()
        count = _C.c_size_t()
        _call(function, self._block, text.encode(), _C.byref(count))
        self._mark(before, source)
        return count.value

    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> Self:
        """Defaults, then the file: `.yml` text, or `.env` text for a name that ends in `.env`."""
        self = cls()
        self._apply_file(path)
        return self

    def _apply_file(self, path: str | os.PathLike[str]) -> None:
        file = Path(path)
        text = file.read_text(encoding="utf-8")
        if file.name == ".env" or file.suffix == ".env" or file.name.startswith(".env."):
            self.apply_env_text(text, source="file")
        else:
            self.apply_yaml(text, source="file")

    @classmethod
    def from_env(cls, environ: Mapping[str, str] | None = None) -> Self:
        """Defaults, then each variable `RICEMATH_ASTROOBS_*` of `environ` (default os.environ)."""
        self = cls()
        self._apply_environ(os.environ if environ is None else environ)
        return self

    def _apply_environ(self, environ: Mapping[str, str]) -> None:
        for name in sorted(environ):
            if name.startswith(PREFIX):
                self.apply_env_var(name, environ[name], source="environment")

    # --- output -----------------------------------------------------------------------------
    def yaml(self) -> str:
        """Return the settings as `.yml` text; the same text applied gives equal settings."""
        size = 4096
        while True:
            buffer = _C.create_string_buffer(size)
            length = _C.c_size_t()
            detail = Detail()
            code = LIB.rm_astroobs_settings_write_yaml(
                self._block, buffer, size, _C.byref(length), _C.byref(detail)
            )
            if code == 0:
                return buffer.raw[: length.value].decode()
            if not detail.set & 1 or detail.expected <= size:
                check(code, detail)
            size = int(detail.expected)

    def fingerprint(self) -> int:
        """Return a 64 bit number of the `.yml` text; equal settings have the same number."""
        out = _C.c_uint64()
        _call(LIB.rm_astroobs_settings_fingerprint, self._block, _C.byref(out))
        return out.value

    def validate(self) -> None:
        """Raise `InvalidInputError` when a value is outside its range."""
        _call(LIB.rm_astroobs_settings_validate, self._block)

    def describe(self) -> dict[str, dict[str, object]]:
        """For each key: value, std_dev, unit, citation, locator and where the value came from.

        The source is `default`, `file`, `environment` or `program`: the layer that last changed
        the value. A value that a layer sets to the number it already had keeps its source.
        """
        result = {}
        for row in KEYS:
            key = str(row["key"])
            result[key] = {
                "value": self.get(key),
                "std_dev": self.get(key + "_sd") if key in _WITH_SD else None,
                "unit": row["unit"],
                "citation": row["citation"],
                "locator": row["locator"],
                "source": self._source.get(key, "default"),
            }
        return result

    def copy(self) -> Self:
        """Return an independent copy with the same values and sources."""
        other = type(self)()
        _C.memmove(other._block, self._block, _SIZE)  # noqa: SLF001
        other._source = dict(self._source)  # noqa: SLF001
        return other

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Settings) and self.yaml() == other.yaml()

    __hash__ = None  # type: ignore[assignment]

    def __repr__(self) -> str:
        return f"Settings(fingerprint={self.fingerprint():#018x})"


def _probe() -> frozenset[str]:
    """Keys that have a standard deviation line `key_sd`."""
    probe = Settings()
    found = set()
    for row in KEYS:
        if row["is_set"]:
            continue
        out = _C.c_double()
        detail = Detail()
        key = (str(row["key"]) + "_sd").encode()
        code = LIB.rm_astroobs_settings_get(probe._block, key, _C.byref(out), _C.byref(detail))  # noqa: SLF001
        if code == 0:
            found.add(str(row["key"]))
    return frozenset(found)


_WITH_SD = _probe()


def _install() -> None:
    """One property for each key (and `_sd` line)."""

    def make(key: str, *, is_set: bool, sd: bool) -> property:
        name = key + "_sd" if sd else key

        def fget(self: Settings) -> float | str:
            return self.get(name)

        def fset(self: Settings, value: float | str) -> None:
            if is_set != isinstance(value, str):
                message = f"{name}: {'a name' if is_set else 'a number'} is needed"
                raise TypeError(message)
            self.set(name, value)

        return property(fget, fset, doc=str(_BY_KEY[key]["text"]))

    for row in KEYS:
        key = str(row["key"])
        setattr(Settings, _attribute(key), make(key, is_set=bool(row["is_set"]), sd=False))
        if key in _WITH_SD:
            setattr(Settings, _attribute(key) + "_sd", make(key, is_set=False, sd=True))


_install()


def load_env_file(path: str | os.PathLike[str], target: Settings | None = None) -> Settings:
    """Apply a `.env` file to `target` (default: the module object `settings`) and return it.

    It does not change `os.environ`.
    """
    result = settings if target is None else target
    result.apply_env_text(Path(path).read_text(encoding="utf-8"), source="file")
    return result


def _from_process() -> Settings:
    """Defaults, then the file named by RICEMATH_CONFIG, then the environment. No folder search."""
    result = Settings()
    named = os.environ.get(CONFIG_ENV)
    if named:
        result._apply_file(named)  # noqa: SLF001
    result._apply_environ(os.environ)  # noqa: SLF001
    return result


settings = _from_process()

# Functions that have a `_with` form: the parameters of the `_with` function, in C order.
_WITH = {
    "ab_magnitude": "flux_density",
    "flux_density_from_ab": "magnitude",
    "st_magnitude": "flux_density",
    "flux_density_from_st": "magnitude",
    "air_refractivity": "vacuum_wavelength",
    "air_wavelength_from_vacuum": "vacuum_wavelength",
    "vacuum_wavelength_from_air": "air_wavelength",
    "velocity_from_redshift": "redshift",
    "redshift_from_velocity": "velocity_km_s",
    "velocity_from_wavelength": "wavelength rest_wavelength",
    "dust_extinction_ratio": "wavelength_um",
    "dust_extinction_coefficient": "wavelength_um",
    "dust_extinction_magnitude": "wavelength_um colour_excess",
    "stellar_colour_excess": "nebular_colour_excess",
    "rayleigh_optical_depth": "tau_ref wavelength wavelength_ref pressure pressure_ref",
    "dawes_limit": "aperture",
    "seeing_fwhm_fried": "wavelength r0",
    "seeing_fwhm_power": "fwhm_ref wavelength reference_wavelength",
}
# These take no model argument today: a call without `settings=` reads the module object.
_CONSTANTS_ONLY = frozenset(
    [
        "ab_magnitude",
        "flux_density_from_ab",
        "st_magnitude",
        "flux_density_from_st",
        "rayleigh_optical_depth",
        "dawes_limit",
        "seeing_fwhm_fried",
        "seeing_fwhm_power",
    ]
)
_DEFAULT_FINGERPRINT = Settings().fingerprint()


def _with_function(name: str) -> Callable[..., float]:
    params = _WITH[name].split()
    function = getattr(LIB, f"rm_astroobs_{name}_with")
    function.argtypes = [
        _C.c_void_p,
        *([_C.c_double] * len(params)),
        _C.POINTER(_C.c_double),
        _C.POINTER(Detail),
    ]
    function.restype = _C.c_int32
    signature = inspect.Signature(
        [
            inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
            for p in params
        ]
    )

    def call(used: Settings, *args: object, **kwargs: object) -> float:
        values = signature.bind(*args, **kwargs).arguments.values()
        out = _C.c_double()
        detail = Detail()
        code = function(used._block, *values, _C.byref(out), _C.byref(detail))  # noqa: SLF001
        check(code, detail)
        return out.value

    return call


def wrap_settings(
    functions: Mapping[str, Callable[..., object]],
) -> dict[str, Callable[..., object]]:
    """Give each function that has a `_with` form the argument `settings=`.

    The signature that `inspect` shows stays the one without it. A call without `settings=` that
    takes its model as arguments is the call as before; for the others the module object is read
    and the plain function is used while it holds the defaults.
    """
    wrapped = dict(functions)
    for name in _WITH:
        plain = functions[name]
        with_form = _with_function(name)

        @functools.wraps(plain)
        def call(
            *args: object,
            settings: Settings | None = None,
            _plain: Callable[..., object] = plain,
            _with_form: Callable[..., float] = with_form,
            _constants: bool = name in _CONSTANTS_ONLY,
            **kwargs: object,
        ) -> object:
            if settings is not None:
                return _with_form(settings, *args, **kwargs)
            if _constants and _module().fingerprint() != _DEFAULT_FINGERPRINT:
                return _with_form(_module(), *args, **kwargs)
            return _plain(*args, **kwargs)

        wrapped[name] = call
    return wrapped


def _module() -> Settings:
    return settings
