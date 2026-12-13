#!/usr/bin/env python3
"""Check the user pages of ricemath-astro-obs against docs/pages/functions.md. Standard library only."""
import glob
import re
import sys
from pathlib import Path

B = "https://github.com/ricemath/ricemath-astro-obs/blob/main/"
U = B + "docs/pages/under-construction.md#"
_L = [("Rust", B + "README.md"), ("Go", B + "go/README.md"), ("Python", B + "python/README.md"),
      ("JavaScript and TypeScript", B + "wasm/js/README.md"), ("C", B + "docs/c-api.md"),
      ("R (under construction)", U + "r"), ("Perl", B + "docs/perl.md"),
      ("Java (under construction)", U + "java"), ("Ada (under construction)", U + "ada"),
      ("Kotlin (under construction)", U + "kotlin"), ("Fortran (under construction)", U + "fortran"),
      ("MATLAB and Octave", B + "docs/matlab.md"), ("C# and .NET (under construction)", U + "csharp"),
      ("Excel", B + "docs/excel.md"), ("PHP (under construction)", U + "php"),
      ("Swift (under construction)", U + "swift"), ("Visual Basic (under construction)", U + "vb")]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _L)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + B + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option.\n\n<!-- user-page -->")
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O", "route X",
          "not yet published", "names no overlap"]
REF_PAGES = ("functions.md", "under-construction.md")
TECH = "## Technical notes"


def norm(name):
    return name.replace("_", "").lower()


def public_names(lib_text):
    """Function names that src/lib.rs re-exports at the crate root."""
    names = []
    for block in re.findall(r"^pub use \w+::(?:\{([^}]*)\}|(\w+));", lib_text, re.M):
        names += [w.strip() for w in (block[0] or block[1]).split(",") if w.strip()]
    return [n for n in names if n.islower() or "_" in n]


def sections(text):
    """Map the normalised first word of each ##/###/#### header to its section body."""
    parts = re.split(r"^#{2,4} (.*)$", text, flags=re.M)
    out = {}
    for head, body in zip(parts[1::2], parts[2::2]):
        word = re.sub(r"[`()]", "", head).split()
        if word:
            out.setdefault(norm(word[0]), body)
    return out


def plain(body):
    m = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", body, re.S)
    return " ".join(m.group(1).split()) if m else None


def lookup(secs, name):
    n = norm(name)
    return secs.get(n) if n in secs else secs.get("new" + n)


def check_reference(text, names):
    secs, faults = sections(text), []
    for n in names:
        body = lookup(secs, n)
        if body is None:
            faults.append(f"no ### section for {n}")
        elif not plain(body):
            faults.append(f"no In plain words paragraph for {n}")
    return faults


def check_page(label, text, ref_text, names):
    if MARK not in text:
        return []
    faults = []
    is_ref = Path(label).name in REF_PAGES
    if LANGUAGES not in text:
        faults.append("Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("footer text is missing or changed")
    if not is_ref and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    visible = text.split(TECH)[0] if TECH in text else text
    for word in BANNED:
        if word in visible:
            faults.append(f"banned text: {word}")
    if Path(label).name == "functions.md":
        faults += check_reference(text, names)
    elif not is_ref:
        ref, secs = sections(ref_text), sections(text)
        omitted = {norm(w) for ln in re.findall(r"^Not in this language: (.*)$", text, re.M)
                   for w in re.split(r"[,\s]+", ln.replace("`", "")) if w}
        for n in names:
            body = lookup(secs, n)
            if body is None:
                if norm(n) not in omitted:
                    faults.append(f"function {n} is neither documented nor named in 'Not in this language'")
            elif plain(body) != plain(ref[norm(n)]):
                faults.append(f"In plain words of {n} differs from functions.md")
    return [f"{label}: {f}" for f in faults]


def self_test():
    names = ["rafter_length", "slope_factor"]
    ref = "# T\n\n" + LANGUAGES + "\n\n" + "".join(
        f"### {n}\n\n**In plain words:** Tells you {n}.\n\n**Inputs:**\n- x\n\n" for n in names) + FOOTER + "\n"
    good = ("# Page\n\n" + LANGUAGES + "\n\n### RafterLength\n\n**In plain words:** Tells you rafter_length.\n\n"
            "Not in this language: slope_factor\n\n## Release notes\n\nNew.\n\n" + FOOTER + "\n")
    cases = [
        ("good page", "README.md", good, False),
        ("good functions.md", "functions.md", ref, False),
        ("section missing", "functions.md", ref.replace("### slope_factor", "### other"), True),
        ("plain words missing", "functions.md", ref.replace("**In plain words:**", "**Text:**"), True),
        ("missing function", "README.md", good.replace("Not in this language: slope_factor", ""), True),
        ("changed words", "README.md", good.replace("Tells you rafter", "Gives you rafter"), True),
        ("missing footer", "README.md", good.replace(FOOTER, MARK), True),
        ("missing languages", "README.md", good.replace(LANGUAGES, ""), True),
        ("missing release notes", "README.md", good.replace("## Release notes", "## Other"), True),
        ("banned text", "README.md", good.replace("New.", "See PLAN.md."), True),
        ("banned in technical notes", "README.md", good + "\n## Technical notes\n\nPLAN.md\n", False),
        ("no marker, no check", "README.md", "# x\nPLAN.md\n", False),
    ]
    bad = 0
    for title, label, text, expect_fault in cases:
        got = check_page(label, text, ref, names)
        if bool(got) != expect_fault:
            print(f"SELF-TEST FAIL: {title}: {got}")
            bad += 1
    if public_names("pub use a::{b_c, D};\npub use e::f_g;\n") != ["b_c", "f_g"]:
        print("SELF-TEST FAIL: public_names")
        bad += 1
    return bad


def main():
    if "--self-test" in sys.argv:
        bad = self_test()
        print("check_pages self-test: " + ("FAIL" if bad else "ok"))
        return 1 if bad else 0
    root = Path(__file__).resolve().parent.parent
    names = public_names((root / "src/lib.rs").read_text())
    ref_path = root / "docs/pages/functions.md"
    if not ref_path.exists():
        print("check_pages: docs/pages/functions.md is missing")
        return 1
    ref_text = ref_path.read_text()
    files = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
    files += sorted(glob.glob("docs/*.md", root_dir=root)) + sorted(glob.glob("docs/pages/*.md", root_dir=root))
    faults = []
    for rel in dict.fromkeys(files):
        p = root / rel
        if p.exists():
            faults += check_page(rel, p.read_text(), ref_text, names)
    if not names:
        faults.append("no public function found in src/lib.rs")
    for f in faults:
        print("check_pages: " + f)
    print(f"check_pages: {len(names)} functions, {len(faults)} faults")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
