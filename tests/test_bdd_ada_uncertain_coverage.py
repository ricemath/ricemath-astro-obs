"""Coverage check: C functions with a _u or _propagate form that have no uncertainty form in ada/.

Run as a command it prints the missing names, one on each line. It writes no file.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADER = ROOT / "capi" / "include" / "ricemath_astro_obs_uncertain.h"
ADA_DIR = ROOT / "ada" / "src"

# Functions that cannot have an uncertainty form in Ada, each with its reason.
NOT_POSSIBLE: dict[str, str] = {}

_C_FORM = re.compile(r"\brm_astroobs_([a-z0-9_]+?)_(?:u|propagate)\s*\(")


# A declaration ends at the first ";" outside parentheses (parameters hold ";" inside them).
_DECL = (
    r"\bfunction\s+(\w+)((?:[^;()]|\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\))*);"
)


def c_functions(header: Path = HEADER) -> set[str]:
    """Base names of the C functions with a _u or _propagate form; _f32 counts with its f64 form."""
    names = set()
    for match in _C_FORM.finditer(header.read_text()):
        name = match.group(1)
        names.add(name[:-4] if name.endswith("_f32") else name)
    return names


def ada_functions(ada_dir: Path = ADA_DIR) -> set[str]:
    """Lower-case names of the Ada functions that take a Measured and return Propagated."""
    names = set()
    for spec in ada_dir.glob("*.ads"):
        text = re.sub(r"--[^\n]*", "", spec.read_text())
        for decl in re.finditer(_DECL, text, re.IGNORECASE | re.DOTALL):
            body = decl.group(2)
            if re.search(r"\bMeasured\b", body) and re.search(r"\bPropagated\b", body):
                names.add(decl.group(1).lower())
    return names


def missing(header: Path = HEADER, ada_dir: Path = ADA_DIR) -> list[str]:
    """Sorted names with no uncertainty form in ada_dir and no reason in NOT_POSSIBLE."""
    return sorted(c_functions(header) - ada_functions(ada_dir) - NOT_POSSIBLE.keys())


if __name__ == "__main__":
    sys.stdout.write("".join(f"{name}\n" for name in missing()))
