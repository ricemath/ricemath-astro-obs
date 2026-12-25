"""Tests of tools/bibliography.py on small sample trees: `python3 -I tests/bibliography/run.py`.

Each case builds a sample under a temporary folder, runs `--check` with `--root`, and tests the exit code
and the text. Standard library only; the run takes well under one second a case.
"""
from __future__ import annotations

import pathlib
import subprocess
import sys
import tempfile

TOOL = pathlib.Path(__file__).resolve().parent.parent.parent / "tools" / "bibliography.py"
SRC = "pub fn alpha(x: f64) -> f64 {\n    x\n}\n\npub fn beta(x: f64) -> f64 {\n    x\n}\n"
WORKS = '[smith2000]\nkind = "paper"\nauthors = ["Smith, A."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
METHOD = "# Methods\n\n## alpha\n\nText.\n\n**Definition**: x.\n"
DEF = '["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\nrefs = []\n'
PUB = '["beta"]\nkind = "published"\nmethod = "docs/methods/m.md#beta"\nrefs = [{work = "smith2000", locator = "p. 1", read = "direct", role = "formula"}]\n'


def sample(files: dict[str, str]) -> pathlib.Path:
    """Write a sample tree from {relative path: text} and return its root."""
    root = pathlib.Path(tempfile.mkdtemp(prefix="bibtest-"))
    base = {"src/m.rs": SRC, "docs/bibliography/works.toml": WORKS, "docs/methods/m.md": METHOD + "\n## beta\n\nText.\n",
            "docs/bibliography/functions.toml": DEF + "\n" + PUB, "docs/missing-citations.txt": "",
            "docs/bibliography/first-gaps.txt": ""}
    base.update(files)
    for rel, text in base.items():
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(text)
    return root


def run(root: pathlib.Path, *flag: str) -> tuple[int, str]:
    """Run the tool on a sample and return the exit code and the output."""
    p = subprocess.run([sys.executable, "-I", str(TOOL), "--root", str(root), *flag], capture_output=True, text=True, check=False)
    return p.returncode, p.stdout + p.stderr


def expect_fail(name: str, files: dict[str, str], *words: str) -> None:
    """The check must fail and its text must hold every word."""
    root = sample(files)
    run(root, "--write")
    # a write may need the sample to pass first; put the written files in place, then break it again
    for rel, text in files.items():
        (root / rel).write_text(text)
    code, out = run(root, "--check")
    assert code == 1, f"{name}: expected failure, got {code}: {out}"
    for w in words:
        assert w in out, f"{name}: {w!r} not in {out}"
    print(f"ok {name}")


def main() -> None:
    """Run every case."""
    root = sample({})
    code, out = run(root, "--write")
    assert code == 0, f"good sample: write failed: {out}"
    code, out = run(root, "--check")
    assert code == 0, f"good sample: {out}"
    print("ok good sample")
    expect_fail("no entry and no gap", {"docs/bibliography/functions.toml": DEF}, "beta", "no entry")
    expect_fail("complete function in the gap list", {"docs/missing-citations.txt": "alpha\twrong\n", "docs/bibliography/first-gaps.txt": "alpha\n"}, "alpha", "complete")
    expect_fail("gap name not in first-gaps", {"docs/bibliography/functions.toml": DEF + "\n" + PUB.replace('"direct"', '"none"').replace('"p. 1"', '"missing"'),
                                               "docs/missing-citations.txt": "beta\tno source\n"}, "beta", "first-gaps.txt")
    expect_fail("incomplete function not in the gap list", {"docs/bibliography/functions.toml": DEF + "\n" + PUB.replace('"direct"', '"none"').replace('"p. 1"', '"missing"')}, "beta", "missing-citations.txt")
    expect_fail("name not in src", {"docs/bibliography/functions.toml": DEF + "\n" + PUB + '\n["gamma"]\nkind = "same-as"\nof = "alpha"\n'}, "gamma", "does not exist")
    expect_fail("gap name not in src", {"docs/missing-citations.txt": "delta\tx\n", "docs/bibliography/first-gaps.txt": "delta\n"}, "delta", "does not exist")
    expect_fail("ref names no work", {"docs/bibliography/functions.toml": DEF + "\n" + PUB.replace("smith2000", "nobody1999")}, "nobody1999", "no work")
    expect_fail("via key missing", {"docs/bibliography/functions.toml": DEF + "\n" + PUB.replace('"direct"', '"via"')}, "beta", "via")
    expect_fail("heading missing", {"docs/methods/m.md": METHOD}, "beta", "heading")
    expect_fail("locator missing", {"docs/bibliography/functions.toml": DEF + "\n" + PUB.replace('"p. 1"', '"missing"'),
                                    "docs/missing-citations.txt": ""}, "beta", "locator")
    root = sample({})
    run(root, "--write")
    (root / "docs/bibliography/works.bib").write_text("changed\n")
    code, out = run(root, "--check")
    assert code == 1 and "works.bib" in out, f"written file differs: {out}"
    print("ok written file differs")
    print("bibliography tests: OK")


if __name__ == "__main__":
    main()
