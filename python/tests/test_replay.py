"""Replay every native fixture outcome through the Python package, with equal bits.

The gate supplies RICEMATH_ASTRO_OBS_RESULTS. Arguments and results in that
stream are f64 bit patterns; f32 results have already been widened to f64.
The decoding and comparison helpers are also available to the thread tests.
"""

import inspect
import os
import re
import struct
import sys
from collections.abc import Callable
from pathlib import Path
from typing import NamedTuple

import pyrmathastroobs as package
import pytest

ENV = "RICEMATH_ASTRO_OBS_RESULTS"
ROOT = Path(__file__).resolve().parents[2]

# Native function-number order. Only the Langley list length is an integer;
# pixels and sky_pixels are floating-point inputs in the core and the binding.
_LAYOUT = (
    ("airmass_plane_parallel", ()),
    ("airmass_spherical", ()),
    ("airmass_exponential", ()),
    ("refraction_from_apparent", ()),
    ("refraction_from_true", ()),
    ("differential_refraction", ()),
    ("refraction_tan_series", ()),
    ("zenith_distance", ()),
    ("parallactic_angle", ()),
    ("hour_angle_at_zenith_distance", ()),
    ("observed_magnitude", ()),
    ("extra_atmospheric_magnitude", ()),
    ("transmission", ()),
    ("extinction_from_optical_depth", ()),
    ("optical_depth_from_extinction", ()),
    ("magnitude_from_flux_ratio", ()),
    ("flux_ratio_from_magnitude", ()),
    ("magnitude_sum", ()),
    ("distance_modulus", ()),
    ("distance_from_modulus", ()),
    ("absolute_magnitude", ()),
    ("magnitude_per_pixel", ()),
    ("count_rate", ()),
    ("ab_magnitude", ()),
    ("flux_density_from_ab", ()),
    ("st_magnitude", ()),
    ("flux_density_from_st", ()),
    ("flux_nu_from_lambda", ()),
    ("flux_lambda_from_nu", ()),
    ("plate_scale", ()),
    ("angular_size", ()),
    ("size_from_angle", ()),
    ("focal_plane_angle", ()),
    ("focal_plane_offset", ()),
    ("diffraction_limit", ()),
    ("signal_to_noise", ()),
    ("exposure_time", ()),
    ("limiting_source_rate", ()),
    ("langley_fit", (0,)),
    ("optical_depth_power_law", ()),
    ("angstrom_exponent", ()),
    ("rayleigh_optical_depth", ()),
    ("zenith_distance_rate", ()),
    ("parallactic_angle_rate", ()),
    ("magnitude_total", ()),
    ("surface_brightness", ()),
    ("apparent_magnitude", ()),
    ("magnitude_error_from_snr", ()),
    ("refraction_shell_from_apparent", ()),
    ("refraction_shell_from_true", ()),
    ("signal_to_noise_ccd", ()),
    ("exposure_time_ccd", ()),
    ("limiting_source_rate_ccd", ()),
    # Numbers 53 to 55: seeing and the Dawes limit (docs/expansion/x15-seeing-dawes-limit.md).
    ("dawes_limit", ()),
    ("seeing_fwhm_fried", ()),
    ("seeing_fwhm_power", ()),
    ("ozone_column_from_dobson", ()),
    ("ozone_optical_depth", ()),
    ("ozone_extinction_magnitude", ()),
    ("ozone_cross_section_interpolated", (0, 1)),
    ("ozone_optical_depth_from_table", (0, 1)),
    # Numbers 61 to 66: the six interpolative air mass formulas.
    ("airmass_young_irvine", ()),
    ("airmass_hardie", ()),
    ("airmass_rozenberg", ()),
    ("airmass_kasten_young", ()),
    ("airmass_young", ()),
    ("airmass_pickering", ()),
)
NAMES = tuple(name for name, _ in _LAYOUT)


class Function(NamedTuple):
    """Package functions for both lanes and integer positions in the wire arguments."""

    f64: Callable[..., float | package.LineFit]
    f32: Callable[..., float | package.LineFit]
    integers: tuple[int, ...]


FUNCTIONS = {
    name: Function(getattr(package, name), getattr(package, name + "_f32"), integers)
    for name, integers in _LAYOUT
}


class Row(NamedTuple):
    """Decoded arguments and the expected native outcome of one fixture call."""

    lane: str
    name: str
    case: str
    args: tuple[float, ...]
    bits: tuple[int, ...]
    status: int
    field: str


def bits_of(value: float) -> int:
    """Return the bits of a Python float, retaining the sign of zero."""
    return int.from_bytes(struct.pack(">d", value), "big")


def decode_line(line: str) -> Row:
    """Decode one R line, rejecting malformed lanes, indices and hex patterns."""
    tag, lane, number, case, args, results, status, field = line.split("\t")
    assert tag == "R", line
    assert lane in {"f64", "f32"}, line
    index = int(number)
    assert 0 <= index < len(NAMES), f"unknown function number: {number}"
    arguments = (
        ()
        if args == "-"
        else tuple(struct.unpack(">d", bytes.fromhex(h))[0] for h in args.split(","))
    )
    patterns = () if results == "-" else tuple(int(h, 16) for h in results.split(","))
    assert results == "-" or all(re.fullmatch(r"[0-9a-f]{16}", h) for h in results.split(","))
    return Row(lane, NAMES[index], case, arguments, patterns, int(status), field)


def built(rows: list[Row]) -> list[Row]:
    """Keep the rows of functions that the Python binding builds."""
    return [row for row in rows if row.name in FUNCTIONS]


