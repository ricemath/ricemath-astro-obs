"""Steps of features/ada_uncertain_docs.feature (plain pytest, no pytest-bdd here)."""

import importlib.util
import os
import re
import shutil
import subprocess
from pathlib import Path

import pytest

_SPEC = importlib.util.spec_from_file_location(
    "ada_uncertain_coverage", Path(__file__).with_name("test_bdd_ada_uncertain_coverage.py")
)
assert _SPEC is not None
assert _SPEC.loader is not None
_COVERAGE = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(_COVERAGE)
ROOT = _COVERAGE.ROOT
PAGE = ROOT / "docs" / "ada.md"


def declared_names() -> set[str]:
    """Step: the Ada names (as written in the specs) of the functions with a Measured form."""
    names = set()
    for spec in _COVERAGE.ADA_DIR.glob("*.ads"):
        text = re.sub(r"--[^\n]*", "", spec.read_text())
        for decl in re.finditer(_COVERAGE.DECL, text, re.IGNORECASE | re.DOTALL):
            body = decl.group(2)
            if re.search(r"\bMeasured\b", body) and re.search(r"\bPropagated\b", body):
                names.add(decl.group(1))
    return names


def test_the_page_names_each_function() -> None:
    """Scenario: The page names each function."""
    page = PAGE.read_text()  # Given the user page
    names = declared_names()  # When it is compared with the forms in ada/
    assert names
    absent = sorted(n for n in names if f"`{n}`" not in page)
    assert absent == []  # Then each is named


def _block(page: str, marker: str) -> str:
    match = re.search(re.escape(marker) + r"\n```\w+\n(.*?)```", page, re.DOTALL)
    assert match, marker
    return match.group(1)


def test_the_examples_run(tmp_path: Path) -> None:
    """Scenario: The examples run."""
    gprbuild = shutil.which("gprbuild")
    if gprbuild is None:
        pytest.skip("gprbuild is not installed")
    page = PAGE.read_text()  # Given the two examples of the page
    env = os.environ | {"RICEMATH_ADA_OBJ": str(tmp_path)}
    build = subprocess.run(  # When they are compiled against ada/
        ["/gprbuild", "-P", "ada/examples/example.gpr", "-p", "-q"],  # literal argv
        executable=gprbuild,  # argv[0] is only a name
        cwd=ROOT,
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert build.returncode == 0, build.stdout + build.stderr
    pairs = [
        (
            "doc_example",
            "<!-- example code of ada/examples/doc_example.adb -->",
            "<!-- expected output of ada/examples/example.adb -->",
            "example",
        ),
        (
            "doc_uncertain",
            "<!-- example code of ada/examples/doc_uncertain.adb -->",
            "<!-- expected output of ada/examples/doc_uncertain.adb -->",
            "doc_uncertain",
        ),
    ]
    for source, code_marker, out_marker, exe in pairs:
        code = (ROOT / "ada" / "examples" / f"{source}.adb").read_text()
        assert _block(page, code_marker) == code  # the page shows the file
        run = subprocess.run(
            ["/program"],  # argv[0] is only a name
            executable=str(tmp_path / "example" / exe),
            capture_output=True,
            text=True,
            check=False,
        )
        assert run.returncode == 0  # Then the program exits 0
        assert run.stdout == _block(page, out_marker)  # and prints what the page shows


def _ok(result: subprocess.CompletedProcess[str]) -> None:
    assert result.returncode == 0, result.stdout + result.stderr  # Then no change


def test_generated_pages_are_current() -> None:
    """Scenario: Generated pages are current."""
    python = shutil.which("python3")
    assert python is not None
    kw = {"executable": python, "cwd": ROOT, "capture_output": True, "text": True}
    # Given the finished change; When the generators run in check mode (argv[0] is only a name)
    _ok(subprocess.run(["/python3", "-I", "tools/gen_capi.py", "--check"], **kw, check=False))
    _ok(
        subprocess.run(
            ["/python3", "-I", "tools/gen_java_propagate.py", "--check"], **kw, check=False
        )
    )
    _ok(subprocess.run(["/python3", "-I", "tools/check_pages.py"], **kw, check=False))
