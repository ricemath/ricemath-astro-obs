"""Coverage check: each C function of the plain header has a function in ada/src.

Run as a command: it prints the missing C names (without the prefix rm_astroobs_), one on each
line, and exits 1 when there is one. It writes no file. A directory is the first argument, or
the variable COVERAGE_ADA_DIR. Self-test: python3 -I tests/coverage/ada_function_coverage.py --self-test
"""

import os
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADERS = [
    ROOT / "capi" / "include" / "ricemath_astroobs.h",
    ROOT / "capi" / "include" / "ricemath_astroobs_settings.h",
]
ADA_DIR = ROOT / "ada" / "src"

# A C name that Ada has under another name or cannot have, each with the reason.
EXCEPTIONS: dict[str, str] = {
    "error_kind": "Ada has the discriminant Kind of the type Error, an enumeration, not a code",
    "error_kind_name": "Ada has the enumeration Error_Kind and its image, not a code to name",
    "version": "Ada has the constant Ricemath_Astro_Obs.Version, not a function",
    "settings_align": "the C settings handle has a size and an alignment; Ada has the type Settings_Record",
    "settings_size": "the C settings handle has a size and an alignment; Ada has the type Settings_Record",
    "settings_default": "Ada: Settings.Default",
    "settings_get": "Ada: Settings.Get_Value",
    "settings_get_named": "Ada: Settings.Get_Value",
    "settings_set": "Ada: Settings.Set",
    "settings_set_named": "Ada: Settings.Set_Named",
    "settings_apply_yaml": "Ada: Settings.Apply_Yaml",
    "settings_apply_env_text": "Ada: Settings.Apply_Env_Text",
    "settings_apply_env_var": "Ada: Settings.Read_File and Settings.Apply_Env_Text; the program reads the variable",
    "settings_write_yaml": "Ada: Settings.Yaml",
    "settings_fingerprint": "Ada: Settings.Fingerprint and Settings.Fingerprint_Hex",
    "settings_info": "Ada: the fields of Settings_Record and Settings.Kind_Name",
    "settings_key_count": "Ada: the keys are the fields of Settings_Record",
    "settings_validate": "Ada: Settings.Set checks each value when it is set",
}

_C_FUNCTION = re.compile(r"\brm_astroobs_([a-z0-9_]+)\s*\(")
_C_SUFFIXES = ("_f32",)


def c_functions(headers: list[Path] = HEADERS) -> set[str]:
    """Base names of the C functions that compute a value (the f32 form counts with f64)."""
    names = set()
    for header in headers:
        for match in _C_FUNCTION.finditer(header.read_text()):
            name = match.group(1)
            for suffix in _C_SUFFIXES:
                name = name.removesuffix(suffix)
            names.add(name)
    return names


def ada_functions(ada_dir: Path = ADA_DIR) -> set[str]:
    """Lower-case names of every function and procedure declared in the specs of ada_dir."""
    names = set()
    for spec in ada_dir.glob("*.ads"):
        text = re.sub(r"--[^\n]*", "", spec.read_text())
        names.update(
            decl.group(1).lower()
            for decl in re.finditer(r"\b(?:function|procedure)\s+(\w+)", text, re.IGNORECASE)
        )
    return names


def missing(headers: list[Path] = HEADERS, ada_dir: Path = ADA_DIR) -> list[str]:
    """Sorted C names with no Ada function of the same name and no reason in EXCEPTIONS."""
    return sorted(c_functions(headers) - ada_functions(ada_dir) - EXCEPTIONS.keys())


def self_test() -> None:
    """A copy of ada/src without one new function: the check fails and names the function."""
    with tempfile.TemporaryDirectory() as tmp:
        copy = Path(tmp)
        for spec in ADA_DIR.glob("*.ads"):
            text = spec.read_text()
            text = re.sub(r"\bAir_Refractivity\b", "Air_Refractivity_Gone", text, flags=re.IGNORECASE)
            (copy / spec.name).write_text(text)
        names = missing(HEADERS, copy)
        assert "air_refractivity" in names, names


def main(argv: list[str]) -> int:
    """Gate command: print each missing name, exit 1 if any."""
    if "--self-test" in argv:
        self_test()
        return 0
    given = argv[1] if len(argv) > 1 else os.environ.get("COVERAGE_ADA_DIR")
    names = missing(HEADERS, Path(given) if given else ADA_DIR)
    sys.stdout.write("".join(f"{name}\n" for name in names))
    if names:
        sys.stderr.write("gate: ERROR: C function with no function in ada/: " + ", ".join(names) + "\n")
    return 1 if names else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
