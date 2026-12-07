"""Steps of features/pyo3_errors.feature: pyo3 and ctypes layers raise the same errors.

The gate step "Python: pyo3 module and error parity" builds the module and sets
RICEMATH_ASTRO_OBS_PYO3_DIR to the folder of `_native_pyo3.abi3.so`.
Without it the module is skipped.
"""

import importlib
import json
import os
import subprocess
import tomllib
from pathlib import Path
from types import ModuleType

import pyrmastroobs
import pytest
from pyrmastroobs import _errors
from pyrmastroobs._native import Detail

PYO3_DIR = os.environ.get("RICEMATH_ASTRO_OBS_PYO3_DIR", "")
if not PYO3_DIR:
    pytest.skip("RICEMATH_ASTRO_OBS_PYO3_DIR is not set", allow_module_level=True)

pytest_bdd = pytest.importorskip("pytest_bdd")
given, when, then, scenarios = (
    pytest_bdd.given,
    pytest_bdd.when,
    pytest_bdd.then,
    pytest_bdd.scenarios,
)

ROOT = Path(__file__).resolve().parents[2]
MODULE = "pyrmastroobs._native_pyo3"
EXCLUDE_LINE = 'exclude = ["python/pyo3"]'
CLASS_NAMES = (
    "AstroObsError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
# Status codes: each kind, positions 0 to 3 of an invalid input, and a kind that has no class.
STATUSES = (1, 2, 3, 4, 5, 1 + 256, 1 + 512, 1 + 768, 1 + 1024, 9)

scenarios("features/pyo3_errors.feature")


def load_pyo3() -> ModuleType:
    """Import pyrmastroobs._native_pyo3 from the folder of the built module."""
    if PYO3_DIR not in pyrmastroobs.__path__:
        pyrmastroobs.__path__.append(PYO3_DIR)
    return importlib.import_module(MODULE)


def raised_by(call: object, *args: int) -> BaseException:
    """Return the exception that `call(*args)` raises."""
    with pytest.raises(BaseException, match=r"(?s).*") as info:
        call(*args)  # type: ignore[operator]
    return info.value


def fields_of(error: BaseException) -> dict[str, object]:
    """Field values of an error that do not depend on the detail text."""
    keys = ("status", "kind", "kind_name", "position")
    return {key: getattr(error, key) for key in keys}


# New step: reads the manifest of the new pyo3 package; no existing step reads it.
@given("the pyo3 package manifest", target_fixture="manifest")
def pyo3_manifest() -> dict:
    """Parse python/pyo3/Cargo.toml."""
    return tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))


