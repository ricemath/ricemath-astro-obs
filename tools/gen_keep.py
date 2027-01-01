"""Write python/pyo3/src/keep.rs: one pointer to every exported C function of capi/.

The pyo3 module links the capi crate as a Rust library. A used static that holds a pointer to
each exported function makes the linker keep the C exports in the module file, so the ctypes
layer can load that file when no separate C library exists. The list comes from the C headers.
Run: python3 -I tools/gen_keep.py (write) or python3 -I tools/gen_keep.py --check.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADERS = sorted((ROOT / "capi" / "include").glob("*.h"))
SOURCES = ROOT / "capi" / "src"
OUT = ROOT / "python" / "pyo3" / "src" / "keep.rs"
DECLARATION = re.compile(r"\b(rm_astro_?obs_\w+)\s*\(")
MODULES = ("measured", "propagate", "settings", "note", "number_forms", "batch")


def exported_names() -> list[str]:
    """Return the sorted names of the functions that the headers declare."""
    names: set[str] = set()
    for header in HEADERS:
        for line in header.read_text(encoding="utf-8").splitlines():
            if line.startswith(("#", " ", "/")):
                continue
            match = DECLARATION.search(line)
            if match:
                names.add(match.group(1))
    return sorted(names)


def path_of(name: str, texts: dict[str, str]) -> str:
    """Return the Rust path of a function inside the capi crate."""
    pattern = re.compile(rf"\b{name}\b")
    for module in MODULES:
        if pattern.search(texts[module]):
            return f"{module}::{name}"
    if pattern.search(texts["lib"]):
        return name
    message = f"no definition of {name} in capi/src"
    raise SystemExit(message)


def render() -> str:
    """Return the text of keep.rs."""
    texts = {m: (SOURCES / f"{m}.rs").read_text(encoding="utf-8") for m in MODULES}
    texts["lib"] = (SOURCES / "lib.rs").read_text(encoding="utf-8")
    names = exported_names()
    out = [
        "//! Keeps every exported C function in the module file (made by `tools/gen_keep.py`).",
        "",
        "use core::sync::atomic::AtomicPtr;",
        "",
        "/// One pointer per exported C function; the used static keeps the exports in the module.",
        "#[used]",
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(names)}] = [",
    ]
    out.extend(
        f"    AtomicPtr::new(ricemath_astro_obs_capi::{path_of(n, texts)} as *mut ()),"
        for n in names
    )
    out.append("];")
    return "\n".join(out) + "\n"


def main() -> None:
    """Write keep.rs, or with --check fail when it differs."""
    text = render()
    if "--check" in sys.argv[1:]:
        if not OUT.is_file() or OUT.read_text(encoding="utf-8") != text:
            sys.exit(f"gen_keep: {OUT.relative_to(ROOT)} is out of date; run tools/gen_keep.py")
        return
    OUT.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
