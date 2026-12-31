"""Check that the text for users has no words from the work on the library.

Run by tools/gate.sh. It reads the user pages, the citation fields of spec/ and the doc comments of
src/, and it fails, with file and line, on:
- "plan row" and "plan rows";
- a task name: ASTROOBS- followed by hyphen-joined capital words (e.g. ASTROOBS-OZONE-RS);
- "Row " or "task " before a word in capitals that starts with ASTROOBS-.

It does not read cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/
or docs/sources/. A COBOL name such as RM-ASTROOBS-ERROR-DETAIL is not a task name: a task name
must not follow a letter, a digit or a hyphen. The key "row:" of a spec file is not read (no page
shows it).

Standard library only. Usage: python3 -I tools/check_user_text.py [--self-test]
"""

import re
import sys
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to, with the reason each is not read. It is empty: the
# notes under docs/ are in subfolders that this check does not read.
WORK_NOTES: dict[str, str] = {}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"(?<![A-Za-z0-9-])ASTROOBS-[A-Z0-9]+(?:-[A-Z0-9]+)+")
TASK_REF = re.compile(r"\b(?:Row|task)\s+`?ASTROOBS-")
# A page may not say that a package is absent from a registry (it would stay untrue after release).
REGISTRY = re.compile(r"NuGet|Maven Central|npm|CPAN|PyPI|crates\.io", re.IGNORECASE)
ABSENT = re.compile(r"\bnot (?:yet )?(?:on|in)\b", re.IGNORECASE)
CITATION = re.compile(r"^\s*-?\s*(?:source|via|read|locator|note):")
EXCLUDED = ("cobol/", "target/")
PAGE_DIRS = ("docs/pages", "docs/guide", "docs/validation")


def user_files() -> list[Path]:
    """Return the files whose text a user can read, plus the spec and source files."""
    files = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    files += sorted(ROOT.glob("*/README.md"))
    files += sorted((ROOT / "docs").glob("*.md"))
    for sub in PAGE_DIRS:
        base = ROOT / sub
        if base.is_dir():
            files += sorted(p for p in base.rglob("*") if p.suffix in (".md", ".html", ".txt"))
    result = []
    for path in files:
        rel = path.relative_to(ROOT).as_posix()
        if rel.startswith(EXCLUDED) or rel in WORK_NOTES or not path.is_file():
            continue
        result.append(path)
    result += sorted((ROOT / "spec").glob("*.yaml"))
    result += sorted((ROOT / "src").rglob("*.rs"))
    return result


def checked_lines(path: Path) -> Iterator[tuple[int, str]]:
    """Yield (line number, text) for the lines of path that the user can read."""
    suffix = path.suffix
    fenced = False
    lines = path.read_text(encoding="utf-8").splitlines()
    for number, raw in enumerate(lines, 1):
        if suffix == ".yaml":
            if CITATION.match(raw):
                yield number, raw
            continue
        text = raw
        if suffix == ".rs":
            stripped = raw.lstrip()
            if not stripped.startswith(("///", "//!")):
                continue
            text = stripped[3:]
        if text.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if fenced:
            continue
        yield number, text


def problems(text: str) -> list[str]:
    """Return the kinds of problem that text has; an empty list when it has none."""
    found = []
    if PLAN_ROW.search(text):
        found.append("plan row")
    if TASK_NAME.search(text):
        found.append("task name")
    if TASK_REF.search(text):
        found.append("Row or task before a task name")
    if REGISTRY.search(text) and ABSENT.search(text):
        found.append("registry absence")
    return found


def scan() -> list[str]:
    """Return one line per problem, with file, line number and the text."""
    hits: list[str] = []
    for path in user_files():
        rel = path.relative_to(ROOT).as_posix()
        for number, text in checked_lines(path):
            hits.extend(f"{rel}:{number}: {message}: {text.strip()}" for message in problems(text))
    return hits


CASES = [
    ("see the plan row for this function", True),
    ("the plan rows are listed below", True),
    ("Plan row ASTRO-5 is the source", True),
    ("task ASTROOBS-OZONE-RS", True),
    ("Row `ASTROOBS-OZONE-RS`. Spec: none", True),
    ("via: ASTROOBS-AIR-MASS-FORMULAS-RS, which quotes", True),
    ("RM-ASTROOBS-ERROR-DETAIL WS-RC", False),
    ("the task text quotes the equations", False),
    ("astroobs-java-measured", False),
    ("The specification is in spec/ozone.yaml", False),
    ("The package is not on NuGet yet", True),
    ("The crate is not yet on crates.io.", True),
    ("Install with `dotnet add package RiceMath.AstroObs`", False),
]


def self_test() -> int:
    """Check the known cases; return 0 when every one gives its expected answer."""
    failed = []
    for text, want in CASES:
        got = bool(problems(text))
        if got != want:
            failed.append(f"{text!r}: got {got}, want {want}")
    if failed:
        print("check_user_text: self-test FAILED: " + "; ".join(failed))
        return 1
    print(f"check_user_text: self-test ok ({len(CASES)} cases)")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test when asked, then the scan; return the exit status."""
    if "--self-test" in argv:
        status = self_test()
        if status:
            return status
    hits = scan()
    for hit in hits:
        print(hit)
    if hits:
        print(f"check_user_text: {len(hits)} user text problem(s)")
        return 1
    print("check_user_text: user text ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
