"""Refuse a version number on a pip or npm install line of the user documentation.

The install command always takes the newest registry release, so a number on the
line goes stale with each release. A line that matches `pip install` or `npm install`
must not contain a version of the form 0.0.0 (digits, dot, digits, dot, digits).

Standard library only. Usage: python3 -I tools/check_install_versions.py [--self-test]
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOC_FILES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "perl/README.md",
]
DOC_FOLDERS = ["docs"]

INSTALL = re.compile(r"\b(?:pip|npm)\s+install\b")
VERSION = re.compile(r"\b\d+\.\d+\.\d+\b")


def bad_lines(text: str) -> list[tuple[int, str]]:
    """Return (line_number, line) for each install line that names a version."""
    return [
        (number, line.strip())
        for number, line in enumerate(text.splitlines(), start=1)
        if INSTALL.search(line) and VERSION.search(line)
    ]


def doc_paths(root: Path) -> list[Path]:
    """Return the existing user documentation files to check."""
    paths = [root / name for name in DOC_FILES]
    for folder in DOC_FOLDERS:
        paths.extend(sorted((root / folder).rglob("*.md")))
    return [p for p in paths if p.is_file()]


def self_test() -> None:
    """Check the pattern on known good and bad lines."""
    assert bad_lines("pip install pyrmathastroobs==0.0.0") == [
        (1, "pip install pyrmathastroobs==0.0.0"),
    ]
    assert bad_lines("`npm install @ricemath/astro-obs` (0.0.0)")
    assert bad_lines("go get ricemath.com/astro-obs@v0.1.2") == []
    assert bad_lines("pip install pyrmathastroobs") == []
    assert bad_lines("Release 0.1.2 of the crate") == []
    print("check_install_versions: self-test passed")


def main(argv: list[str]) -> int:
    """Run the check over the user documentation; return the exit status."""
    if "--self-test" in argv:
        self_test()
        return 0
    failures = [
        f"{path.relative_to(ROOT)}:{number}: {line}"
        for path in doc_paths(ROOT)
        for number, line in bad_lines(path.read_text(encoding="utf-8"))
    ]
    if failures:
        for failure in failures:
            print(
                f"check_install_versions: install line names a version: {failure}",
                file=sys.stderr,
            )
        print(
            "check_install_versions: remove the version number from these install lines",
            file=sys.stderr,
        )
        return 1
    print("check_install_versions: no install line names a version")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
