"""Batch calls of the Python package give the bits of the plain calls."""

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
    import importlib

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
