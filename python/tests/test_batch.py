"""Batch calls of the Python package give the bits of the plain calls."""

import math
import os
import struct
import subprocess
import sys
from array import array
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
LIB = ROOT / "target" / "debug" / "libricemath_astro_obs_capi.so"

def _run(code: str) -> str:
    env = os.environ | {"RICEMATH_ASTRO_OBS_LIB": str(LIB)}
    head = f"import sys; sys.path.insert(0, {str(ROOT / 'python')!r})\n"
    done = subprocess.run(
        [sys.executable, "-c", head + code], env=env, capture_output=True, text=True, check=False
    )
    assert done.returncode == 0, done.stderr
    return done.stdout


@pytest.mark.skipif(not LIB.is_file(), reason="C library not built")
def test_batch_bits_and_error_index() -> None:
    out = _run(
        """
import pyrmathastroobs as p
from array import array
z = array("d", [0.0, 0.5, 2.0, 0.7])
try:
    p.airmass_plane_parallel_batch(z)
except p.InvalidInputError as e:
    print("index", e.index)
o = array("d", bytes(32))
try:
    p.airmass_plane_parallel_batch(z, out=o)
except p.InvalidInputError:
    pass
for i in (0, 1, 3):
    print(o[i].hex() == p.airmass_plane_parallel(z[i]).hex())
print(o[2] != o[2])
print(len(p.observed_magnitude_batch(array("d", [1.0]), array("d", [0.1]), array("d", [1.5]))))
"""
    )
    assert out.split() == ["index", "2", "True", "True", "True", "True", "1"]


@pytest.mark.skipif(not LIB.is_file(), reason="C library not built")
def test_batch_length_and_type_errors() -> None:
    out = _run(
        """
import pyrmathastroobs as p
from array import array
for args in ((array("d", [1.0]), array("d", [1.0, 2.0]), array("d", [1.0])), (array("f", [1.0]),) * 3):
    try:
        p.observed_magnitude_batch(*args)
    except (ValueError, TypeError) as e:
        print(type(e).__name__)
"""
    )
    assert out.split() == ["ValueError", "TypeError"]
    assert struct.calcsize("d") == 8
    assert math.isnan(float("nan"))
    assert array("d").itemsize == 8
