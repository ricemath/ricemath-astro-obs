"""Batch calls of the Python package give the bits of the plain calls."""

import importlib
import math
import os
from array import array
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
LIB = ROOT / "target" / "debug" / "libricemath_astro_obs_capi.so"


@pytest.fixture
def package(monkeypatch: pytest.MonkeyPatch) -> object:
    """Import the package against the built C library."""
    monkeypatch.setenv("RICEMATH_ASTRO_OBS_LIB", os.fspath(LIB))
    monkeypatch.syspath_prepend(os.fspath(ROOT / "python"))
    return importlib.import_module("pyrmathastroobs")


@pytest.mark.skipif(not LIB.is_file(), reason="C library not built")
def test_batch_bits_and_error_index(package: object) -> None:
    """A bad element is NaN, the error names its index, the others keep the plain bits."""
    p = package
    z = array("d", [0.0, 0.5, 2.0, 0.7])
    with pytest.raises(p.InvalidInputError) as caught:  # type: ignore[attr-defined]
        p.airmass_plane_parallel_batch(z)  # type: ignore[attr-defined]
    assert caught.value.index == 2
    o = array("d", bytes(32))
    with pytest.raises(p.InvalidInputError):  # type: ignore[attr-defined]
        p.airmass_plane_parallel_batch(z, out=o)  # type: ignore[attr-defined]
    for i in (0, 1, 3):
        assert o[i].hex() == p.airmass_plane_parallel(z[i]).hex()  # type: ignore[attr-defined]
    assert math.isnan(o[2])
    one = array("d", [1.0])
    assert len(p.observed_magnitude_batch(one, array("d", [0.1]), array("d", [1.5]))) == 1  # type: ignore[attr-defined]


@pytest.mark.skipif(not LIB.is_file(), reason="C library not built")
def test_batch_length_and_type_errors(package: object) -> None:
    """Unequal lengths raise ValueError and a non-double buffer raises TypeError."""
    p = package
    one, two = array("d", [1.0]), array("d", [1.0, 2.0])
    with pytest.raises(ValueError, match="same length"):
        p.observed_magnitude_batch(one, two, one)  # type: ignore[attr-defined]
    single = array("f", [1.0])
    with pytest.raises(TypeError):
        p.observed_magnitude_batch(single, single, single)  # type: ignore[attr-defined]


@pytest.mark.skipif(not LIB.is_file(), reason="C library not built")
@pytest.mark.parametrize("size", [0, 1, 63, 64, 65, 200])
def test_all_batch_calls_match_scalar_bits(package: object, size: int) -> None:
    """Every valid row of every call has the scalar bits, including empty and readonly buffers."""
    p = package
    for name, values in [
        ("airmass_plane_parallel", [0.5]),
        ("observed_magnitude", [12.0, 0.1, 1.5]),
        ("signal_to_noise", [10.0, 1.0, 0.1, 3.0, 9.0, 60.0]),
    ]:
        inputs = [array("d", [value] * size) for value in values]
        buffers = [memoryview(value).toreadonly() for value in inputs]
        result = getattr(p, name + "_batch")(*buffers)
        expected = array("d", [getattr(p, name)(*values)] * size)
        assert result.tobytes() == expected.tobytes()
        if size:
            # A shared input/output buffer must not create aliased Rust references.
            getattr(p, name + "_batch")(*inputs, out=inputs[0])
            assert inputs[0].tobytes() == expected.tobytes()


@pytest.mark.skipif(not LIB.is_file(), reason="C library not built")
@pytest.mark.parametrize("bad", [math.nan, math.inf, -1.0])
def test_each_batch_isolates_invalid_elements(package: object, bad: float) -> None:
    """The first scalar error and index survive while every other row is written."""
    p = package
    for name, values, invalid_position in [
        ("airmass_plane_parallel", [0.5], 0),
        ("observed_magnitude", [12.0, 0.1, 1.5], 2),
        ("signal_to_noise", [10.0, 1.0, 0.1, 3.0, 9.0, 60.0], 0),
    ]:
        inputs = [array("d", [value] * 65) for value in values]
        inputs[invalid_position][40] = bad
        out = array("d", [0.0] * 65)
        with pytest.raises(p.InvalidInputError) as caught:
            getattr(p, name + "_batch")(*inputs, out=out)
        assert caught.value.index == 40
        assert math.isnan(out[40])
        expected = array("d", [getattr(p, name)(*values)]).tobytes()
        for index in range(65):
            if index != 40:
                assert array("d", [out[index]]).tobytes() == expected


@pytest.mark.skipif(not LIB.is_file(), reason="C library not built")
def test_every_batch_length_error_leaves_output_unchanged(package: object) -> None:
    """Each mismatched input or output is rejected before any result is written."""
    p = package
    for name, count in [
        ("airmass_plane_parallel", 1),
        ("observed_magnitude", 3),
        ("signal_to_noise", 6),
    ]:
        for size in [0, 2, 4]:
            for position in range(count):
                inputs = [array("d", [1.0] * 3) for _ in range(count)]
                inputs[position] = array("d", [1.0] * size)
                out = array("d", [7.0] * 3)
                before = out.tobytes()
                with pytest.raises(ValueError, match="length"):
                    getattr(p, name + "_batch")(*inputs, out=out)
                assert out.tobytes() == before
            inputs = [array("d", [1.0] * 3) for _ in range(count)]
            with pytest.raises(ValueError, match="length"):
                getattr(p, name + "_batch")(*inputs, out=array("d", [7.0] * size))


@pytest.mark.skipif(not LIB.is_file(), reason="C library not built")
def test_strided_double_buffers(package: object) -> None:
    """Native double buffers with strides preserve logical order and untouched output gaps."""
    p = package
    storage = array("d", [0.1, 9.0, 0.5, 9.0, 0.7, 9.0])
    result = array("d", [7.0] * 6)
    inputs = memoryview(storage)[::2]
    outputs = memoryview(result)[::2]
    p.airmass_plane_parallel_batch(inputs, out=outputs)
    expected = array("d", [p.airmass_plane_parallel(value) for value in inputs])
    assert outputs.tobytes() == expected.tobytes()
    assert memoryview(result)[1::2].tobytes() == array("d", [7.0] * 3).tobytes()
