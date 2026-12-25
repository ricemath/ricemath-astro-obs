"""Steps of features/pyo3_parity.feature: the pyo3 module has every function of the ctypes layer.

The gate step "Python: pyo3 module and error parity" builds the module and sets
RICEMATH_ASTRO_OBS_PYO3_DIR to the folder of `_native_pyo3.abi3.so`. Without it the module is
skipped. Each test runs one scenario of the feature file as plain pytest (this project has no
pytest-bdd).
"""

import array
import ast
import importlib
import inspect
import math
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path
from types import ModuleType

import pyrmathastroobs
import pytest
from pyrmathastroobs import _native
from pyrmathastroobs._functions import FUNCTIONS

PYO3_DIR = os.environ.get("RICEMATH_ASTRO_OBS_PYO3_DIR", "")
if not PYO3_DIR:
    pytest.skip("RICEMATH_ASTRO_OBS_PYO3_DIR is not set", allow_module_level=True)

ROOT = Path(__file__).resolve().parents[2]
MODULE = "pyrmathastroobs._native_pyo3"
SLICES = ("langley_fit", "langley_fit_f32", "magnitude_total", "magnitude_total_f32")
FIELDS = (
    "status",
    "kind",
    "kind_name",
    "name",
    "reason",
    "position",
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
)
# Scalar inputs: each function gets the same value for every parameter.
SCALARS = (float("nan"), float("inf"), -1.0, 0.0, 0.5, 1.0, 2.0)


def load_pyo3() -> ModuleType:
    """Import pyrmathastroobs._native_pyo3 from the folder of the built module."""
    if PYO3_DIR not in pyrmathastroobs.__path__:
        pyrmathastroobs.__path__.append(PYO3_DIR)
    return importlib.import_module(MODULE)


PYO3 = load_pyo3()
# Error classes of an outcome: the package errors of both layers and the argument errors.
CAUGHT = (pyrmathastroobs.AstroObsError, PYO3.AstroObsError, TypeError, ValueError, ArithmeticError)
# The C library that this run of the ctypes layer loaded.
LIBRARY = os.environ.get(_native.ENV) or (
    _native.BUNDLED if _native.BUNDLED.is_file() else _native.DEFAULT
)


def outcome(call: object, *args: object) -> tuple:
    """Return (type name, value) of `call(*args)`, or (class name, error fields)."""
    try:
        value = call(*args)  # type: ignore[operator]
    except CAUGHT as error:
        fields = tuple(repr(getattr(error, key, None)) for key in FIELDS)
        return (type(error).__name__, fields)
    return (type(value).__name__, repr(value))


def same_params(left: inspect.Signature, right: inspect.Signature) -> bool:
    """Parameter names, kinds, order and defaults are equal (annotations are not compared)."""

    def strip(sig: inspect.Signature) -> list[tuple]:
        return [(p.name, p.kind, p.default) for p in sig.parameters.values()]

    return strip(left) == strip(right)


def test_every_public_name_has_the_same_signature() -> None:
    """Scenario: every public name has the same signature."""
    for name, function in FUNCTIONS.items():
        assert hasattr(PYO3, name), name
        ours = inspect.signature(getattr(PYO3, name))
        assert same_params(inspect.signature(function), ours), name


def test_every_public_function_raises_the_same_error_classes() -> None:
    """Scenario: every public function raises the same error classes."""
    errors = 0
    for name, function in FUNCTIONS.items():
        params = inspect.signature(function).parameters.values()
        for value in SCALARS:
            # A selector (curve, air set or convention) is a whole number; the rest takes the value.
            if name in SLICES:
                args = [[value]] * len(params)
            else:
                args = [0 if p.annotation is int else value for p in params]
            want = outcome(function, *args)
            assert outcome(getattr(PYO3, name), *args) == want, (name, value)
            errors += want[0].endswith("Error")
    assert errors >= len(FUNCTIONS)
    # A length mismatch and an empty slice.
    for name in ("langley_fit", "langley_fit_f32"):
        for args in (([1.0, 2.0], [1.0]), ([], [])):
            assert outcome(getattr(PYO3, name), *args) == outcome(FUNCTIONS[name], *args)


def test_f64_and_f32_forms_exist_for_each_function() -> None:
    """Scenario: f64 and f32 forms exist for each function."""
    bases = [name for name in FUNCTIONS if not name.endswith("_f32")]
    # The dust and spectrum functions have no f32 form.
    single = [n for n in bases if n in _native.DOUBLE_ONLY and f"{n}_f32" not in FUNCTIONS]
    assert (len(bases) - len(single)) * 2 + len(single) == len(FUNCTIONS)
    for base in bases:
        for name in (base,) if base in single else (base, f"{base}_f32"):
            assert callable(getattr(PYO3, name)), name
    args = {"langley_fit": ([1.0, 2.0, 3.0], [5.1, 5.3, 5.6]), "magnitude_total": ([1.0, 2.0],)}
    for name, given in args.items():
        for lane in (name, f"{name}_f32"):
            want = FUNCTIONS[lane](*given)
            got = getattr(PYO3, lane)(*given)
            assert type(got) is type(want)
            assert got == want


