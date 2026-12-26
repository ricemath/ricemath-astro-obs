"""Check the checked copy of ricemath-core against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder]      (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test   (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT is checked. A missing, extra, changed or linked file
fails and is named.
"""

import hashlib
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def read_snapshot(snap: Path) -> dict[str, str]:
    """Return the `file <sha256> <path>` lines of SNAPSHOT as a path to digest map."""
    listed: dict[str, str] = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ")
        if len(parts) == 3 and parts[0] == "file":
            listed[parts[2]] = parts[1]
    return listed


def scan(folder: Path) -> tuple[set[str], list[str]]:
    """Return the regular files of the folder and the linked files."""
    present: set[str] = set()
    links: list[str] = []
    for path in sorted(folder.rglob("*")):
        rel = path.relative_to(folder).as_posix()
        if path.is_symlink():
            links.append(f"{rel}: linked file")
        elif path.is_file() and rel != "SNAPSHOT":
            present.add(rel)
    return present, links


def check(folder: Path) -> list[str]:
    """Return the errors of the folder: missing, extra, changed or linked files."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file():
        return [f"{snap}: missing"]
    listed = read_snapshot(snap)
    present, errors = scan(folder)
    if not listed:
        errors.append("SNAPSHOT lists no file")
    linked = {e.split(":")[0] for e in errors}
    for rel, digest in sorted(listed.items()):
        if rel in linked:
            continue
        if rel not in present:
            errors.append(f"{rel}: missing")
        elif hashlib.sha256((folder / rel).read_bytes()).hexdigest() != digest:
            errors.append(f"{rel}: changed")
    errors.extend(f"{rel}: extra file" for rel in sorted(present - set(listed)))
    return errors


def self_test() -> int:
    """Run each case on a copy below target/."""
    base = ROOT / "target" / "check_core_snapshot_selftest"
    if base.exists():
        shutil.rmtree(base)
    cases = ["ok", "changed", "missing", "extra", "linked"]
    for case in cases:
        copy = base / case
        shutil.copytree(DEFAULT, copy)
        target = copy / "LICENSE-MIT"
        if case == "changed":
            target.write_bytes(target.read_bytes() + b" ")
        elif case == "missing":
            target.unlink()
        elif case == "extra":
            (copy / "extra.txt").write_text("x", encoding="utf-8")
        elif case == "linked":
            target.unlink()
            target.symlink_to(copy / "NOTICE")
        errors = check(copy)
        want = {
            "ok": None,
            "changed": "LICENSE-MIT: changed",
            "missing": "LICENSE-MIT: missing",
            "extra": "extra.txt: extra file",
            "linked": "LICENSE-MIT: linked file",
        }[case]
        if (want is None and errors) or (want is not None and want not in errors):
            print(f"self-test {case}: unexpected result {errors}", file=sys.stderr)
            return 1
    shutil.rmtree(base)
    print("check_core_snapshot self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the check or the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    folder = Path(argv[0]) if argv else DEFAULT
    errors = check(folder)
    for e in errors:
        print(f"check_core_snapshot: {e}", file=sys.stderr)
    if errors:
        return 1
    print("check_core_snapshot: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
