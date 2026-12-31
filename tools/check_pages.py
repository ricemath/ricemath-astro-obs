"""Check the user pages against docs/pages/functions.md: `python3 -I tools/check_pages.py`.

Use `--self-test` for the self-test. A page is checked only when it holds `<!-- user-page -->`.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Sequence

B = "https://github.com/ricemath/ricemath-astro-obs/blob/main/"
_L = [
    ("Rust", B + "README.md"),
    ("Go", B + "go/README.md"),
    ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"),
    ("C", B + "docs/c-api.md"),
    ("R", B + "r/README.md"),
    ("Perl", B + "docs/perl.md"),
    ("Java", B + "java/README.md"),
    ("Ada", B + "docs/ada.md"),
    ("Kotlin", B + "kotlin/README.md"),
    ("Fortran", B + "fortran/README.md"),
    ("MATLAB and Octave", B + "docs/matlab.md"),
    ("C# and .NET", B + "csharp/README.md"),
    ("Excel", B + "docs/excel.md"),
    ("PHP", B + "php/README.md"),
    ("Swift", B + "swift/README.md"),
    ("Visual Basic", B + "vb/README.md"),
    ("COBOL", B + "cobol/README.md"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _L)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + B + "LICENSE-MIT) or "
    "the [Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option.\n\n<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = [
    "factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
    "route O", "route X", "not yet published", "names no overlap",
]
REF_PAGES = ("functions.md", "under-construction.md", "numbers-with-an-uncertainty.md")
TECH = "## Technical notes"
PREP = "<!-- package: in preparation -->"
MULTI = re.MULTILINE
# Pages that must name every function of src/ (not the _u, _propagate and _u_f32 forms) in a section
# or on a line that says why it is missing.
STRICT_PAGES = ("wasm/js/README.md", "docs/c-api.md", "r/README.md", "fortran/README.md",
                "docs/ada.md", "cobol/README.md")
EXTRA_FORM = re.compile(r"(_propagate|_u|_u_f32|_with_u)$")

def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def public_names(lib_text: str) -> list[str]:
    """Return the function names that src/lib.rs re-exports at the crate root."""
    names: list[str] = []
    for block in re.findall(r"^pub use \w+::(?:\{([^}]*)\}|(\w+));", lib_text, MULTI):
        names += [w.strip() for w in (block[0] or block[1]).split(",") if w.strip()]
    # The tool tools/gen_number_forms.py writes `_f32` and `_ratio` forms and their documentation.
    forms = ("_f32", "_ratio")
    keep = [n for n in names if not (n.endswith(forms) and n.rsplit("_", 1)[0] in names)]
    return [n for n in keep if n.islower() or "_" in n]


def source_names(src_dir: Path) -> list[str]:
    """Return every public function name declared in the src/ modules, sorted."""
    found: set[str] = set()
    for f in sorted(src_dir.glob("*.rs")):
        found.update(re.findall(r"^pub fn (\w+)", f.read_text(), MULTI))
    return sorted(found)


def sections(text: str) -> dict[str, str]:
    """Map the normalised first word of each ## to #### header to its section body."""
    parts = re.split(r"^#{2,4} (.*)$", text, flags=MULTI)
    out: dict[str, str] = {}
    for head, body in zip(parts[1::2], parts[2::2], strict=False):
        word = re.sub(r"[`()]", "", head).split()
        if word:
            out.setdefault(norm(word[0]), body)
    return out


def plain(body: str) -> str | None:
    """Return the In plain words paragraph of a section, with one space between words."""
    m = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\n- |\n\*\*|\Z)", body, re.DOTALL)
    return " ".join(m.group(1).split()) if m else None


def lookup(secs: dict[str, str], name: str) -> str | None:
    """Find the section of a function; a New prefix (Go) is allowed."""
    n = norm(name)
    return secs.get(n) if n in secs else secs.get("new" + n)


def check_reference(text: str, names: list[str]) -> list[str]:
    """Check functions.md: each public function has a section and a plain-words paragraph."""
    secs = sections(text)
    faults = []
    for n in names:
        body = lookup(secs, n)
        if body is None:
            faults.append(f"no ### section for {n}")
        elif not plain(body):
            faults.append(f"no In plain words paragraph for {n}")
    return faults


def name_set(lines: Sequence[str]) -> set[str]:
    """Return the normalised names that the given lines list, without backticks and full stops."""
    words = (w.strip(".") for ln in lines for w in re.split(r"[,\s]+", ln.replace("`", "")))
    return {norm(w) for w in words if w}


def check_functions(text: str, ref_text: str, names: list[str]) -> list[str]:
    """Check that a language page copies the plain words of each function it documents."""
    ref, secs = sections(ref_text), sections(text)
    lines = re.findall(r"^Not in this language: (.*)$", text, MULTI)
    omitted = name_set(lines)
    other = re.findall(r"^Under another name: (.*?)(?:\. |\.$)", text, MULTI)
    renamed = name_set(other)
    faults = []
    for n in names:
        body = lookup(secs, n)
        if body is None:
            base = n[: -len("_with")]
            if norm(n) in renamed and n.endswith("_with") and lookup(secs, base) is not None:
                continue
            if norm(n) not in omitted:
                faults.append(f"function {n} is not documented and not in 'Not in this language'")
        elif plain(body) != plain(ref[norm(n)]):
            faults.append(f"In plain words of {n} differs from functions.md")
    return faults


