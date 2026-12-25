"""Register of sources and methods: `python3 -I tools/bibliography.py --check` or `--write`.

Reads docs/bibliography/works.toml and functions.toml, docs/missing-citations.txt,
docs/bibliography/first-gaps.txt and the public functions of src/. Standard library only.
`--root DIR` selects another tree (the tests use it on small samples).
"""

from __future__ import annotations

import argparse
import pathlib
import re
import sys
import tomllib
from dataclasses import dataclass, field

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
READ_WORDS = {
    "direct": "read directly by the author of the entry",
    "via": "taken from another work that was read",
    "none": "not read; only named",
}
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:<>, ]+\s+for\s+)?(\w+)")
PUBFN = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
PREFIX = "tools/bibliography.py: "
WRITE_HINT = "differs from the output of --write; run python3 -I tools/bibliography.py --write"


def public_functions(root: pathlib.Path) -> dict[str, tuple[pathlib.Path, int]]:
    """Return name -> (file, line index) of each public function in src/ (test code excluded)."""
    found: dict[str, tuple[pathlib.Path, int]] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        owner = None
        for i, line in enumerate(path.read_text().split("\n")):
            if line.startswith("#[cfg(test)]"):
                break
            m = IMPL.match(line)
            if m:
                owner = m.group(1)
            elif line.startswith("}"):
                owner = None
            m = PUBFN.match(line)
            if not m:
                continue
            if m.group(1) == "" and owner is None:
                found.setdefault(m.group(2), (path, i))
            elif m.group(1) == "    " and owner:
                found.setdefault(f"{owner}::{m.group(2)}", (path, i))
    return found


def load_list(path: pathlib.Path) -> dict[str, str]:
    """Return name -> reason of a tab separated list; a missing file is an empty list."""
    out: dict[str, str] = {}
    if path.is_file():
        for line in path.read_text().split("\n"):
            if line.strip():
                name, _, reason = line.partition("\t")
                out[name] = reason
    return out


def load_toml(path: pathlib.Path) -> dict:
    """Return the tables of a TOML file; a missing file is empty."""
    return tomllib.loads(path.read_text()) if path.is_file() else {}


