"""Gate check: the npm publish workflow (.github/workflows/npm.yml).

Rules, each reported with the file and line:
  1. A step that runs `npm publish` without `--dry-run` must sit in a job that
     uses `environment: npm` and runs only for a tag (`github.ref_type == 'tag'`),
     so it cannot run on workflow_dispatch.
  2. Every `tags:` trigger must be `npm-v*`.
  3. The workflow must check that the tag equals npm-v + the version of
     wasm/js/package.json.
  4. Every `uses:` line must pin an action by a 40-character lowercase hex sha.

Standard library only. Offline by design.

Usage: python3 -I tools/check_npm_workflow.py [--self-test] [workflow-file]
With no file, checks .github/workflows/npm.yml under the repository root.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_FILE = ROOT / ".github" / "workflows" / "npm.yml"

JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
TAGS_RE = re.compile(r"^\s*tags:\s*(.*)$")
NPM_PUBLISH_RE = re.compile(r"\bnpm publish\b")
USES_RE = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PINNED_RE = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+@[0-9a-f]{40}$")
ENV_NPM_RE = re.compile(r"^    environment:\s*(npm)\s*$", re.MULTILINE)
ENV_NAME_NPM_RE = re.compile(r"^    environment:\s*\n\s+name:\s*npm\s*$", re.MULTILINE)
TAG_ONLY_RE = re.compile(r"^    if:.*github\.ref_type == 'tag'", re.MULTILINE)
TAG_CHECK_RE = re.compile(r"npm-v\$\{")
TAG_PATTERN_RE = re.compile(r"\[\s*['\"]npm-v\*['\"]\s*\]")


def split_jobs(lines: list[str]) -> dict[str, list[tuple[int, str]]]:
    """Map each job name to its (line number, text) lines."""
    jobs: dict[str, list[tuple[int, str]]] = {}
    current = None
    in_jobs = False
    for number, line in enumerate(lines, 1):
        if re.match(r"^jobs:\s*$", line):
            in_jobs = True
            continue
        if re.match(r"^\S", line):
            in_jobs = False
        if not in_jobs:
            continue
        match = JOB_RE.match(line)
        if match:
            current = match.group(1)
            jobs[current] = []
        elif current is not None:
            jobs[current].append((number, line))
    return jobs


def check_publish_steps(name: str, jobs: dict[str, list[tuple[int, str]]]) -> list[str]:
    """Rule 1: a real npm publish needs environment npm and a tag-only job."""
    errors: list[str] = []
    for job_name, body in jobs.items():
        body_text = "\n".join(line for _, line in body)
        has_env = ENV_NPM_RE.search(body_text) or ENV_NAME_NPM_RE.search(body_text)
        tag_only = TAG_ONLY_RE.search(body_text)
        for number, line in body:
            if not NPM_PUBLISH_RE.search(line) or "--dry-run" in line:
                continue
            if not has_env:
                errors.append(
                    f"{name}:{number}: npm publish without --dry-run in job "
                    f"{job_name} needs environment: npm")
            if not tag_only:
                errors.append(
                    f"{name}:{number}: npm publish without --dry-run in job "
                    f"{job_name} must run only for a tag (github.ref_type == 'tag'), "
                    f"not on workflow_dispatch")
    return errors


def check_tags(name: str, lines: list[str]) -> list[str]:
    """Rule 2: every tags trigger must be npm-v*."""
    errors: list[str] = []
    found = False
    for number, line in enumerate(lines, 1):
        match = TAGS_RE.match(line)
        if not match:
            continue
        found = True
        pattern = match.group(1).strip()
        if not TAG_PATTERN_RE.fullmatch(pattern):
            errors.append(f"{name}:{number}: tag pattern must be npm-v* (found {pattern})")
    if not found:
        errors.append(f"{name}:1: no tags trigger; the tag pattern must be npm-v*")
    return errors


def check_version_step(name: str, lines: list[str]) -> list[str]:
    """Rule 3: the tag must be checked against wasm/js/package.json."""
    text = "\n".join(lines)
    if any(TAG_CHECK_RE.search(line) for line in lines) and "wasm/js/package.json" in text:
        return []
    message = ("tag/version check missing: the tag must equal npm-v plus the "
               "version of wasm/js/package.json")
    return [f"{name}:1: {message}"]


def check_pins(name: str, lines: list[str]) -> list[str]:
    """Rule 4: every action must be pinned by a 40-character sha."""
    errors: list[str] = []
    for number, line in enumerate(lines, 1):
        match = USES_RE.match(line)
        if match and not PINNED_RE.match(match.group(1)):
            errors.append(
                f"{name}:{number}: action {match.group(1)} must be pinned by a 40-character sha")
    return errors


def check_text(name: str, text: str) -> list[str]:
    """Return one 'name:line: rule' error per broken rule in a workflow text."""
    lines = text.splitlines()
    return (check_publish_steps(name, split_jobs(lines))
            + check_tags(name, lines)
            + check_version_step(name, lines)
            + check_pins(name, lines))


GOOD = """\
name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: tag check
        if: github.ref_type == 'tag'
        run: |
          pkg="$(node -p 'require("./wasm/js/package.json").version')"
          test "${GITHUB_REF_NAME}" = "npm-v${pkg}"
      - name: dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def self_test() -> int:
    """Run the built-in cases: each failure, and one good file."""
    cases = {
        "dispatch publish without dry-run": (
            GOOD.replace("--dry-run --access public", "--access public"),
            "without --dry-run",
        ),
        "publish job without environment npm": (
            GOOD.replace("    environment: npm\n", ""),
            "needs environment: npm",
        ),
        "tag pattern not npm-v*": (
            GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
            "tag pattern must be npm-v*",
        ),
        "tag/version check missing": (
            GOOD.replace('test "${GITHUB_REF_NAME}" = "npm-v${pkg}"', "true")
                .replace("wasm/js/package.json", "other.json"),
            "tag/version check missing",
        ),
        "action not pinned by sha": (
            GOOD.replace("@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2", "@v4"),
            "must be pinned by a 40-character sha",
        ),
    }
    failed = 0
    for label, (text, expected) in cases.items():
        errors = check_text("selftest.yml", text)
        if not any(expected in error for error in errors):
            print(f"check_npm_workflow: self-test FAILED: {label}: got {errors}", file=sys.stderr)
            failed += 1
    good_errors = check_text("selftest.yml", GOOD)
    if good_errors:
        print(f"check_npm_workflow: self-test FAILED: good file: {good_errors}", file=sys.stderr)
        failed += 1
    if failed:
        return 1
    print("check_npm_workflow: self-test OK")
    return 0


def main(argv: list[str]) -> int:
    """Check the named workflow file (default: npm.yml), or run the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    path = Path(argv[0]) if argv else DEFAULT_FILE
    if not path.is_file():
        print(f"check_npm_workflow: ERROR: {path} is missing", file=sys.stderr)
        return 1
    errors = check_text(str(path), path.read_text(encoding="utf-8"))
    for error in errors:
        print(f"check_npm_workflow: ERROR: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
