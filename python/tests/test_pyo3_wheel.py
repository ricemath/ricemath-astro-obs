"""Checks of the maturin wheel, the wheels workflow, the gate wheel step and docs/python.md.

The gate runs this file twice: in the checkout (workflow, gate and docs checks) and in the fresh
virtual environment of the installed wheel, with RICEMATH_ASTRO_OBS_WHEEL set to the wheel path
(wheel content and installed module checks).
"""

import os
import re
import sys
import zipfile
from pathlib import Path

import pyrmathastroobs
import pytest

ROOT = Path(__file__).resolve().parents[2]
WHEEL = os.environ.get("RICEMATH_ASTRO_OBS_WHEEL", "")
# The platforms of the cibuildwheel workflow that this maturin workflow replaced.
BASE_PLATFORMS = {
    ("ubuntu-24.04", "x86_64"),
    ("ubuntu-24.04-arm", "aarch64"),
    ("macos-15-intel", "x86_64"),
    ("macos-15", "arm64"),
    ("windows-2022", "AMD64"),
}
needs_wheel = pytest.mark.skipif(not WHEEL, reason="RICEMATH_ASTRO_OBS_WHEEL is not set")


@needs_wheel
def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Scenario: installed wheel uses the pyo3 module."""
    native = sys.modules.get("pyrmathastroobs._native_pyo3")
    assert pyrmathastroobs.BACKEND == "pyo3"
    assert native is not None
    assert native.__file__ is not None
    location = Path(native.__file__)
    assert location.name.startswith("_native_pyo3.")
    assert location.suffix in {".so", ".pyd"}
    assert "site-packages" in location.parts, f"{location} is not the installed copy"
    assert pyrmathastroobs.airmass_plane_parallel is native.airmass_plane_parallel
    assert pyrmathastroobs.__version__ == "0.1.0"


@needs_wheel
def test_wheel_holds_the_pyo3_module_and_the_ctypes_layer() -> None:
    """Scenario: wheel holds the pyo3 module and the ctypes layer."""
    name = Path(WHEEL).name
    assert re.fullmatch(r"pyrmathastroobs-0\.1\.0-cp311-abi3-\w+\.whl", name), name
    members = set(zipfile.ZipFile(WHEEL).namelist())
    assert members & {"pyrmathastroobs/_native_pyo3.abi3.so", "pyrmathastroobs/_native_pyo3.pyd"}
    ctypes_layer = {"_native.py", "_functions.py", "_errors.py", "_types.py", "__init__.py"}
    assert {f"pyrmathastroobs/{file}" for file in ctypes_layer} <= members
    assert {"pyrmathastroobs/__init__.pyi", "pyrmathastroobs/py.typed"} <= members


def test_wheels_workflow_builds_with_maturin_and_publishes_on_py_tag() -> None:
    """Scenario: wheels workflow builds with maturin and publishes on a py-v tag."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    assert re.search(r"uses: PyO3/maturin-action@[0-9a-f]{40} ", text)
    assert "cibuildwheel" not in text
    pairs = set(re.findall(r"- os: (\S+)\n\s+arch: (\S+)", text))
    assert pairs >= BASE_PLATFORMS, f"missing platforms: {BASE_PLATFORMS - pairs}"
    assert "secrets" not in text
    uses = re.findall(r"uses: (\S+)", text)
    assert any(use.startswith("pypa/gh-action-pypi-publish@") for use in uses)
    for line in uses:
        assert re.fullmatch(r"[\w./-]+@[0-9a-f]{40}", line), f"action not pinned: {line}"
    assert 'tags: ["py-v*"]' in text
    assert text.count("id-token: write") == 1
    assert text.index("id-token: write") > text.index("\n  publish:\n")
    for word in ("upload-pypi", "twine", "pypi-token"):
        assert word not in text.lower(), word


def test_gate_wheel_step_is_not_skipped() -> None:
    """Scenario: gate wheel step runs and gate is green (the step text)."""
    gate = (ROOT / "tools/gate.sh").read_text(encoding="utf-8")
    step = gate.split('step "Python: wheel build', 1)[1].split("\nstep ", 1)[0]
    assert "SKIPPED" not in step
    assert "maturin build" in step
    assert "RICEMATH_ASTRO_OBS_EXPECT_BACKEND=pyo3" in step
    assert "test_replay.py" in step
    assert "timeout 60" in step
    assert "command -v maturin" in step, "a missing maturin fails the gate"


def test_docs_describe_the_compiled_module() -> None:
    """Scenario: docs describe the compiled module."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    assert "pyrmathastroobs-0.1.0-cp311-abi3-" in text
    assert "the wheel uses the compiled pyo3 module" in text.lower()
    section = text.split("## Call overhead", 1)[1].split("\n## ", 1)[0]
    assert "ctypes" in section
    assert "pyo3" in section
    assert re.search(r"\d+ ns", section)