# New step: lists the root workspace with cargo metadata; no existing step does.
@when("the root workspace members are listed", target_fixture="members")
def root_members() -> list[str]:
    """Manifest paths of the root workspace packages."""
    result = subprocess.run(  # Fixed repository tool, with no shell.
        ["/usr/bin/env", "cargo", "metadata", "--offline", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=50,
    )
    return [p["manifest_path"] for p in json.loads(result.stdout)["packages"]]


# New step: checks the pyo3 package against the root workspace; no existing step does.
@then("the pyo3 package is a cdylib with abi3-py311 that the root workspace does not build")
def pyo3_outside_root(manifest: dict, members: list[str]) -> None:
    """Check the package is a cdylib with abi3-py311, own lock file, and no root member."""
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    assert {"abi3-py311", "extension-module"} <= set(manifest["dependencies"]["pyo3"]["features"])
    assert "workspace" in manifest
    assert (ROOT / "python/pyo3/Cargo.lock").is_file()
    assert members
    assert not any("python/pyo3" in path for path in members)
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert "python/pyo3" in root["workspace"]["exclude"]


# New step: finds the commit that added the exclude entry; no existing step reads git history.
@given("the root Cargo.toml diff of the change that excludes python/pyo3", target_fixture="change")
def exclude_change() -> str:
    """Return the Cargo.toml patch of the change that added the exclude entry."""
    log = subprocess.run(  # Fixed repository tool, with no shell.
        [
            "/usr/bin/env",
            "git",
            "log",
            "--reverse",
            "-p",
            "--unified=0",
            "--format=commit:%H",
            "-S",
            'exclude = ["python/pyo3"]',
            "--",
            "Cargo.toml",
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=50,
    ).stdout
    if log.strip():
        return log.split("commit:")[1]
    return subprocess.run(  # Fixed repository tool, with no shell; uncommitted work tree.
        ["/usr/bin/env", "git", "diff", "--unified=0", "HEAD", "--", "Cargo.toml"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=50,
    ).stdout


# New step: takes the changed Cargo.toml lines of that change; no existing step does.
@when("it is compared with the base", target_fixture="diff_lines")
def compare_with_base(change: str) -> list[str]:
    """Return the changed lines of Cargo.toml in that change."""
    return [
        line
        for line in change.splitlines()
        if line[:1] in "+-" and not line.startswith(("+++", "---"))
    ]


# New step: asserts the one-line Cargo.toml change; no existing step does.
@then("the only change is the workspace exclude entry for python/pyo3")
def only_exclude(diff_lines: list[str]) -> None:
    """Check one added line, the exclude entry, and no removed line."""
    assert diff_lines == [f"+{EXCLUDE_LINE}"]


# New step: gives the built pyo3 module; no existing step loads it.
@given("the built pyo3 module", target_fixture="pyo3_dir")
def built_module() -> Path:
    """Return the folder of the built module."""
    folder = Path(PYO3_DIR)
    assert (folder / "_native_pyo3.abi3.so").is_file()
    return folder


# New step: imports the module by its package name; no existing step does.
@when("pyrmastroobs._native_pyo3 is imported", target_fixture="module")
def import_module(pyo3_dir: Path) -> ModuleType:
    """Import the module."""
    assert pyo3_dir.is_dir()
    return load_pyo3()


# New step: checks the module name; no existing step does.
@then("the module name is pyrmastroobs._native_pyo3")
def module_name(module: ModuleType) -> None:
    """Check the module has the full package name."""
    assert module.__name__ == MODULE
    assert getattr(pyrmastroobs, "_native_pyo3", module) is module


# New step: pairs each pyo3 class with the ctypes class of the same name; no existing step does.
@when(
    "each exception class is compared with python/pyrmastroobs/_errors.py", target_fixture="pairs"
)
def class_pairs(pyo3_dir: Path) -> list[tuple[type, type]]:
    """(ctypes class, pyo3 class) for each class name."""
    assert pyo3_dir.is_dir()
    module = load_pyo3()
    return [(getattr(_errors, name), getattr(module, name)) for name in CLASS_NAMES]


# New step: compares name, bases, fields and status numbers; no existing step does.
@then("the name, base classes, fields and status number are equal")
def classes_equal(pairs: list[tuple[type, type]]) -> None:
    """Check name, base names, instance fields and status kind of each class pair."""
    module = load_pyo3()
    status_of = {cls.__name__: int(kind) for kind, cls in vars(_errors)["_CLASSES"].items()}
    pyo3_status_of = {cls.__name__: kind for kind, cls in vars(module)["_CLASSES"].items()}
    assert pyo3_status_of == status_of
    for ctypes_class, pyo3_class in pairs:
        assert pyo3_class.__name__ == ctypes_class.__name__
        assert pyo3_class.__module__ == MODULE
        assert [b.__name__ for b in pyo3_class.__bases__] == [
            b.__name__ for b in ctypes_class.__bases__
        ]
        status = status_of.get(ctypes_class.__name__, 1)
        ctypes_error = ctypes_class(status, Detail())
        pyo3_error = pyo3_class(status)
        assert sorted(vars(pyo3_error)) == sorted(vars(ctypes_error))
        assert fields_of(pyo3_error) == fields_of(ctypes_error)


# New step: raises each status through both layers; no existing step does.
@when("the pyo3 module raises the Rust error of each C status", target_fixture="raised")
def raise_each(pyo3_dir: Path) -> list[tuple[BaseException, BaseException]]:
    """(ctypes error, pyo3 error) for each status code."""
    assert pyo3_dir.is_dir()
    module = load_pyo3()
    return [
        (
            raised_by(_errors.check, status, Detail()),
            raised_by(vars(module)["_raise_status"], status),
        )
        for status in STATUSES
    ]


# New step: compares the raised classes; no existing step does.
@then("the raised class is the class that the ctypes layer raises for that status")
def same_classes(raised: list[tuple[BaseException, BaseException]]) -> None:
    """Check class name, pyo3 class of the module, and status fields."""
    module = load_pyo3()
    for ctypes_error, pyo3_error in raised:
        assert type(pyo3_error).__name__ == type(ctypes_error).__name__
        assert type(pyo3_error) is getattr(module, type(ctypes_error).__name__)
        assert fields_of(pyo3_error) == fields_of(ctypes_error)


# New step: reads the gate script; no existing step does.
@given("the gate script tools/gate.sh", target_fixture="gate_text")
def gate_script() -> str:
    """Text of tools/gate.sh."""
    return (ROOT / "tools/gate.sh").read_text(encoding="utf-8")


# New step: cuts out the pyo3 step of the gate; no existing step does.
@when("its pyo3 step is read", target_fixture="pyo3_step")
def pyo3_step(gate_text: str) -> str:
    """Lines of the gate step "Python: pyo3 module and error parity"."""
    start = gate_text.index('step "Python: pyo3 module and error parity"')
    end = gate_text.index("\nstep ", start + 1)
    return gate_text[start:end]


# New step: checks the commands of the pyo3 gate step; no existing step does.
@then("it builds python/pyo3 offline and locked and runs the error-parity tests")
def gate_step_commands(pyo3_step: str) -> None:
    """Check the step builds with --offline --locked and runs this step module."""
    assert "--manifest-path python/pyo3/Cargo.toml" in pyo3_step
    assert "--offline --locked" in pyo3_step
    assert "python/tests/test_bdd_pyo3_errors.py" in pyo3_step
    assert "--durations" in pyo3_step
