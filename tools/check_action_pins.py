#!/usr/bin/env python3
"""Gate check: GitHub Actions pins in workflow files.

Fails when a workflow pins pypa/gh-action-pypi-publish to the known-bad commit
aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b (that commit does not exist upstream),
or when a `uses: owner/repo@<ref>` line has a ref that is not a 40-character
lowercase hex commit sha. Offline by design: no network calls.

Usage: check_action_pins.py [--self-test] [workflow-file ...]
With no files, checks every .github/workflows/*.yml under the repository root.
"""
import glob
import os
import re
import sys

BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES_RE = re.compile(r"^\s*(?:-\s+)?uses:\s*['\"]?([A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+)@([^\s'\"#]+)")
SHA_RE = re.compile(r"^[0-9a-f]{40}$")
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def check_text(name, text):
    """Return a list of 'name:line: message' errors for one workflow text."""
    errors = []
    for lineno, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_PIN in line:
            errors.append(
                "%s:%d: pins %s to a commit that does not exist; use "
                "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3"
                % (name, lineno, BAD_PYPI_PIN))
            continue
        m = USES_RE.match(line)
        if m and not SHA_RE.match(m.group(2)):
            errors.append(
                "%s:%d: action %s is pinned to %r, which is not a 40-character lowercase hex sha"
                % (name, lineno, m.group(1), m.group(2)))
    return errors


def self_test():
    bad_pin = (
        "jobs:\n  publish:\n    steps:\n"
        "      - uses: pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b # v1.14.3\n")
    short_sha = (
        "jobs:\n  build:\n    steps:\n"
        "      - uses: actions/checkout@3d3c42e5\n")
    good = (
        "jobs:\n  publish:\n    steps:\n"
        "      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n"
        "      - uses: ./local-action\n")
    failures = []
    got = check_text("bad.yml", bad_pin)
    if len(got) != 1 or "bad.yml:4:" not in got[0]:
        failures.append("bad pin case: expected one error on line 4, got %r" % got)
    got = check_text("short.yml", short_sha)
    if len(got) != 1 or "short.yml:3:" not in got[0]:
        failures.append("short sha case: expected one error on line 3, got %r" % got)
    got = check_text("good.yml", good)
    if got:
        failures.append("correct file case: expected no errors, got %r" % got)
    if failures:
        for f in failures:
            sys.stderr.write("check_action_pins self-test: %s\n" % f)
        return 1
    print("check_action_pins self-test: ok")
    return 0


def main(argv):
    if argv[1:2] == ["--self-test"]:
        return self_test()
    files = argv[1:] or sorted(glob.glob(os.path.join(ROOT, ".github", "workflows", "*.yml")))
    errors = []
    for path in files:
        with open(path, encoding="utf-8") as fh:
            errors.extend(check_text(path, fh.read()))
    for err in errors:
        sys.stderr.write(err + "\n")
    if errors:
        return 1
    print("check_action_pins: %d workflow file(s) ok" % len(files))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
