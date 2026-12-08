"""Part 2: two Rust core results per function and lane, and caller-owned C errors.

Expected hex bits come from one run of the Rust fixture_results example, not the
binding. f32 results are compared with struct.pack("<f", value).
"""

import ctypes
import inspect
import os
import struct
from pathlib import Path

import pyrmathastroobs as package
import pytest
from pyrmathastroobs._native import LIB, Detail
from test_part1 import NAMES as ALL_NAMES
from test_part1 import RESULTS, Row

FUNCTION_NAMES = """
magnitude_from_flux_ratio flux_ratio_from_magnitude magnitude_sum distance_modulus
 distance_from_modulus absolute_magnitude magnitude_per_pixel count_rate magnitude_total
 surface_brightness apparent_magnitude magnitude_error_from_snr plate_scale angular_size
 size_from_angle focal_plane_angle focal_plane_offset diffraction_limit refraction_from_apparent
 refraction_from_true differential_refraction refraction_tan_series refraction_shell_from_apparent
 refraction_shell_from_true signal_to_noise exposure_time limiting_source_rate signal_to_noise_ccd
 exposure_time_ccd limiting_source_rate_ccd
"""
NAMES = FUNCTION_NAMES.split()


def _valid() -> list[Row]:
    seen: dict[tuple[str, str], set[tuple[float, ...]]] = {}
    rows = []
    for line in Path(RESULTS or os.devnull).read_text(encoding="utf-8").splitlines():
        p = line.split("\t")
        if p[0] != "R":
            continue
        args = (
            [struct.unpack(">d", bytes.fromhex(h))[0] for h in p[4].split(",")]
            if p[4] != "-"
            else []
        )
        bits = [] if p[5] == "-" else [int(h, 16) for h in p[5].split(",")]
        row = Row(ALL_NAMES[int(p[2])], p[1], args, bits, int(p[6]), p[7])
        key = (row.name, row.lane)
        inputs = seen.setdefault(key, set())
        arguments = tuple(row.args)
        if row.name in NAMES and row.status == 0 and len(inputs) < 2 and arguments not in inputs:
            rows.append(row)
            inputs.add(arguments)
    return rows


@pytest.mark.parametrize("row", _valid())
def test_function_returns_rust_bits(row: Row) -> None:
    """Given Rust bits, when called positionally or by keyword, then both lanes match."""
    function = getattr(package, row.name + ("_f32" if row.lane == "f32" else ""))
    args = [row.args] if row.name == "magnitude_total" else row.args
    expected = struct.unpack("<d", row.bits[0].to_bytes(8, "little"))[0]
    fmt = "<f" if row.lane == "f32" else "<d"
    keywords = dict(zip(inspect.signature(function).parameters, args, strict=True))
    # Reverse insertion order so the factory must bind names before calling C.
    keywords = dict(reversed(list(keywords.items())))
    for result in (function(*args), function(**keywords)):
        assert struct.pack(fmt, result) == struct.pack(fmt, expected)


def test_all_thirty_functions_have_two_rust_results_in_each_lane() -> None:
    """Verify all thirty functions have two rust results in each lane."""
    rows = _valid()
    assert len(NAMES) == 30
    for name in NAMES:
        for lane, suffix in (("f64", ""), ("f32", "_f32")):
            assert name + suffix in vars(package)["__all__"]
            assert sum(r.name == name and r.lane == lane for r in rows) == 2
            inputs = {tuple(r.args) for r in rows if r.name == name and r.lane == lane}
            assert len(inputs) == 2


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("apparent_magnitude", (1.0, 0.0)),
        ("angular_size", (1.0, 0.0)),
        ("refraction_shell_from_true", (0.5, 1.0, 0.0)),
        ("signal_to_noise_ccd", (1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0)),
    ],
)
def test_error_matches_c_detail(name: str, args: tuple[float, ...], suffix: str) -> None:
    """Verify error matches c detail."""
    scalar = ctypes.c_float if suffix else ctypes.c_double
    out, detail = scalar(), Detail()
    status = getattr(LIB, "rm_astroobs_" + name + suffix)(
        *args,
        ctypes.byref(out),
        ctypes.byref(detail),
    )
    with pytest.raises(package.InvalidInputError) as caught:
        getattr(package, name + suffix)(*args)
    error = caught.value
    assert status == detail.code == error.status
    assert error.name == detail.field.decode()
    assert error.reason == detail.reason.decode()
    assert error.position == (status >> 8) - 1
    assert error.kind == package.Kind.INVALID_INPUT
    assert error.kind_name == "invalid_input"
    # A subsequent successful call must not replace this exception's details.
    package.magnitude_from_flux_ratio(1.0)
    assert (error.status, error.name, error.reason) == (
        status,
        detail.field.decode(),
        detail.reason.decode(),
    )


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_no_ray_matches_c_detail(suffix: str) -> None:
    """Given valid inputs without a ray, when called, then raise the C NoValue error."""
    scalar = ctypes.c_float if suffix else ctypes.c_double
    out, detail = scalar(), Detail()
    status = getattr(LIB, "rm_astroobs_refraction_from_apparent" + suffix)(
        1.0,
        2.0,
        ctypes.byref(out),
        ctypes.byref(detail),
    )
    with pytest.raises(package.NoValueError) as caught:
        getattr(package, "refraction_from_apparent" + suffix)(1.0, 2.0)
    error = caught.value
    assert status == detail.code == error.status == 2
    assert error.kind == package.Kind.NO_VALUE
    assert error.kind_name == "no_value"
    assert error.name == detail.field.decode() == ""
    assert error.reason == detail.reason.decode()
    assert error.reason
    assert error.position is None


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("values", [[], [1.0, float("nan")], [float("inf")]])
def test_magnitude_total_rejects_invalid_sequences(values: list[float], suffix: str) -> None:
    """Verify magnitude total rejects invalid sequences."""
    with pytest.raises(package.InvalidInputError) as caught:
        getattr(package, "magnitude_total" + suffix)(magnitudes=values)
    assert (caught.value.status, caught.value.name, caught.value.position) == (257, "magnitudes", 0)
    assert caught.value.reason
