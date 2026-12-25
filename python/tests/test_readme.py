"""Check the PyPI readme, the package metadata and the install text."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")


PAIRS = re.findall(r"```python\n([^`]*)```\n\nOutput:\n\n```text\n([^`]*)```", README, re.DOTALL)


def test_every_example_output_matches_the_readme() -> None:
    """Given the readme, when each Python block runs, then it prints the block after it."""
    assert len(PAIRS) >= 53 + 3
    env = {**os.environ, "PYTHONPATH": str(ROOT / "python")}
    for code, expected in PAIRS:
        result = subprocess.run(  # The committed readme example, with no shell.
            [sys.executable, "-"],
            input=code,
            capture_output=True,
            text=True,
            check=True,
            timeout=30,
            env=env,
            cwd=ROOT,
        )
        assert result.stdout == expected, code
        assert not result.stderr


DOUBLE_ONLY = frozenset(
    re.findall(
        r"^(\w+): ",
        (ROOT / "python/pyrmathastroobs/_functions.py")
        .read_text(encoding="utf-8")
        .split('_DOUBLE_ONLY_TABLE = """', 1)[1]
        .split('"""', 1)[0],
        re.MULTILINE,
    )
)


def test_every_public_function_has_a_section() -> None:
    """Given the stubs, when compared with the readme, then each function has all its parts."""
    stub = (ROOT / "python/pyrmathastroobs/__init__.pyi").read_text(encoding="utf-8")
    found = re.findall(r"^def (\w+)\(", stub, re.MULTILINE)
    # Each name has a plain overload and an uncertain overload; count it once.
    names = [n for n in dict.fromkeys(found) if not n.endswith("_f32")]
    assert len(names) == 83
    for name in names:
        section = README.split(f"### `{name}`\n", 1)[1].split("\n### ", 1)[0].split("\n## ", 1)[0]
        for part in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"- **{part}:**" in section, (name, part)
        if name not in DOUBLE_ONLY:
            assert f"`{name}_f32`" in section


def test_readme_sections_and_text() -> None:
    """Given the readme, when read, then sections, links and words follow the rules."""
    assert README.splitlines()[0] == "# pyrmathastroobs"
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Quick start",
        "Functions",
        "Same names with measured values",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathastroobs" in README
    # Inline links, reference definitions, autolinks and bare addresses.
    links = re.findall(r"\]\(([^)]*)\)|^\[[^\]]+\]:\s*(\S+)|<(\w+:[^>]*)>", README, re.MULTILINE)
    targets = [target for groups in links for target in groups if target]
    assert targets
    assert all(target.startswith(("https://", "#")) for target in targets), targets
    assert "http://" not in README
    for word in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        assert word not in README, word


def test_package_metadata_uses_the_readme_file() -> None:
    """Given pyproject.toml, when read, then it names the readme file and the project links."""
    text = (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    wanted = {"Homepage", "Documentation", "Repository", "Issues", "Changelog"}
    assert wanted <= set(project["urls"])


def test_guide_install_section() -> None:
    """Given the guide, when read, then Install has the pip command and a source build."""
    guide = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    install = guide.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathastroobs" in install
    assert "maturin build --release --locked" in install
    assert "not yet published" not in guide
    assert "not published" not in guide
