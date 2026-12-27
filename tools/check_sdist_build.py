#!/usr/bin/env python3
"""Checks tools/python/build_sdist.sh and the workflow files that build the Python source package.

Run as: python3 -I tools/check_sdist_build.py [OUT_FOLDER]
1. With the three licence copies present in python/, the script exits 0, the archive has each of
   LICENSE-MIT, LICENSE-APACHE and NOTICE once at its root, and the copies are back afterwards.
2. With MATURIN set to a failing command, the script exits non-zero and the copies are still back.
3. No workflow runs `maturin sdist` directly; the sdist job calls the script.
"""
import filecmp
import os
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = ROOT / "tools" / "python" / "build_sdist.sh"
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def fail(message):
    sys.exit(f"check_sdist_build: ERROR: {message}")


def run_script(out, env_extra=None, timeout=300):
    env = dict(os.environ)
    if env_extra:
        env.update(env_extra)
    return subprocess.run(["bash", str(SCRIPT), str(out)], cwd=ROOT, env=env, timeout=timeout,
                          capture_output=True, text=True)


def copies_back():
    for name in LICENCES:
        copy = ROOT / "python" / name
        if not copy.is_file():
            return False
        if not filecmp.cmp(copy, ROOT / name, shallow=False):
            return False
    return True


def check_build(work):
    for name in LICENCES:
        (ROOT / "python" / name).write_bytes((ROOT / name).read_bytes())
    try:
        out = work / "sdist"
        done = run_script(out)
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
        for name in LICENCES:
            copy = ROOT / "python" / name
            if copy.exists():
                copy.unlink()


def check_failure(work):
    for name in LICENCES:
        (ROOT / "python" / name).write_bytes((ROOT / name).read_bytes())
    try:
        done = run_script(work / "failed", {"MATURIN": "false"}, timeout=60)
        if done.returncode == 0:
            fail("script exited 0 although the build command failed")
        if not copies_back():
            fail("the licence copies in python/ are not back after a failed build")
    finally:
        for name in LICENCES:
            copy = ROOT / "python" / name
            if copy.exists():
                copy.unlink()


def check_workflows():
    for path in sorted((ROOT / ".github" / "workflows").glob("*.yml")):
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if "maturin sdist" in line:
                fail(f"{path.name}:{number} runs maturin sdist directly; call tools/python/build_sdist.sh")
    # The sdist job is the text from its key "  sdist:" to the next job key at the same depth.
    lines = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8").splitlines()
    start = lines.index("  sdist:")
    end = next((i for i in range(start + 1, len(lines))
                if lines[i].startswith("  ") and not lines[i].startswith("   ") and lines[i].strip().endswith(":")),
               len(lines))
    job = lines[start:end]
    if not any("tools/python/build_sdist.sh" in line for line in job):
        fail("the sdist job of wheels.yml does not call tools/python/build_sdist.sh")
    for line in job:
        if "cp LICENSE" in line or "licenses/" in line:
            fail(f"the sdist job of wheels.yml copies a licence file before the build: {line.strip()}")


def main():
    if len(sys.argv) > 2:
        fail("usage: check_sdist_build.py [OUT_FOLDER]")
    check_workflows()
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        check_build(work)
        check_failure(work)
    print("check_sdist_build: OK")


if __name__ == "__main__":
    main()
