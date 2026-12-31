"""Tests of tools/bibliography.py on small sample trees: `python3 -I tests/bibliography/run.py`.

Each case builds a sample in a temporary folder, runs `--check` with `--root`, and tests the exit
code and the text. Standard library only; each case takes well under one second.
"""

from __future__ import annotations

import contextlib
import importlib.util
import io
import pathlib
import sys
import tempfile
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

TOOL = pathlib.Path(__file__).resolve().parent.parent.parent / "tools" / "bibliography.py"
SRC = "pub fn alpha(x: f64) -> f64 {\n    x\n}\n\npub fn beta(x: f64) -> f64 {\n    x\n}\n"
WORKS = (
    '[smith2000]\nkind = "paper"\nauthors = ["Smith, A."]\ntitle = "T"\nyear = 2000\n'
    'checked = "no"\n'
)
METHOD = "# Methods\n\n## alpha\n\nText.\n\n**Definition**: x.\n"
BETA_SECTION = "\n## beta\n\nText.\n"
DEF = '["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\nrefs = []\n'
PUB = (
    '["beta"]\nkind = "published"\nmethod = "docs/methods/m.md#beta"\n'
    'refs = [{work = "smith2000", locator = "p. 1", read = "direct", role = "formula"}]\n'
)
PUB_NONE = PUB.replace('"direct"', '"none"').replace('"p. 1"', '"missing"')
FUNCTIONS = "docs/bibliography/functions.toml"


def load_tool() -> ModuleType:
    """Load tools/bibliography.py as a module."""
    spec = importlib.util.spec_from_file_location("bibliography_tool", TOOL)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules["bibliography_tool"] = module
    spec.loader.exec_module(module)
    return module


def sample(files: dict[str, str]) -> pathlib.Path:
    """Write a sample tree from {relative path: text} and return its root."""
    root = pathlib.Path(tempfile.mkdtemp(prefix="bibtest-"))
    base = {
        "src/m.rs": SRC,
        "docs/bibliography/works.toml": WORKS,
        "docs/methods/m.md": METHOD + BETA_SECTION,
        FUNCTIONS: DEF + "\n" + PUB,
        "docs/missing-citations.txt": "",
        "docs/bibliography/first-gaps.txt": "",
    }
    base.update(files)
    for rel, text in base.items():
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(text)
    return root


def run(root: pathlib.Path, *flag: str) -> tuple[int, str]:
    """Run the tool on a sample and return the exit code and the output."""
    tool = load_tool()
    buffer = io.StringIO()
    with contextlib.redirect_stdout(buffer):
        code = tool.main(["--root", str(root), *flag])
    return code, buffer.getvalue()


def expect_fail(name: str, files: dict[str, str], *words: str) -> None:
    """Test that the check fails on a sample and that its text holds every word."""
    root = sample({})
    run(root, "--write")
    for rel, text in files.items():
        (root / rel).write_text(text)
    run(root, "--write")
    for rel, text in files.items():
        (root / rel).write_text(text)
    code, out = run(root, "--check")
    if code != 1:
        msg = f"{name}: expected failure, got {code}: {out}"
        raise AssertionError(msg)
    for w in words:
        if w not in out:
            msg = f"{name}: {w!r} not in {out}"
            raise AssertionError(msg)
    print(f"ok {name}")


def good_sample() -> None:
    """Test that a sample that follows the rules passes."""
    root = sample({})
    run(root, "--write")
    code, out = run(root, "--check")
    if code != 0:
        msg = f"good sample: {out}"
        raise AssertionError(msg)
    print("ok good sample")


def differing_file() -> None:
    """Test that --check writes the files that are not in git and does not compare them."""
    root = sample({})
    run(root, "--write")
    path = root / "docs/bibliography/works.bib"
    good = path.read_text()
    path.write_text("changed\n")
    code, out = run(root, "--check")
    if code != 0 or path.read_text() != good:
        msg = f"made file is not written by --check: {out}"
        raise AssertionError(msg)
    print("ok made file is written, not compared")



def generated_forms_use_plain_citations() -> None:
    """Check inherited citations while still requiring entries for handwritten suffixes."""
    tool = load_tool()
    root = sample({
        "src/generated/m.rs": "pub fn alpha_ratio() {}\npub fn alpha_f32() {}\n",
        "src/generated/nested/m.rs": "pub fn beta_ratio() {}\n",
        "src/manual.rs": "pub fn manual_ratio() {}\npub fn manual_f32() {}\n",
    })
    found = tool.public_functions(root)
    assert set(found) == {"alpha", "beta", "manual_ratio", "manual_f32"}, found
    print("ok generated forms inherit plain citations; handwritten forms remain checked")


def main() -> None:
    """Run every case."""
    generated_forms_use_plain_citations()
    good_sample()
    expect_fail("no entry and no gap", {FUNCTIONS: DEF}, "beta", "no entry")
    expect_fail(
        "complete function in the gap list",
        {
            "docs/missing-citations.txt": "alpha\twrong\n",
            "docs/bibliography/first-gaps.txt": "alpha\n",
        },
        "alpha",
        "complete",
    )
    expect_fail(
        "gap name not in first-gaps",
        {FUNCTIONS: DEF + "\n" + PUB_NONE, "docs/missing-citations.txt": "beta\tno source\n"},
        "beta",
        "first-gaps.txt",
    )
    expect_fail(
        "incomplete function not in the gap list",
        {FUNCTIONS: DEF + "\n" + PUB_NONE},
        "beta",
        "missing-citations.txt",
    )
    expect_fail(
        "name not in src",
        {FUNCTIONS: DEF + "\n" + PUB + '\n["gamma"]\nkind = "same-as"\nof = "alpha"\n'},
        "gamma",
        "does not exist",
    )
    expect_fail(
        "gap name not in src",
        {"docs/missing-citations.txt": "delta\tx\n", "docs/bibliography/first-gaps.txt": "delta\n"},
        "delta",
        "does not exist",
    )
    expect_fail(
        "ref names no work",
        {FUNCTIONS: DEF + "\n" + PUB.replace("smith2000", "nobody1999")},
        "nobody1999",
        "no work",
    )
    expect_fail(
        "via key missing",
        {FUNCTIONS: DEF + "\n" + PUB.replace('"direct"', '"via"')},
        "beta",
        "via",
    )
    expect_fail("heading missing", {"docs/methods/m.md": METHOD}, "beta", "heading")
    expect_fail(
        "locator missing",
        {FUNCTIONS: DEF + "\n" + PUB.replace('"p. 1"', '"missing"')},
        "beta",
        "locator",
    )
    differing_file()
    print("bibliography tests: OK")


if __name__ == "__main__":
    main()
