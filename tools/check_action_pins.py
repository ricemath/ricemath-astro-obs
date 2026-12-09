"""Gate check: GitHub Actions pins in workflow files.

Fails when a workflow pins pypa/gh-action-pypi-publish to the known-bad commit
aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b (that commit does not exist upstream),
or when a `uses: owner/repo@<ref>` line has a ref that is not a 40-character
lowercase hex commit sha. Offline by design: no network calls.

Usage: python3 -I tools/check_action_pins.py [--self-test] [workflow-file ...]
With no files, checks every .github/workflows/*.yml under the repository root.
"""

import re
import sys
from pathlib import Path

BAD_PYPI_PIN = (
    "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
)
GOOD_PYPI_PIN = (
    "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
)
USES_RE = re.compile(
    r"^\s*(?:-\s+)?uses:\s*['\"]?([A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+)@([^\s'\"#]+)"
)
SHA_RE = re.compile(r"^[0-9a-f]{40}$")
ROOT = Path(__file__).resolve().parent.parent


def check_text(name: str, text: str) -> list[str]:
    """Return one 'name:line: message' error per bad pin in a workflow text."""
    errors: list[str] = []
    for lineno, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_PIN in line:
            errors.append(
                f"{name}:{lineno}: pins {BAD_PYPI_PIN}, a commit that does not "
                f"exist; use {GOOD_PYPI_PIN} # v1.14.3"
            )
            continue
        match = USES_RE.match(line)
        if match and not SHA_RE.match(match.group(2)):
            errors.append(
                f"{name}:{lineno}: action {match.group(1)} is pinned to "
                f"{match.group(2)!r}, which is not a 40-character lowercase hex sha"
            )
    return errors


def self_test() -> int:
    """Run the built-in cases: bad pin, short sha, and a correct file."""
    bad_pin = (
        "jobs:\n  publish:\n    steps:\n"
        f"      - uses: {BAD_PYPI_PIN} # v1.14.3\n"
    )
    short_sha = (
        "jobs:\n  build:\n    steps:\n"
        "      - uses: actions/checkout@3d3c42e5\n"
    )
    good = (
        "jobs:\n  publish:\n    steps:\n"
        f"      - uses: {GOOD_PYPI_PIN} # v1.14.3\n"
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1\n"
        "      - uses: ./local-action\n"
    )
    failures: list[str] = []
    got = check_text("bad.yml", bad_pin)
    if len(got) != 1 or "bad.yml:4:" not in got[0]:
        failures.append(f"bad pin case: expected one error on line 4, got {got!r}")
    got = check_text("short.yml", short_sha)
    if len(got) != 1 or "short.yml:4:" not in got[0]:
        failures.append(f"short sha case: expected one error on line 4, got {got!r}")
    got = check_text("good.yml", good)
    if got:
        failures.append(f"correct file case: expected no errors, got {got!r}")
    if failures:
        for failure in failures:
            print(f"check_action_pins self-test: {failure}", file=sys.stderr)
        return 1
    print("check_action_pins self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Check the given workflow files, or every workflow in the repository."""
    if argv[1:2] == ["--self-test"]:
        return self_test()
    if argv[1:]:
        files = [Path(arg) for arg in argv[1:]]
    else:
        files = sorted((ROOT / ".github" / "workflows").glob("*.yml"))
    errors: list[str] = []
    for path in files:
        errors.extend(check_text(str(path), path.read_text(encoding="utf-8")))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print(f"check_action_pins: {len(files)} workflow file(s) ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
