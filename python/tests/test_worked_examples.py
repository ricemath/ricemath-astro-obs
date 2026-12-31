"""Run each Python block on the worked examples page and compare its output."""

from __future__ import annotations

from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from _pytest.pytester import Pytester

pytest_plugins = ["pytester"]


def test_worked_examples_python_blocks_print_the_documented_results(pytester: Pytester) -> None:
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
    generated = []
    for number, (code, expected) in enumerate(pairs):
        generated.append(
            f"def test_example_{number}(capsys):\n"
            f"{''.join('    ' + line + chr(10) for line in code.splitlines())}"
            f"    assert capsys.readouterr().out.rstrip('\\n') == {expected!r}\n"
        )
    pytester.makepyfile("\n".join(generated))
    result = pytester.runpytest("-q")
    result.assert_outcomes(passed=3)
