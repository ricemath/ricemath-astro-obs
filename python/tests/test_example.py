"""Check the Python example and its documented public API."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_astro_obs as package

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Extract the nonempty text block immediately after the example marker."""
    marker = f"<!-- expected output of {example} -->"
    assert document.count(marker) == 1
    match = re.match(r"\s*```text\n([^`]+)```", document.split(marker, 1)[1])
    assert match, f"missing output block for {example}"
    assert match[1].strip(), f"empty output block for {example}"
    return match[1]


def test_example_output_matches_python_and_c_documents() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    python_doc = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    c_doc = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    expected = expected_output(python_doc, "python/examples/example.py")
    assert expected == expected_output(c_doc, "capi/examples/example.c")
    result = subprocess.run(  # Documented repository example, with no shell.
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert result.stdout == expected
    assert not result.stderr


def test_document_sections_and_public_api() -> None:
    """Given the guide, when checked, then all required sections and exports appear."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    headings = re.findall(r"^## (.+)$", document, re.MULTILINE)
    assert {"Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"} <= set(
        headings
    )
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    rows = [line for line in api.splitlines() if line.startswith("| `")]
    names = {name for line in rows for name in re.findall(r"`(\w+)`", line.split("|")[1])}
    exports: list[str] = vars(package)["__all__"]
    assert names == set(exports)
    for name in exports:
        if name[0].islower():
            row = next(line for line in rows if f"`{name}`" in line.split("|")[1])
            assert f"`rm_astroobs_{name}`" in row
