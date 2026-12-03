"""Tests of part 1: the package over the C library, against the results of the Rust core.

The expected bits are not typed here. The gate runs the Rust example `fixture_results` on the
fixture rows and passes its output in RICEMATH_ASTRO_OBS_RESULTS; each `R` line holds the
Rust core bits (hex of to_bits, f32 results widened to f64) for one row.
"""

import ast
import inspect
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

import pytest

import ricemath_astro_obs as package

ROOT = Path(__file__).resolve().parents[2]
RESULTS = os.environ.get("RICEMATH_ASTRO_OBS_RESULTS")
NAMES = re.findall(r'c"(\w+)"', (ROOT / "wasm/src/lib.rs").read_text(encoding="utf-8"))
MY_NUMBERS = {NAMES.index(n): n for n in package.__all__ if n in NAMES}


def _rows() -> list[tuple[str, str, list[float], list[int], int, str]]:
    if not RESULTS:
        return []
    rows = []
    for line in Path(RESULTS).read_text(encoding="utf-8").splitlines():
        parts = line.split("\t")
        if parts[0] != "R" or int(parts[2]) not in MY_NUMBERS:
            continue
        args = [struct.unpack(">d", bytes.fromhex(h))[0] for h in parts[4].split(",")]
        bits = [] if parts[5] == "-" else [int(h, 16) for h in parts[5].split(",")]
        rows.append((MY_NUMBERS[int(parts[2])], parts[1], args, bits, int(parts[6]), parts[7]))
    return rows


def _call(name: str, lane: str, args: list[float]) -> object:
    function = getattr(package, name + ("_f32" if lane == "f32" else ""))
    if name == "langley_fit":
        half = int(args[0])
        return function(args[1 : 1 + half], args[1 + half :])
    return function(*args)


def _first(want_ok: bool) -> list[pytest.param]:  # noqa: FBT001
    seen: dict[tuple[str, str], int] = {}
    chosen = []
    for name, lane, args, bits, status, field in _rows():
        if (status == 0) != want_ok or seen.get((name, lane), 0) >= (2 if want_ok else 1):
            continue
        seen[name, lane] = seen.get((name, lane), 0) + 1
        chosen.append(pytest.param(name, lane, args, bits, status, field, id=f"{name}-{lane}"))
    return chosen


def _bits(value: float, lane: str) -> int:
    return int.from_bytes(struct.pack(">d", value), "big") if lane else 0


@pytest.mark.parametrize(("name", "lane", "args", "bits", "status", "field"), _first(True))
def test_function_returns_the_rust_core_bits(name, lane, args, bits, status, field):  # noqa: ANN001, ARG001
    result = _call(name, lane, args)
    values = [result.slope, result.intercept] if name == "langley_fit" else [result]
    assert [_bits(v, lane) for v in values] == bits


@pytest.mark.parametrize(("name", "lane", "args", "bits", "status", "field"), _first(False))
def test_error_carries_the_c_status_name_and_position(name, lane, args, bits, status, field):  # noqa: ANN001, ARG001
    with pytest.raises(package.AstroObsError) as caught:
        _call(name, lane, args)
    error = caught.value
    assert error.status == status
    assert error.name == ("" if field == "-" else field)
    assert error.position == ((status >> 8) - 1 if status >= 256 else None)  # noqa: PLR2004
    assert error.reason
    assert isinstance(error, ValueError if status & 255 == 1 else ArithmeticError)


def test_every_name_is_in_the_stub_with_the_same_parameters():
    tree = ast.parse((Path(package.__file__).with_suffix(".pyi")).read_text(encoding="utf-8"))
    stub = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef | ast.ClassDef)}
    for name in package.__all__:
        assert name in stub, name
        if isinstance(stub[name], ast.FunctionDef):
            names = [a.arg for a in stub[name].args.args]
            assert names == list(inspect.signature(getattr(package, name)).parameters), name


def test_version_is_the_cargo_version():
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    assert package.__version__ == re.search(r'^version = "([^"]+)"', cargo, re.MULTILINE)[1]


def test_missing_library_file_fails_the_import():
    env = {**os.environ, "RICEMATH_ASTRO_OBS_LIB": str(ROOT / "target" / "no-such-library")}
    env["PYTHONPATH"] = str(ROOT / "python")
    done = subprocess.run(  # noqa: S603
        [sys.executable, "-c", "import ricemath_astro_obs"],
        env=env, capture_output=True, text=True, check=False,
    )
    assert done.returncode != 0
    assert "LibraryNotFoundError" in done.stderr