def check_page(
    label: str, text: str, ref_text: str, names: list[str], extra_names: Sequence[str] = (),
) -> list[str]:
    """Return the faults of one page; a page without the user-page line has none."""
    if MARK not in text:
        return []
    name = Path(label).name
    faults: list[str] = []
    if LANGUAGES not in text:
        faults.append("Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("footer text is missing or changed")
    if name not in REF_PAGES and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    visible = text.split(TECH, maxsplit=1)[0]
    faults += [f"banned text: {w}" for w in BANNED if w in visible]
    if name == "functions.md":
        faults += check_reference(text, sorted(set(names) | set(extra_names)))
    elif name not in REF_PAGES and PREP not in text:
        faults += check_functions(text, ref_text, names)
    return [f"{label}: {f}" for f in faults]


def strict_names(names: Sequence[str]) -> list[str]:
    """Return the names that a strict page must cover: no _u, _propagate or _u_f32 form."""
    return sorted(n for n in set(names) if not EXTRA_FORM.search(n))


def self_test() -> int:
    """Run each fault case on small pages; return the number of failures."""
    names = ["rafter_length", "slope_factor"]
    body = "".join(
        f"### {n}\n\n**In plain words:** Tells you {n}.\n\n**Inputs:**\n- x\n\n" for n in names
    )
    ref = "# T\n\n" + LANGUAGES + "\n\n" + body + FOOTER + "\n"
    good = (
        "# Page\n\n" + LANGUAGES + "\n\n### RafterLength\n\n"
        "**In plain words:** Tells you rafter_length.\n\n"
        "Not in this language: slope_factor\n\n## Release notes\n\nNew.\n\n" + FOOTER + "\n"
    )
    prep = (
        "# Page\n\n" + LANGUAGES + "\n\n" + PREP + "\nThe Kotlin package is in preparation.\n\n"
        "## Release notes\n\nNo release yet.\n\n" + FOOTER + "\n"
    )
    cases = [
        ("good page", "README.md", good, False),
        ("good functions.md", "functions.md", ref, False),
        ("section missing", "functions.md", ref.replace("### slope_factor", "### other"), True),
        ("plain words missing", "functions.md", ref.replace("**In plain", "**Text"), True),
        ("missing function", "README.md", good.replace("Not in this language:", "x"), True),
        ("changed words", "README.md", good.replace("Tells you rafter", "Gives you rafter"), True),
        ("missing footer", "README.md", good.replace(FOOTER, MARK), True),
        ("missing languages", "README.md", good.replace(LANGUAGES, ""), True),
        ("missing release notes", "README.md", good.replace("## Release notes", "## Other"), True),
        ("banned text", "README.md", good.replace("New.", "See PLAN.md."), True),
        ("banned in notes", "README.md", good + "\n" + TECH + "\n\nPLAN.md\n", False),
        ("in preparation page", "kotlin/README.md", prep, False),
        ("page without prep line and functions", "kotlin/README.md",
         prep.replace(PREP + "\n", ""), True),
        ("no marker, no check", "README.md", "# x\nPLAN.md\n", False),
    ]
    bad = 0
    for title, label, text, expect_fault in cases:
        got = check_page(label, text, ref, names)
        if bool(got) != expect_fault:
            print(f"SELF-TEST FAIL: {title}: {got}")
            bad += 1
    strict = strict_names(["a_b", "a_b_u", "a_b_propagate", "a_b_u_f32", "a_b_with", "a_b_with_u"])
    if strict != ["a_b", "a_b_with"]:
        print("SELF-TEST FAIL: strict_names")
        bad += 1
    pair = ["rafter_length", "slope_factor", "slope_factor_with"]
    gone = "Not in this language: slope_factor"
    strict_cases = [
        ("strict: with form missing", good, True),
        ("strict: with form listed", good.replace(gone, gone + ", slope_factor_with"), False),
        ("strict: base missing", good.replace(gone, "Under another name: `x_with`."), True),
    ]
    for title, text, expect_fault in strict_cases:
        got = check_page("README.md", text, ref, pair)
        if bool(got) != expect_fault:
            print(f"SELF-TEST FAIL: {title}: {got}")
            bad += 1
    if not {"docs/ada.md", "cobol/README.md"} <= set(STRICT_PAGES):
        print("SELF-TEST FAIL: Ada and COBOL pages are strict")
        bad += 1
    if public_names("pub use a::{b_c, D};\npub use e::f_g;\n") != ["b_c", "f_g"]:
        print("SELF-TEST FAIL: public_names")
        bad += 1
    return bad


def main() -> int:
    """Check the pages of the repository, or run the self-test."""
    if "--self-test" in sys.argv:
        bad = self_test()
        print("check_pages self-test: " + ("FAIL" if bad else "ok"))
        return int(bool(bad))
    root = Path(__file__).resolve().parent.parent
    names = public_names((root / "src/lib.rs").read_text())
    ref_path = root / "docs/pages/functions.md"
    if not ref_path.exists():
        print("check_pages: docs/pages/functions.md is missing")
        return 1
    ref_text = ref_path.read_text()
    top = (
        "README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md",
        "java/README.md", "csharp/README.md", "fortran/README.md", "cobol/README.md",
        "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md",
    )
    files = [root / p for p in top]
    files.append(root / "docs/guide/numbers-with-an-uncertainty.md")
    files += sorted(root.glob("docs/*.md")) + sorted(root.glob("docs/pages/*.md"))
    src_names = source_names(root / "src")
    faults = [] if names else ["no public function found in src/lib.rs"]
    for p in dict.fromkeys(files):
        if p.exists():
            label = str(p.relative_to(root))
            use = strict_names([*names, *src_names]) if label in STRICT_PAGES else names
            faults += check_page(label, p.read_text(), ref_text, use, src_names)
    for f in faults:
        print("check_pages: " + f)
    print(f"check_pages: {len(names)} functions, {len(faults)} faults")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
