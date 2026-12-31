"""Run each Python block on the worked examples page and compare its output."""

from __future__ import annotations

import runpy
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory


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
    with TemporaryDirectory() as directory:
        for number, (code, expected) in enumerate(pairs):
            example = Path(directory) / f"example_{number}.py"
            example.write_text(code, encoding="utf-8")
            output = StringIO()
            with redirect_stdout(output):
                runpy.run_path(str(example))
            assert output.getvalue().rstrip("\n") == expected