def slug(heading: str) -> str:
    """Return the anchor that GitHub makes from a heading text."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower().replace("`", "")).replace(" ", "-")


def method_section(root: pathlib.Path, ref: str) -> str | None:
    """Return the text of the method section that `ref` (path#anchor) names, or None."""
    path, _, anchor = ref.partition("#")
    file = root / path
    if not file.is_file() or not anchor:
        return None
    parts = re.split(r"^(#{2,6} .*)$", file.read_text(), flags=re.MULTILINE)
    for i in range(1, len(parts), 2):
        if slug(parts[i].lstrip("#")) == anchor:
            return parts[i + 1]
    return None


@dataclass
class Register:
    """The register of one tree."""

    root: pathlib.Path
    works: dict = field(default_factory=dict)
    entries: dict = field(default_factory=dict)
    gaps: dict = field(default_factory=dict)
    first: dict = field(default_factory=dict)
    funcs: dict = field(default_factory=dict)

    @classmethod
    def load(cls, root: pathlib.Path) -> Register:
        """Read the register files of `root`."""
        bib = root / "docs/bibliography"
        return cls(
            root,
            load_toml(bib / "works.toml"),
            load_toml(bib / "functions.toml"),
            load_list(root / "docs/missing-citations.txt"),
            load_list(bib / "first-gaps.txt"),
            public_functions(root),
        )

    def covering(self, name: str) -> str | None:
        """Return the key of the entry that covers `name` (itself, or `Type::*`), or None."""
        if name in self.entries:
            return name
        wild = name.partition("::")[0] + "::*"
        return wild if "::" in name and wild in self.entries else None

    def complete(self, key: str, depth: int = 0) -> bool:
        """Return True when the entry `key` meets the rule of a complete function."""
        e = self.entries[key]
        kind = e.get("kind")
        if kind == "same-as":
            return depth < 8 and e.get("of") in self.entries and self.complete(e["of"], depth + 1)
        if kind in ("definition", "derived"):
            body = method_section(self.root, e.get("method", ""))
            return (
                body is not None and re.search(r"\*\*(Derivation|Definition)\*\*", body) is not None
            )
        return any(
            r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
            for r in e.get("refs", [])
        )

    def is_gap_complete(self, name: str) -> bool | None:
        """Return whether `name` is complete, or None when it has no entry."""
        key = self.covering(name)
        return None if key is None else self.complete(key)


def check_works(reg: Register) -> list[str]:
    """Return the faults of works.toml."""
    errs = []
    for k, w in reg.works.items():
        miss = [f for f in ("kind", "authors", "title", "year", "checked") if f not in w]
        if miss or w.get("kind") not in WORK_KINDS:
            errs.append(f"work {k}: write {miss or 'a kind of ' + ', '.join(sorted(WORK_KINDS))}")
    return errs


def check_ref(reg: Register, key: str, r: dict) -> list[str]:
    """Return the faults of one ref of the entry `key`."""
    errs = []
    w = r.get("work")
    if w not in reg.works:
        errs.append(f"{key}: ref names no work {w!r}; add it to works.toml")
    if r.get("read") not in READS:
        errs.append(f"{key}: ref of {w}: write read as direct, via or none")
    if r.get("role") not in ROLES:
        errs.append(f"{key}: ref of {w}: write role as one of {', '.join(sorted(ROLES))}")
    if r.get("read") == "via" and r.get("via") not in reg.works:
        errs.append(f"{key}: ref of {w} has read via and no `via` work key; write one")
    if r.get("read") in ("direct", "via") and r.get("locator") in (None, "", "missing"):
        errs.append(f"{key}: ref of {w} is read {r.get('read')} and has no locator; write one")
    return errs


def check_entry(reg: Register, key: str, e: dict) -> list[str]:
    """Return the faults of one entry of functions.toml."""
    errs = []
    base = key.removesuffix("::*")
    exists = key in reg.funcs or (
        key.endswith("::*") and any(n.startswith(base + "::") for n in reg.funcs)
    )
    if not exists:
        errs.append(f"{key}: name does not exist in src/; remove the entry")
    if e.get("kind") not in KINDS:
        return [*errs, f"{key}: write kind as one of {', '.join(sorted(KINDS))}"]
    if e["kind"] == "same-as":
        if e.get("of") not in reg.entries:
            errs.append(f"{key}: same-as needs `of` = the name of an entry")
        if e.get("refs"):
            errs.append(f"{key}: same-as has no refs; remove them")
        return errs
    if not e.get("method"):
        errs.append(f'{key}: write method = "docs/methods/<module>.md#<heading>"')
    elif method_section(reg.root, e["method"]) is None:
        errs.append(f"{key}: method heading {e['method']} is missing; write the section")
    for r in e.get("refs", []):
        errs += check_ref(reg, key, r)
    return errs


def check_lists(reg: Register) -> list[str]:
    """Return the faults that relate the entries, the gap list and the functions of src/."""
    errs = []
    for name in reg.funcs:
        state = reg.is_gap_complete(name)
        if state is None and name not in reg.gaps:
            errs.append(
                f"{name}: public function has no entry in functions.toml and is not in "
                "docs/missing-citations.txt; write an entry"
            )
        if state is False and name not in reg.gaps:
            errs.append(
                f"{name}: entry is not complete and the name is not in "
                "docs/missing-citations.txt; write the gap reason or the source"
            )
    for name in reg.gaps:
        if name not in reg.first:
            errs.append(f"{name}: gap name is not in first-gaps.txt; the list only gets shorter")
        if name not in reg.funcs:
            errs.append(
                f"{name}: name does not exist in src/; remove it from missing-citations.txt"
            )
        if reg.is_gap_complete(name):
            errs.append(f"{name}: function is complete; remove it from missing-citations.txt")
    return errs


def check(root: pathlib.Path) -> list[str]:
    """Return the faults of the register."""
    reg = Register.load(root)
    errs = check_works(reg)
    for key, e in reg.entries.items():
        errs += check_entry(reg, key, e)
    errs += check_lists(reg)
    for path, text in outputs(reg).items():
        if (path.read_text() if path.is_file() else None) != text:
            errs.append(f"{path.relative_to(root)}: {WRITE_HINT}")
    return errs


def cite(w: dict) -> str:
    """Return a one-line citation of a work."""
    authors = "; ".join(w.get("authors", [])) or "no named author"
    s = f"{authors} ({w.get('year')}), {w.get('title')}"
    if w.get("container"):
        s += f", {w['container']}"
        s += f" {w['volume']}" if w.get("volume") else ""
        s += f"({w['issue']})" if w.get("issue") else ""
        s += f", {w['pages']}" if w.get("pages") else ""
    if w.get("doi"):
        s += f", doi {w['doi']}"
    elif w.get("url"):
        s += f", <{w['url']}>"
    return s


def bibtex(works: dict) -> str:
    """Return the BibTeX text of the register."""
    kinds = {"paper": "article", "book": "book", "report": "techreport"}
    fields = (
        ("journal", "container"),
        ("volume", "volume"),
        ("number", "issue"),
        ("pages", "pages"),
        ("publisher", "publisher"),
        ("edition", "edition"),
        ("doi", "doi"),
        ("url", "url"),
    )
    out = []
    for k in sorted(works):
        w = works[k]
        f = [("author", " and ".join(w.get("authors", []))), ("title", w.get("title"))]
        f += [("year", w.get("year"))] + [(a, w.get(b)) for a, b in fields]
        body = ",\n".join(f"  {a} = {{{v}}}" for a, v in f if v not in (None, ""))
        out.append(f"@{kinds.get(w['kind'], 'misc')}{{{k},\n{body}\n}}\n")
    return "\n".join(out)


INTRO = (
    "Each work below is named by a function of this library. The read state says in plain "
    "words whether the author of the entry read the work. A publication record that was "
    "checked in a register proves the data of the publication, not that the work was read."
)


def page(reg: Register) -> str:
    """Return the text of docs/pages/bibliography.md."""
    out = [
        "# Bibliography",
        "",
        INTRO,
        "",
    ]
    for k in sorted(reg.works):
        out += [f"## {k}", "", cite(reg.works[k]) + ".", ""]
        out += [f"Data checked: {reg.works[k].get('checked')}.", ""]
        refs = [
            (f, r)
            for f in sorted(reg.entries)
            for r in reg.entries[f].get("refs", [])
            if r["work"] == k
        ]
        if not refs:
            out += ["No function names this work yet.", ""]
        out += [
            f"- `{f}`: {r.get('role')}; locator {r.get('locator')}; {READ_WORDS[r['read']]}."
            for f, r in refs
        ]
        out.append("")
    return "\n".join(out)


def refs_block(e: dict, works: dict) -> list[str]:
    """Return the doc comment lines (`# References`) of one function."""
    lines = ["/// # References"]
    if e["kind"] == "same-as":
        return [*lines, f"/// - Same method and sources as [`{e['of']}`]."]
    lines.append(f"/// - Method: `{e['method']}` (kind: {e['kind']}).")
    for r in e.get("refs", []):
        words = READ_WORDS.get(r.get("read"), "")
        lines.append(
            f"/// - {cite(works.get(r['work'], {}))}; locator: {r.get('locator')}; "
            f"{words} ({r.get('role')})."
        )
    if not e.get("refs"):
        lines.append("/// - No source text was read for this function.")
    return lines


def rewrite(text: str, wanted: dict[int, list[str]]) -> str:
    """Return `text` with the References block set for the fn lines in `wanted`."""
    lines = text.split("\n")
    for idx in sorted(wanted, reverse=True):
        top = idx
        while top > 0 and lines[top - 1].lstrip().startswith("#["):
            top -= 1
        start = top
        while start > 0 and lines[start - 1].lstrip().startswith("///"):
            start -= 1
        indent = lines[idx][: len(lines[idx]) - len(lines[idx].lstrip())]
        doc = lines[start:top]
        for j, d in enumerate(doc):
            if d.strip() == "/// # References":
                cut = j - 1 if j > 0 and doc[j - 1].strip() == "///" else j
                doc = doc[:cut]
                break
        lines[start:top] = doc + [indent + b for b in wanted[idx]]
    return "\n".join(lines)


def sources_line(reg: Register, name: str) -> str | None:
    """Return the Sources paragraph of a function for docs/pages/functions.md, or None."""
    key = reg.covering(name)
    if key is None:
        return None
    e = reg.entries[key]
    if e["kind"] == "same-as":
        return f"**Sources:** same method and sources as `{e['of']}`."
    cited = []
    for r in e.get("refs", []):
        w = reg.works.get(r["work"], {})
        who = (w.get("authors") or ["no named author"])[0].split(",")[0]
        cited.append(f"{who} ({w.get('year')}, {r.get('read')})")
    text = f"**Sources:** method in `{e['method']}`; {e['kind']}"
    text += "; " + ", ".join(cited) if cited else "; no source text was read"
    if name in reg.gaps:
        text += f"; still in the gap list: {reg.gaps[name]}"
    return text + "."


def functions_page(reg: Register, text: str) -> str:
    """Return docs/pages/functions.md with one Sources paragraph at the end of each section."""
    lines = [ln for ln in text.split("\n") if not ln.startswith("**Sources:**")]
    out: list[str] = []
    name = None
    for ln in (*lines, "### "):
        if ln.startswith("#") and name is not None:
            while out and out[-1] == "":
                out.pop()
            src = sources_line(reg, name)
            if src:
                out.append(src)
            out.append("")
        if ln.startswith("### "):
            parts = ln[4:].replace("`", "").split()
            name = parts[0] if parts else None
        elif ln.startswith("#"):
            name = None
        out.append(ln)
    return "\n".join(out[:-1])


def counts_line(reg: Register) -> str:
    """Return the README line with the true counts."""
    done = sum(1 for n in reg.funcs if reg.is_gap_complete(n) and n not in reg.gaps)
    return (
        f"Sources: {done} of {len(reg.funcs)} public functions show a complete source and "
        f"method; {len(reg.gaps)} are still in the gap list "
        "([bibliography](docs/pages/bibliography.md))."
    )


def outputs(reg: Register) -> dict[pathlib.Path, str]:
    """Return path -> text of every file that --write makes."""
    root = reg.root
    out: dict[pathlib.Path, str] = {
        root / "docs/bibliography/works.bib": bibtex(reg.works),
        root / "docs/pages/bibliography.md": page(reg),
    }
    per_file: dict[pathlib.Path, dict[int, list[str]]] = {}
    for name, (path, idx) in reg.funcs.items():
        key = reg.covering(name)
        if key is not None:
            per_file.setdefault(path, {})[idx] = refs_block(reg.entries[key], reg.works)
    for path, wanted in per_file.items():
        out[path] = rewrite(path.read_text(), wanted)
    functions_md = root / "docs/pages/functions.md"
    if functions_md.is_file():
        out[functions_md] = functions_page(reg, functions_md.read_text())
    readme = root / "README.md"
    pat = re.compile(r"<!-- bibliography -->\n.*\n<!-- /bibliography -->")
    if readme.is_file() and pat.search(readme.read_text()):
        block = f"<!-- bibliography -->\n{counts_line(reg)}\n<!-- /bibliography -->"
        out[readme] = pat.sub(lambda _m: block, readme.read_text())
    return out


def write(root: pathlib.Path) -> None:
    """Write the generated files."""
    for path, text in outputs(Register.load(root)).items():
        if not path.is_file() or path.read_text() != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)


def main(argv: list[str] | None = None) -> int:
    """Run --check or --write."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(pathlib.Path(__file__).resolve().parent.parent))
    a = ap.parse_args(argv)
    root = pathlib.Path(a.root)
    if a.write:
        write(root)
    errs = check(root)
    for e in errs:
        print(PREFIX + e)
    if errs:
        return 1
    print("bibliography: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