def read_rows(path: Path | None = None) -> tuple[list[Row], int]:
    """Read the native stream and its required END count; never skip missing input."""
    if path is None:
        value = os.environ.get(ENV)
        assert value, f"{ENV} must name the Rust fixture_results.tsv file"
        path = Path(value)
    lines = path.read_text(encoding="utf-8").splitlines()
    assert lines, "empty native result stream"
    end = re.fullmatch(r"END (\d+)", lines[-1])
    assert end, "native result stream must end with END <count>"
    return [decode_line(line) for line in lines[:-1]], int(end[1])


def compare_row(row: Row) -> str | None:
    """Call one package function and return a difference, or None for equal outcomes."""
    entry = FUNCTIONS[row.name]
    args = list(row.args)
    for position in entry.integers:
        assert args[position].is_integer(), f"{row.case}: noninteger length"
        args[position] = int(args[position])
    if row.name == "langley_fit":
        length = int(args[0])
        arguments = (args[1 : 1 + length], args[1 + length :])
    elif row.name in {
        "ozone_cross_section_interpolated",
        "ozone_optical_depth_from_table",
    }:
        nx, ny = int(args[0]), int(args[1])
        arguments = (args[2 : 2 + nx], args[2 + nx : 2 + nx + ny], *args[2 + nx + ny :])
    elif row.name == "magnitude_total":
        arguments = (args,)
    else:
        arguments = tuple(args)
    function = entry.f32 if row.lane == "f32" else entry.f64
    try:
        result = function(*arguments)
    except package.AstroObsError as error:
        got = (error.status, (), error.name or "-")
    else:
        values = (
            (result.slope, result.intercept) if isinstance(result, package.LineFit) else (result,)
        )
        got = (0, tuple(bits_of(v) for v in values), "-")
    want = (row.status, row.bits, row.field)
    if got != want:
        return f"{row.case} {row.lane} {row.name}: Python {got}, Rust {want}"
    return None


def test_fixture_rows_replay() -> None:
    """Given native rows, when replayed, then all statuses, bits and fields match."""
    rows, _ = read_rows()
    differences = [
        difference for row in built(rows) if (difference := compare_row(row)) is not None
    ]
    assert not differences, f"{len(differences)} differences:\n" + "\n".join(differences[:10])


def test_replay_uses_the_expected_backend() -> None:
    """Given RICEMATH_ASTRO_OBS_EXPECT_BACKEND, when the package loads, then it uses that layer.

    The gate sets it to "pyo3" for the installed wheel, so the replay above runs through the
    compiled module, not through the ctypes fallback.
    """
    expected = os.environ.get("RICEMATH_ASTRO_OBS_EXPECT_BACKEND", "")
    if not expected:
        pytest.skip("RICEMATH_ASTRO_OBS_EXPECT_BACKEND is not set")
    assert expected == package.BACKEND
    if expected == "pyo3":
        native = sys.modules["pyrmathastroobs._native_pyo3"]
        assert all(
            inspect.unwrap(getattr(package, name)) is getattr(native, name) for name in FUNCTIONS
        )


def test_every_function_covered() -> None:
    """Given the stream, when counted, then every function and lane has rows and END agrees."""
    rows, count = read_rows()
    source = (ROOT / "wasm/src/lib.rs").read_text(encoding="utf-8")
    registry = source.split("pub const FUNCTION_NAMES:", 1)[1].split("];", 1)[0]
    native_names = re.findall(r'c"(\w+)"', registry)
    assert tuple(native_names) == NAMES, "replay table must match the native function registry"
    assert len(rows) == count > 0, f"{len(rows)} R lines, END says {count}"
    assert {(row.name, row.lane) for row in built(rows)} == {
        (name, lane) for name in FUNCTIONS for lane in ("f64", "f32")
    }


def test_missing_results_environment_fails(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, when reading rows, then fail and name the variable."""
    monkeypatch.delenv(ENV, raising=False)
    with pytest.raises(AssertionError, match=ENV):
        read_rows()


@pytest.mark.parametrize("lane", ["f64", "f32"])
def test_comparison_detects_changed_bits_status_and_field(lane: str) -> None:
    """Given altered native outcomes, when compared, then detect each kind of difference."""
    rows, _ = read_rows()
    rows = built(rows)
    success = next(row for row in rows if row.lane == lane and row.status == 0)
    error = next(row for row in rows if row.lane == lane and row.status != 0)
    assert compare_row(success) is None
    assert compare_row(error) is None
    assert compare_row(success._replace(bits=(success.bits[0] ^ 1,))) is not None
    assert compare_row(error._replace(status=0)) is not None
    assert compare_row(error._replace(field=error.field + "_changed")) is not None


def test_ozone_oracle_rows() -> None:
    """Given ozone reference rows, when each lane runs, then bounds and errors agree."""
    for lane, filename, eps in (("", "ozone.tsv", 2**-52), ("_f32", "ozone_f32.tsv", 2**-23)):
        text = (ROOT / "tests/data" / filename).read_text(encoding="utf-8")
        lines = [line for line in text.splitlines() if not line.startswith("#")][1:]
        for line in lines:
            name, *cells = line.split("\t")
            values = [cell for cell in cells[:4] if cell != "-"]
            args: list[float | list[float]]
            if name in {"ozone_cross_section_interpolated", "ozone_optical_depth_from_table"}:
                args = [[float(v) for v in cell.split(",")] for cell in values[:2]]
                args.extend(float(v) for v in values[2:])
            else:
                args = [float(v) for v in values]
            function = getattr(package, name + lane)
            if cells[4] != "-":
                with pytest.raises(package.AstroObsError):
                    function(*args)
            else:
                got = function(*args)
                assert abs(got - float(cells[5])) <= 16 * eps * float(cells[6]), line
