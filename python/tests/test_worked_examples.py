"""Run each Python block on the worked examples page and compare its output."""

from __future__ import annotations

from pathlib import Path
import subprocess
import sys


def test_worked_examples_python_blocks_print_the_documented_results() -> None:
    """Run each documented Python program and compare its output block."""
    page = Path(__file__).resolve().parents[2] / "docs/pages/examples.md"
    if not page.parent.is_dir():
        print("SKIP: docs/pages is not included in this package")
        return
    text = page.read_text(encoding="utf-8")
    pairs = []
    for section in text.split("## ")[1:]:
        if "```python\n" not in section:
            continue
        code = section.split("```python\n", 1)[1].split("\n```", 1)[0]
        output = section.split("Printed result:\n\n```text\n", 1)[1].split("\n```", 1)[0]
        pairs.append((code, output))
    assert len(pairs) == 3
    for code, expected in pairs:
        result = subprocess.run(
            [sys.executable, "-c", code],
            check=True,
            capture_output=True,
            text=True,
            timeout=10,
            cwd=page.parents[2],
        )
        assert result.stdout.rstrip("\n") == expected
