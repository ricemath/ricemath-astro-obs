"""List the functions that have a _u or _propagate form in the C headers and no -U entry in cobol/.

Run: python3 -I tools/cobol_uncertain_coverage.py [header_dir cobol_dir]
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


def main() -> int:
    """Print the missing names and the total."""
    include = Path(sys.argv[1]) if len(sys.argv) > 2 else ROOT / "capi" / "include"
    cobol = Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "cobol"
    names = missing(include, cobol)
    for name in names:
        print(name)
    print(f"total {len(names)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
