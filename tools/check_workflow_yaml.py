"""Validate workflow YAML and the shape of job steps."""

import sys
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent


def problems(name: str, text: str) -> list[str]:
    """Return filename-qualified workflow validation errors."""
    try:
        document = yaml.safe_load(text)
    except yaml.YAMLError as error:
        return [f"{name}: invalid YAML: {error}"]
    if (
        not isinstance(document, dict)
        or not isinstance(document.get("jobs"), dict)
        or not document["jobs"]
    ):
        return [f"{name}: workflow must have a non-empty jobs mapping"]

    errors = []
    for job_name, job in document["jobs"].items():
        if not isinstance(job, dict):
            errors.append(f"{name}: job {job_name} must be a mapping")
            continue
        steps = job.get("steps", [])
        if not isinstance(steps, list):
            errors.append(f"{name}: job {job_name} steps must be a list")
            continue
        for number, step in enumerate(steps, 1):
            if not isinstance(step, dict):
                errors.append(f"{name}: job {job_name} step {number} must be a mapping")
                continue
            if ("run" in step) == ("uses" in step):
                errors.append(
                    f"{name}: job {job_name} step {number} "
                    "must have exactly one of run and uses"
                )
    return errors


def main() -> int:
    """Validate all workflow files, or run the checker's self-tests."""
    if "--self-test" in sys.argv:
        errors = problems("broken.yml", "jobs:\n  build:\n    steps:\n      - run: echo: broken\n")
        assert errors
        assert "broken.yml" in errors[0]
        both = problems(
            "both.yml",
            "jobs:\n  build:\n    steps:\n      - run: echo ok\n"
            "        uses: actions/example@abc\n",
        )
        assert both
        assert "both.yml" in both[0]
        no_jobs = problems("no-jobs.yml", "name: missing jobs\n")
        assert no_jobs
        assert "no-jobs.yml" in no_jobs[0]
        return 0

    folder = ROOT / ".github/workflows"
    if not folder.is_dir():
        print("skipped: .github/workflows is not in this package")
        return 0
    errors = []
    for path in sorted(folder.glob("*.y*ml")):
        errors.extend(problems(path.relative_to(ROOT).as_posix(), path.read_text(encoding="utf-8")))
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
