"""Coverage check (and steps of features/ada_uncertain_coverage.feature): C functions with a _u or _propagate form that have no uncertainty form in ada/.

Run as a command it prints the missing names, one on each line. It writes no file.
"""

import re
import shutil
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


# --- Steps of features/ada_uncertain_coverage.feature (plain pytest: this project has no pytest-bdd).


def test_the_check_lists_each_function_with_an_uncertainty_form_one_time(tmp_path: Path) -> None:
    """Scenario: The check lists each function with an uncertainty form one time."""
    header = tmp_path / "sample.h"  # Given a small sample C header
    header.write_text(
        "int32_t rm_astroobs_alpha_u(rm_measured a, rm_measured_out *out);\n"
        "int32_t rm_astroobs_alpha_f32_u(rm_measured_f32 a, rm_measured_out_f32 *out);\n"
        "int32_t rm_astroobs_alpha_propagate(const double *v);\n"
        "int32_t rm_astroobs_beta_propagate(const double *v);\n"
    )
    names = sorted(c_functions(header))  # When the coverage check reads it
    assert names == ["alpha", "beta"]  # Then each base function is returned one time


def test_a_removed_form_is_reported_by_name(tmp_path: Path) -> None:
    """Scenario: A removed form is reported by name."""
    copy = tmp_path / "src"  # Given a temporary copy of ada/ with one form removed
    shutil.copytree(ADA_DIR, copy)
    spec = copy / "ricemath_astro_obs-airmass.ads"
    text = spec.read_text()
    marker = "function Airmass_Plane_Parallel\n     (Zenith : Unc.Measured"
    assert marker in text
    spec.write_text(text.replace(marker, "function Airmass_Plane_Parallel_Removed\n     (Zenith : Unc.Measured"))
    result = missing(HEADER, copy)  # When the coverage check runs on the copy
    assert "airmass_plane_parallel" in result  # Then its result contains that name
    assert "airmass_plane_parallel" not in missing()
