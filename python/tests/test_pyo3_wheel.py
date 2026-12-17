"""Checks of the maturin wheel, the wheels workflow, the gate wheel step and docs/python.md.

The gate runs this file twice: in the checkout (workflow, gate and docs checks) and in the fresh
virtual environment of the installed wheel, with RICEMATH_ASTRO_OBS_WHEEL set to the wheel path
(wheel content and installed module checks).
"""

import os
import re
import sys
import tomllib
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
    assert pyrmathastroobs.__version__ == "0.1.1"


def wheel_name_ok(name: str) -> bool:
    """Return True when name is pyrmathastroobs-<version>-cp311-abi3-<platform tag>.whl.

    The version is read from python/pyproject.toml (not a literal). A platform tag may be
    compound (dot-separated, as manylinux wheels use: manylinux2014_x86_64.manylinux_2_17_x86_64).
    """
    with (ROOT / "python/pyproject.toml").open("rb") as handle:
        version = str(tomllib.load(handle)["project"]["version"])
    tag = r"[A-Za-z0-9_]+(\.[A-Za-z0-9_]+)*"
    pattern = rf"pyrmathastroobs-{re.escape(version)}-cp311-abi3-{tag}\.whl"
    return re.fullmatch(pattern, name) is not None


def _project_version() -> str:
    """Return the project version from python/pyproject.toml."""
    text = (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
    return str(tomllib.loads(text)["project"]["version"])


def test_wheel_name_check_accepts_compound_and_plain_platform_tags() -> None:
    """Scenario: wheel name check accepts compound platform tags and the metadata version."""
    version = _project_version()
    good = [
        f"pyrmathastroobs-{version}-cp311-abi3-manylinux2014_x86_64.manylinux_2_17_x86_64.whl",
        f"pyrmathastroobs-{version}-cp311-abi3-macosx_11_0_arm64.whl",
        f"pyrmathastroobs-{version}-cp311-abi3-win_amd64.whl",
    ]
    for name in good:
        assert wheel_name_ok(name), name


def test_wheel_name_check_rejects_wrong_names() -> None:
    """Scenario: wheel name check fails a wrong name."""
    version = _project_version()
    bad = [
        "pyrmathastroobs-0.0.0-cp311-abi3-win_amd64.whl",
        f"pyrmathastroobs-{version}-cp312-cp312-win_amd64.whl",
        f"pyrmathastroobs-{version}-cp311-abi3-manylinux_2_17_x86_64.whl.zip",
        f"otherpkg-{version}-cp311-abi3-win_amd64.whl",
        f"pyrmathastroobs-{version}-cp311-abi3-bad tag.whl",
    ]
    for name in bad:
        assert not wheel_name_ok(name), name


@needs_wheel
def test_wheel_holds_the_pyo3_module_and_the_ctypes_layer() -> None:
    """Scenario: wheel holds the pyo3 module and the ctypes layer."""
    name = Path(WHEEL).name
    assert wheel_name_ok(name), name
    members = set(zipfile.ZipFile(WHEEL).namelist())
    assert members & {"pyrmathastroobs/_native_pyo3.abi3.so", "pyrmathastroobs/_native_pyo3.pyd"}
    ctypes_layer = {"_native.py", "_functions.py", "_errors.py", "_types.py", "__init__.py"}
    assert {f"pyrmathastroobs/{file}" for file in ctypes_layer} <= members
    assert {"pyrmathastroobs/__init__.pyi", "pyrmathastroobs/py.typed"} <= members


def test_wheels_workflow_builds_with_maturin_and_publishes_on_py_tag() -> None:
    """Scenario: wheels workflow builds with maturin and publishes on a py-v tag."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    # The build job calls the shared wheel workflow (maturin, every platform) at a full commit id.
    assert re.search(
        r"uses: ricemath/ricemath-beams/\.github/workflows/platform-wheels\.yml@[0-9a-f]{40} ", text)
    assert "cibuildwheel" not in text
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
    assert "pyrmathastroobs-0.1.1-cp311-abi3-" in text
    assert "the wheel uses the compiled pyo3 module" in text.lower()
    section = text.split("## Call overhead", 1)[1].split("\n## ", 1)[0]
    assert "ctypes" in section
    assert "pyo3" in section
    assert re.search(r"\d+ ns", section)
