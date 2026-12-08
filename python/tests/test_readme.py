"""Check the PyPI readme, the package metadata and the install text."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")


def test_example_output_matches_the_readme() -> None:
    """Given the readme, when its first Python block runs, then it prints the next block."""
    code, rest = README.split("```python\n", 1)[1].split("```", 1)
    expected = rest.split("```text\n", 1)[1].split("```", 1)[0]
    result = subprocess.run(  # The committed readme example, with no shell.
        [sys.executable, "-"],
        input=code,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert result.stdout == expected
    assert not result.stderr


def test_readme_sections_and_text() -> None:
    """Given the readme, when read, then sections, links and words follow the rules."""
    assert README.splitlines()[0] == "# pyrmathastroobs"
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathastroobs" in README
    # Inline links, reference definitions, autolinks and bare addresses.
    links = re.findall(r"\]\(([^)]*)\)|^\[[^\]]+\]:\s*(\S+)|<(\w+:[^>]*)>", README, re.MULTILINE)
    targets = [target for groups in links for target in groups if target]
    assert targets
    assert all(target.startswith("https://") for target in targets), targets
    assert "http://" not in README
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in README, word


def test_package_metadata_uses_the_readme_file() -> None:
    """Given pyproject.toml, when read, then it names the readme file and the project links."""
    text = (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])


def test_guide_install_section() -> None:
    """Given the guide, when read, then Install has the pip command and a source build."""
    guide = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    install = guide.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathastroobs" in install
    assert "maturin build --release --locked" in install
    assert "not yet published" not in guide
    assert "not published" not in guide
