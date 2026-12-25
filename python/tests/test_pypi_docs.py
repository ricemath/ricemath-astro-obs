"""Check the documents that the PyPI page links to."""

import inspect
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pyrmathastroobs as package
import pytest

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-astro-obs/blob/main/"
DOCS = ("docs/python-install.md", "docs/python-wheels.md", "docs/python-notes.md")
RUNNABLE = ("docs/python-install.md", "docs/python-notes.md")


def read(name: str) -> str:
    """Return the text of a repository file."""
    return (ROOT / name).read_text(encoding="utf-8")


def python_blocks() -> list[object]:
    """Return one test case for each Python block that must run."""
    cases: list[object] = []
    for name in RUNNABLE:
        blocks = re.findall(r"^```python\n(.*?)^```", read(name), re.MULTILINE | re.DOTALL)
        cases += [
            pytest.param(code, id=f"{Path(name).stem}-{number}")
            for number, code in enumerate(blocks)
            if code.split("\n", 1)[0] != "# not run"
        ]
    return cases


@pytest.mark.parametrize("name", DOCS)
def test_document_title_links_and_words(name: str) -> None:
    """Given a document, when read, then it has a title, good links and no banned text."""
    text = read(name)
    assert text.startswith("# ")
    for target in re.findall(r"\]\(([^)\s]+)\)", text):
        if not target.startswith(("https://", "#")):
            assert (ROOT / name).parent.joinpath(target.split("#")[0]).is_file(), target
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in text, word


def test_project_urls_and_readme_links() -> None:
    """Given the metadata and the readme, when read, then they link the documents."""
    urls = tomllib.loads(read("python/pyproject.toml"))["project"]["urls"]
    assert urls["Install"] == BASE + DOCS[0]
    assert urls["Wheels"] == BASE + DOCS[1]
    assert urls["Python notes"] == BASE + DOCS[2]
    assert urls["Changelog"] == BASE + "CHANGELOG.md"
    assert all(url.startswith("https://") for url in urls.values())
    install = read("python/README.md").split("## Install\n", 1)[1].split("\n## ", 1)[0]
    for name in DOCS:
        assert BASE + name in install, name


DOUBLE_ONLY_SELECTORS = frozenset(
    [
        "air_refractivity",
        "air_wavelength_from_vacuum",
        "vacuum_wavelength_from_air",
        "dust_extinction_ratio",
        "dust_extinction_coefficient",
        "dust_extinction_magnitude",
        "velocity_from_redshift",
        "redshift_from_velocity",
        "velocity_from_wavelength",
    ]
)


@pytest.mark.parametrize("bad", [float("nan"), float("inf"), float("-inf")])
def test_notes_claim_on_nan_and_infinity(bad: float) -> None:
    """Given any scalar parameter, when it is not finite, then InvalidInputError is raised."""
    for name, function in vars(package)["FUNCTIONS"].items():
        if name.startswith(("langley_fit", "magnitude_total")):
            continue
        count = len(inspect.signature(function).parameters)
        for position in range(count):
            if position == 0 and name in DOUBLE_ONLY_SELECTORS:
                continue
            arguments: list[float | list[float]] = [0.5] * count
            if name in DOUBLE_ONLY_SELECTORS:
                arguments[0] = 0
            if name.startswith(
                ("ozone_cross_section_interpolated", "ozone_optical_depth_from_table")
            ):
                tables = [[0.1, 1.0], [0.5, 0.6]]
                arguments[:2] = tables
                if position < 2:
                    tables[position][0] = bad
                else:
                    arguments[position] = bad
            else:
                arguments[position] = bad
            with pytest.raises(package.InvalidInputError):
                function(*arguments)


@pytest.mark.parametrize("code", python_blocks())
def test_python_block_runs(code: str) -> None:
    """Given a Python block, when it runs, then it has no error."""
    result = subprocess.run(  # A committed document block, with no shell.
        [sys.executable, "-"],
        input=code,
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr
