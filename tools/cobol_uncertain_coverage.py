"""List the functions that have a _u or _propagate form in the C headers and no -U entry in cobol/.

Run: python3 -I tools/cobol_uncertain_coverage.py [header_dir cobol_dir] [--exceptions FILE]
With --exceptions, FILE has one line for each function that cannot have a form:
name, a tab, the reason.
Then a name with an empty reason, or with a -U entry after all, is a problem, a listed name is not
missing, and the exit code is 1 when anything is missing or a problem is found.
The _f32 form counts with its f64 form. Names are printed in byte order, one on each line, then the
total. Nothing is stored. The command reads the files each time it runs.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def header_names(include: Path) -> set[str]:
    """Return the f64 function names that have a _u or _propagate form."""
    names: set[str] = set()
    for path in sorted(include.glob("*.h")):
        text = path.read_text(encoding="utf-8")
        names.update(
            name.removesuffix("_f32")
            for name in re.findall(r"rm_astroobs_(\w+?)_(?:u|propagate)\(", text)
        )
    return names


def cobol_names(cobol: Path) -> set[str]:
    """Return the names that have a -U entry: a WHEN branch of a measured dispatcher."""
    names: set[str] = set()
    for path in sorted((cobol / "src").glob("*.cob")):
        text = path.read_text(encoding="utf-8")
        if "_propagate" not in text:
            continue
        names.update(re.findall(r'WHEN "(\w+)"', text))
        names.update(re.findall(r"rm_astroobs_(\w+?)_propagate", text))
    return names


def missing(include: Path, cobol: Path) -> list[str]:
    """Return the missing names in byte order."""
    return sorted(header_names(include) - cobol_names(cobol), key=str.encode)


def read_exceptions(path: Path) -> dict[str, str]:
    """Read the name, tab, reason lines of an exception file."""
    result: dict[str, str] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            result[name.strip()] = reason.strip()
    return result


def problems(exceptions: dict[str, str], cobol: Path) -> list[str]:
    """Return one line for each exception with an empty reason or with a -U entry."""
    entries = cobol_names(cobol)
    found = [f"bad exception {name}: empty reason" for name, why in exceptions.items() if not why]
    found += [f"bad exception {name}: has a -U entry" for name in exceptions if name in entries]
    return sorted(found, key=str.encode)


def main() -> int:
    """Print the missing names, the problems and the total."""
    args = sys.argv[1:]
    exceptions: dict[str, str] | None = None
    if "--exceptions" in args:
        at = args.index("--exceptions")
        exceptions = read_exceptions(Path(args[at + 1]))
        del args[at : at + 2]
    include = Path(args[0]) if len(args) > 1 else ROOT / "capi" / "include"
    cobol = Path(args[1]) if len(args) > 1 else ROOT / "cobol"
    names = missing(include, cobol)
    found: list[str] = []
    if exceptions is not None:
        names = [n for n in names if n not in exceptions]
        found = problems(exceptions, cobol)
    for name in names:
        print(name)
    for line in found:
        print(line)
    print(f"total {len(names) + len(found)}")
    return 1 if exceptions is not None and (names or found) else 0


if __name__ == "__main__":
    sys.exit(main())
