"""Checks tools/python/build_sdist.sh and the workflow files that build the Python source package.

Run as: python3 -I tools/check_sdist_build.py [OUT_FOLDER]
1. With the three licence copies present in python/, the script exits 0, the archive has each of
   LICENSE-MIT, LICENSE-APACHE and NOTICE once at its root, and the copies are back afterwards.
2. With MATURIN set to a failing command, the script exits non-zero and the copies are still back.
3. No workflow runs `maturin sdist` directly; the sdist job calls the script.
"""

import filecmp
import os
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = ROOT / "tools" / "python" / "build_sdist.sh"
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def fail(message: str) -> NoReturn:
    """Stop the check with an error message."""
    sys.exit(f"check_sdist_build: ERROR: {message}")


def run_script(
    env_extra: dict[str, str] | None = None, timeout: int = 300
) -> subprocess.CompletedProcess[str]:
    """Run build_sdist.sh with its output folder target/sdist-check under the repository root."""
    env = os.environ.copy()
    if env_extra:
        env.update(env_extra)
    return subprocess.run(
        ["/bin/bash", "tools/python/build_sdist.sh", "target/sdist-check"],
        cwd=ROOT,
        env=env,
        timeout=timeout,
        capture_output=True,
        text=True,
        check=False,
    )


def remove_outputs() -> None:
    """Delete the build output folders this check made under target/."""
    shutil.rmtree(ROOT / "target" / "sdist-check", ignore_errors=True)


def copies_back() -> bool:
    """Return True when python/ holds a copy of each licence file equal to the root file."""
    for name in LICENCES:
        copy = ROOT / "python" / name
        if not copy.is_file():
            return False
        if not filecmp.cmp(copy, ROOT / name, shallow=False):
            return False
    return True


def place_copies() -> None:
    """Copy the three root licence files into python/, as the wheel jobs do."""
    for name in LICENCES:
        (ROOT / "python" / name).write_bytes((ROOT / name).read_bytes())


def remove_copies() -> None:
    """Delete the licence copies this check placed in python/."""
    for name in LICENCES:
        copy = ROOT / "python" / name
        if copy.exists():
            copy.unlink()


def check_build() -> None:
    """Check that the script builds a source package with each licence file once at its root."""
    place_copies()
    try:
        out = ROOT / "target" / "sdist-check"
        done = run_script()
        if done.returncode != 0:
            fail(f"script exited {done.returncode} with the copies present: {done.stderr[-800:]}")
        archives = sorted(out.glob("pyrmathastroobs-*.tar.gz"))
        if len(archives) != 1:
            fail(f"expected one source package, found {[a.name for a in archives]}")
        with tarfile.open(archives[0]) as tar:
            names = [n.split("/", 1)[1] for n in tar.getnames() if "/" in n]
        for name in LICENCES:
            count = names.count(name)
            if count != 1:
                fail(f"source package has {name} {count} times at its root, want 1")
        if not copies_back():
            fail("the licence copies in python/ are not back after the build")
    finally:
        remove_copies()
        remove_outputs()


def check_failure() -> None:
    """Check that a failing build exits non-zero and still puts the licence copies back."""
    place_copies()
    try:
        done = run_script({"MATURIN": "false"}, timeout=60)
        if done.returncode == 0:
            fail("script exited 0 although the build command failed")
        if not copies_back():
            fail("the licence copies in python/ are not back after a failed build")
    finally:
        remove_copies()
        remove_outputs()


def check_workflows() -> None:
    """Check that no workflow runs maturin sdist directly and the sdist job calls the script."""
    workflows = ROOT / ".github" / "workflows"
    for path in sorted(workflows.glob("*.yml")):
        text = path.read_text(encoding="utf-8").splitlines()
        for number, line in enumerate(text, 1):
            if "maturin sdist" in line:
                fail(
                    f"{path.name}:{number} runs maturin sdist directly; "
                    "call tools/python/build_sdist.sh"
                )
    # The sdist job is the text from its key "  sdist:" to the next job key at the same depth.
    lines = (workflows / "wheels.yml").read_text(encoding="utf-8").splitlines()
    start = lines.index("  sdist:")
    end = next(
        (
            i
            for i in range(start + 1, len(lines))
            if lines[i].startswith("  ")
            and not lines[i].startswith("   ")
            and lines[i].strip().endswith(":")
        ),
        len(lines),
    )
    job = lines[start:end]
    if not any("tools/python/build_sdist.sh" in line for line in job):
        fail("the sdist job of wheels.yml does not call tools/python/build_sdist.sh")
    for line in job:
        if "cp LICENSE" in line or "licenses/" in line:
            fail(
                "the sdist job of wheels.yml copies a licence file before the build: "
                f"{line.strip()}"
            )


def main() -> None:
    """Run the workflow check and the two build checks; print OK when all pass."""
    if len(sys.argv) > 2:
        fail("usage: check_sdist_build.py [OUT_FOLDER]")
    check_workflows()
    check_build()
    check_failure()
    print("check_sdist_build: OK")


if __name__ == "__main__":
    main()
