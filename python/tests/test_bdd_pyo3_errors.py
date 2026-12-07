"""Steps of features/pyo3_errors.feature: the pyo3 module and the ctypes layer raise the same errors.

The gate step "Python: pyo3 module and error parity" builds the module and sets
RICEMATH_ASTRO_OBS_PYO3_DIR to the folder of `_native_pyo3.abi3.so`. Without it the module is skipped.
"""

import importlib
import os
import re
import shutil
import subprocess
import tomllib
from pathlib import Path
from types import ModuleType

import pytest

PYO3_DIR = os.environ.get("RICEMATH_ASTRO_OBS_PYO3_DIR")
if not PYO3_DIR:
    pytest.skip("RICEMATH_ASTRO_OBS_PYO3_DIR is not set", allow_module_level=True)

pytest_bdd = pytest.importorskip("pytest_bdd")
given, when, then, scenarios = (
    pytest_bdd.given,
    pytest_bdd.when,
    pytest_bdd.then,
    pytest_bdd.scenarios,
)

import pyrmastroobs  # noqa: E402 -- placeholder removed below