BUFFERS = (
    array.array("d", [1.0, 2.5, 3.0]),
    array.array("f", [1.0, 2.5, 3.0]),
    array.array("d"),
    array.array("i", [1, 2, 3]),
    bytes([1, 2, 3]),
    bytearray([1, 2]),
    memoryview(array.array("d", [4.0, 5.0])),
    b"",
    ["x", "y"],
)


def test_slice_inputs_use_the_buffer_protocol() -> None:
    """Scenario: slice inputs use the buffer protocol."""
    for buffer in BUFFERS:
        for name in ("magnitude_total", "magnitude_total_f32"):
            want = outcome(FUNCTIONS[name], buffer)
            got = outcome(getattr(PYO3, name), buffer)
            assert got[0] == want[0] or (want[0] == "TypeError" and got[0] == "TypeError"), buffer
            if not want[0].endswith("Error"):
                assert got == want, (name, buffer)
        for name in ("langley_fit", "langley_fit_f32"):
            want = outcome(FUNCTIONS[name], buffer, buffer)
            got = outcome(getattr(PYO3, name), buffer, buffer)
            assert got[0] == want[0], (name, buffer)
            if not want[0].endswith("Error"):
                assert got == want, (name, buffer)
    assert "numpy" not in sys.modules


def test_no_unsafe_and_no_numpy_crate() -> None:
    """Scenario: no unsafe and no numpy crate."""
    for path in (ROOT / "python/pyo3/src").rglob("*.rs"):
        assert not re.search(r"\bunsafe\b", path.read_text(encoding="utf-8")), path
    lock = (ROOT / "python/pyo3/Cargo.lock").read_text(encoding="utf-8")
    assert 'name = "numpy"' not in lock


def import_from_copy(tmp: Path, *, with_pyo3: bool) -> str:
    """Import a copy of the package in a new interpreter; return what it prints."""
    package = tmp / "pyrmathastroobs"
    shutil.copytree(ROOT / "python/pyrmathastroobs", package)
    if with_pyo3:
        shutil.copy(Path(PYO3_DIR) / "_native_pyo3.abi3.so", package)
    env = {**os.environ, "PYTHONPATH": str(tmp), _native.ENV: str(LIBRARY)}
    result = subprocess.run(  # Fixed interpreter and code, with no shell.
        [
            "/usr/bin/env",
            "python3",
            "-c",
            (
                "import pyrmathastroobs as p; "
                "print(p.BACKEND, p.airmass_plane_parallel.__module__, "
                "p.InvalidInputError.__module__)"
            ),
        ],
        cwd=tmp,
        env=env,
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    return result.stdout.strip()


def test_package_imports_pyo3_when_present_else_ctypes(tmp_path: Path) -> None:
    """Scenario: package imports pyo3 when present, else ctypes."""
    with_pyo3 = import_from_copy(tmp_path / "a", with_pyo3=True).split()
    assert with_pyo3[0] == "pyo3"
    assert with_pyo3[2] == MODULE
    without = import_from_copy(tmp_path / "b", with_pyo3=False).split()
    assert without == ["ctypes", "pyrmathastroobs._functions", "pyrmathastroobs._errors"]


def test_stubs_match_the_pyo3_module() -> None:
    """Scenario: stubs match the pyo3 module."""
    tree = ast.parse((ROOT / "python/pyrmathastroobs/__init__.pyi").read_text(encoding="utf-8"))
    stubs = {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    public = {
        name
        for name in dir(PYO3)
        if not name.startswith("_") and inspect.isbuiltin(getattr(PYO3, name))
    }
    assert set(stubs) == public
    for name in public:
        assert stubs[name] == list(inspect.signature(getattr(PYO3, name)).parameters), name


def test_gate_stays_green_with_the_parity_tests() -> None:
    """Scenario: gate stays green with the parity tests."""
    gate = (ROOT / "tools/gate.sh").read_text(encoding="utf-8")
    line = next(x for x in gate.splitlines() if "test_bdd_pyo3_errors.py" in x)
    assert "timeout 60" in line
    assert "python/tests/test_bdd_pyo3_parity.py" in line
    assert math.isfinite(PYO3.airmass_plane_parallel(0.5))
