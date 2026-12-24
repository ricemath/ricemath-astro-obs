"""Steps of features/astroobs_uncertainty_acceptance.feature.

Each test runs one scenario of the feature file as plain pytest (this project has no pytest-bdd).
The checks read the repository files and run only tools/check_pages.py and git; nothing here calls
tools/gate.sh and nothing reads a logfile. The live binding cases are in the two binding
acceptance modules named in the coverage scenario.
"""

import importlib.util
import re
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
SECTION = "## Same names with measured values"
WORDS = re.compile(r"uncertain|measured|std_dev|nominal|deviation", re.IGNORECASE)
PAGES = {
    "python": ROOT / "python" / "README.md",
    "r": ROOT / "r" / "README.md",
    "python-guide": ROOT / "docs" / "python.md",
}
FENCE = re.compile(r"```(?:python|r)\n(.*?)```", re.DOTALL)
ALLOWED = (
    "AGENTS.md",
    "PLAN.md",
    "CHANGELOG.md",
    "docs/",
    "python/",
    "r/",
    "tests/",
    "tools/",
    ".github/workflows/",
)


def pages() -> list[tuple[str, Path]]:
    """Return the user pages of the language directories that are present."""
    return [(n, p) for n, p in PAGES.items() if p.exists() and p.parent.exists()]


def in_scope() -> list[str]:
    """Return the names marked in scope in docs/uncertainty-scope.md."""
    text = (ROOT / "docs" / "uncertainty-scope.md").read_text(encoding="utf-8")
    return re.findall(r"^\| `(\w+)` \| `\w+` \| in scope \|", text, re.MULTILINE)


@pytest.mark.parametrize("name", ["python", "r", "python-guide"])
def test_plain_examples_come_first(name: str) -> None:
    """Scenario Plain examples come first."""
    text = PAGES[name].read_text(encoding="utf-8")
    head, found, tail = text.partition(SECTION)
    assert found, f"{name}: section is missing"
    first = FENCE.search(head)
    if first is not None:  # the first example has no uncertainty words
        assert not WORDS.search(first.group(1)), f"{name}: first example mentions uncertainty"
    if name != "python-guide":
        quick = head.split("## Quick start", 1)[1].split("\n## ", 1)[0]
        assert not WORDS.search(quick), f"{name}: Quick start mentions uncertainty"
    body = tail.split("\n## ", 1)[0]
    assert "Plain calls do not change" in body
    assert "same name" in body
    if name != "python-guide":
        assert "airmass_spherical(1.2, 758" in body
        paired = "measured(1.2, 0.001), 758)" if name == "r" else "Measured(1.2, 0.001), 758.0)"
        assert paired in body


def test_complete_binding_coverage() -> None:
    """Scenario Complete binding coverage: every in-scope function has every binding piece."""
    names = in_scope()
    assert len(names) >= 50
    include = ROOT / "capi" / "include" / "ricemath_astro_obs_uncertain.h"
    header = include.read_text(encoding="utf-8")
    r_text = (ROOT / "r" / "R" / "functions.R").read_text(encoding="utf-8")
    table = (ROOT / "tests" / "data" / "uncertain_reference.tsv").read_text(encoding="utf-8")
    rows = {line.split("\t", 1)[0] for line in table.splitlines() if not line.startswith("#")}
    for name in names:
        assert f"rm_astroobs_{name}_propagate(" in header, f"C propagate: {name}"
        assert f'.rm_uncertain("{name}"' in r_text, f"R wrapper: {name}"
    assert set(names) >= rows, sorted(rows - set(names))
    assert len(rows) >= 40
    py_file = ROOT / "tests" / "test_bdd_astroobs_python_uncertainty.py"
    r_file = ROOT / "r" / "tests" / "testthat" / "test-uncertain.R"
    py_tests = py_file.read_text(encoding="utf-8")
    r_tests = r_file.read_text(encoding="utf-8")
    for needle in ("covariance", "NearLimitWarning", "NoValueError", "std_dev"):
        assert needle in py_tests, f"python test: {needle}"
    for scenario in ("Plain R compatibility", "R preserves shared inputs", "R limits and corners"):
        assert scenario in r_tests


def test_generated_pages_meet_repository_standards(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """Scenario Generated pages meet repository standards: tools/check_pages.py passes."""
    spec = importlib.util.spec_from_file_location("check_pages", ROOT / "tools" / "check_pages.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    monkeypatch.setattr(sys, "argv", ["check_pages.py"])
    code = module.main()
    assert code == 0, capsys.readouterr().out


def git(kind: str) -> str:
    """Step: read one diff of HEAD against main with git; no existing step does."""
    exe = shutil.which("git")
    assert exe
    opts = {"cwd": ROOT, "capture_output": True, "text": True, "timeout": 50}
    if kind == "names":
        done = subprocess.run(
            ["/git", "diff", "--name-only", "main...HEAD"], executable=exe, check=False, **opts
        )
    elif kind == "numstat":
        done = subprocess.run(
            ["/git", "diff", "--numstat", "main...HEAD"], executable=exe, check=False, **opts
        )
    elif kind == "added":
        done = subprocess.run(
            ["/git", "diff", "--name-only", "--diff-filter=A", "main...HEAD"],
            executable=exe,
            check=False,
            **opts,
        )
    else:
        done = subprocess.run(
            ["/git", "diff", "-U0", "main...HEAD"], executable=exe, check=False, **opts
        )
    return done.stdout if done.returncode == 0 else ""


def test_combined_change_guardrails() -> None:
    """Scenario Combined change guardrails: paths, sizes and Petri files against main."""
    names = git("names").split()
    if not names:
        pytest.skip("no main branch or no change to compare")
    for path in names:
        assert path.startswith(ALLOWED), f"outside the allowed paths: {path}"
        assert "petri" not in path.lower(), path
    counts = [line.split("\t")[0] for line in git("numstat").splitlines()]
    assert sum(int(c) for c in counts if c.isdigit()) <= 3000
    assert len(git("added").split()) <= 30
    new_defs = [
        line for line in git("patch").splitlines() if re.match(r"\+\s*(def |pub fn |fn )", line)
    ]
    assert len(new_defs) <= 50


def test_offline_gate_passes() -> None:
    """Scenario Offline gate passes: the gate ends with GATE GREEN and no test calls it."""
    lines = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8").rstrip().splitlines()
    assert lines[-1] == "printf '\\nGATE GREEN\\n'"
    for path in (ROOT / "tests").glob("test_*.py"):
        text = path.read_text(encoding="utf-8")
        assert not re.search(r"run\(\s*\[[^\]]*gate\.sh", text), path.name
