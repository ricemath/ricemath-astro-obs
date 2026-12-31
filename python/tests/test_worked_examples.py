"""Run each Python block on the worked examples page and compare its output."""

from __future__ import annotations

import contextlib
import io
from pathlib import Path


def test_worked_examples_python_blocks_print_the_documented_results() -> None:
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
        stream = io.StringIO()
        with contextlib.redirect_stdout(stream):
            exec(compile(code, str(page), "exec"), {})
        assert stream.getvalue().rstrip("\n") == expected
