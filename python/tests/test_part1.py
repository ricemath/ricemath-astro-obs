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
from typing import NamedTuple

import pytest
import ricemath_astro_obs as package

ROOT = Path(__file__).resolve().parents[2]
RESULTS = os.environ.get("RICEMATH_ASTRO_OBS_RESULTS")
NAMES = re.findall(r'c"(\w+)"', (ROOT / "wasm/src/lib.rs").read_text(encoding="utf-8"))
MINE = {
    NAMES.index(n): n
    for n in package.__all__
    if n in NAMES
    and n
    not in {
        "magnitude_from_flux_ratio",
        "flux_ratio_from_magnitude",
        "magnitude_sum",
        "distance_modulus",
        "distance_from_modulus",
        "absolute_magnitude",
        "magnitude_per_pixel",
        "count_rate",
        "magnitude_total",
        "surface_brightness",
        "apparent_magnitude",
        "magnitude_error_from_snr",
        "plate_scale",
        "angular_size",
        "size_from_angle",
        "focal_plane_angle",
        "focal_plane_offset",
        "diffraction_limit",
        "refraction_from_apparent",
        "refraction_from_true",
        "differential_refraction",
        "refraction_tan_series",
        "refraction_shell_from_apparent",
        "refraction_shell_from_true",
        "signal_to_noise",
        "exposure_time",
        "limiting_source_rate",
        "signal_to_noise_ccd",
        "exposure_time_ccd",
        "limiting_source_rate_ccd",
    }
}


class Row(NamedTuple):
    """One fixture row with the outcome of the Rust core."""

    name: str
    lane: str
    args: list[float]
    bits: list[int]
    status: int
    field: str


def _rows() -> list[Row]:
    rows = []
    for line in Path(RESULTS or os.devnull).read_text(encoding="utf-8").splitlines():
        p = line.split("\t")
        if p[0] != "R" or int(p[2]) not in MINE:
            continue
        args = [struct.unpack(">d", bytes.fromhex(h))[0] for h in p[4].split(",")]
        bits = [] if p[5] == "-" else [int(h, 16) for h in p[5].split(",")]
        rows.append(Row(MINE[int(p[2])], p[1], args, bits, int(p[6]), p[7]))
    return rows


def _select(*, ok: bool) -> list[pytest.param]:
    """Select two success rows or one error row per function and lane."""
    seen: dict[tuple[str, str], int] = {}
    chosen = []
    for row in _rows():
        key = (row.name, row.lane)
        if (row.status == 0) != ok or seen.get(key, 0) >= (2 if ok else 1):
            continue
        seen[key] = seen.get(key, 0) + 1
        chosen.append(pytest.param(row, id=f"{row.name}-{row.lane}-{seen[key]}"))
    return chosen


def _call(row: Row) -> float | package.LineFit:
    function = getattr(package, row.name + ("_f32" if row.lane == "f32" else ""))
    if row.name == "langley_fit":
        half = int(row.args[0])
        return function(row.args[1 : 1 + half], row.args[1 + half :])
    return function(*row.args)


def _bits(value: float) -> int:
    return int.from_bytes(struct.pack(">d", value), "big")


@pytest.mark.parametrize("row", _select(ok=True))
def test_function_returns_the_rust_core_bits(row: Row) -> None:
    """Verify function returns the rust core bits."""
    result = _call(row)
    values = [result.slope, result.intercept] if row.name == "langley_fit" else [result]
    assert [_bits(v) for v in values] == row.bits


@pytest.mark.parametrize("row", _select(ok=False))
def test_error_carries_the_c_status_name_and_position(row: Row) -> None:
    """Verify error carries the c status name and position."""
    with pytest.raises(package.AstroObsError) as caught:
        _call(row)
    error = caught.value
    assert error.status == row.status
    assert error.name == ("" if row.field == "-" else row.field)
    assert error.position == ((row.status >> 8) - 1 if row.status >= 256 else None)
    assert error.reason
    assert isinstance(error, ValueError if row.status & 255 == 1 else ArithmeticError)


def test_every_name_is_in_the_stub_with_the_same_parameters() -> None:
    """Verify every name is in the stub with the same parameters."""
    tree = ast.parse(Path(package.__file__).with_suffix(".pyi").read_text(encoding="utf-8"))
    stub = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef | ast.ClassDef)}
    for name in package.__all__:
        assert name in stub, name
        node = stub[name]
        if isinstance(node, ast.FunctionDef):
            names = [a.arg for a in node.args.args]
            assert names == list(inspect.signature(getattr(package, name)).parameters), name


def test_version_is_the_cargo_version() -> None:
    """Verify version is the cargo version."""
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    assert package.__version__ == re.search(r'^version = "([^"]+)"', cargo, re.MULTILINE)[1]


def test_missing_library_file_fails_the_import() -> None:
    """Verify missing library file fails the import."""
    env = {**os.environ, "RICEMATH_ASTRO_OBS_LIB": str(ROOT / "target" / "no-such-library")}
    env["PYTHONPATH"] = str(ROOT / "python")
    done = subprocess.run(
        [sys.executable, "-c", "import ricemath_astro_obs"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert done.returncode != 0
    assert "LibraryNotFoundError" in done.stderr
