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
NOT_FOUND = "tools/bibliography.py: "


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


def slug(heading: str) -> str:
    """Return the anchor that GitHub makes from a heading text."""
    s = re.sub(r"[^\w\- ]", "", heading.strip().lower().replace("`", ""))
    return s.replace(" ", "-")


def method_sections(root: pathlib.Path, ref: str) -> str | None:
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


def covering(name: str, entries: dict) -> str | None:
    """Return the key of the entry that covers `name` (itself, or `Type::*`), or None."""
    if name in entries:
        return name
    if "::" in name and name.split("::")[0] + "::*" in entries:
        return name.split("::")[0] + "::*"
    return None


def complete(root: pathlib.Path, key: str, entries: dict, depth: int = 0) -> bool:
    """Return True when the entry `key` meets the rule of a complete function."""
    e = entries[key]
    kind = e.get("kind")
    if kind == "same-as":
        of = e.get("of")
        return depth < 8 and of in entries and complete(root, of, entries, depth + 1)
    body = method_sections(root, e.get("method", "")) if e.get("method") else None
    if kind in ("definition", "derived"):
        return body is not None and re.search(r"\*\*(Derivation|Definition)\*\*", body) is not None
    return any(
        r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
        for r in e.get("refs", [])
    )


def check(root: pathlib.Path) -> list[str]:
    """Return the faults of the register."""
    bib = root / "docs/bibliography"
    works = tomllib.loads((bib / "works.toml").read_text()) if (bib / "works.toml").is_file() else {}
    entries = tomllib.loads((bib / "functions.toml").read_text()) if (bib / "functions.toml").is_file() else {}
    gaps = load_list(root / "docs/missing-citations.txt")
    first = load_list(bib / "first-gaps.txt")
    funcs = public_functions(root)
    errs: list[str] = []
    for k, w in works.items():
        miss = [f for f in ("kind", "authors", "title", "year", "checked") if f not in w]
        if miss or w.get("kind") not in WORK_KINDS:
            errs.append(f"work {k}: write {miss or 'a kind of ' + ', '.join(sorted(WORK_KINDS))}")
    for name in funcs:
        key = covering(name, entries)
        if key is None and name not in gaps:
            errs.append(f"{name}: public function has no entry in functions.toml and is not in docs/missing-citations.txt; write an entry")
    for key, e in entries.items():
        base = key[:-3] if key.endswith("::*") else key
        if not (key in funcs or (key.endswith("::*") and any(n.startswith(base + "::") for n in funcs))):
            errs.append(f"{key}: name does not exist in src/; remove the entry")
        if e.get("kind") not in KINDS:
            errs.append(f"{key}: write kind as one of {', '.join(sorted(KINDS))}")
            continue
        if e["kind"] == "same-as":
            if e.get("of") not in entries:
                errs.append(f"{key}: same-as needs `of` = the name of an entry")
            if e.get("refs"):
                errs.append(f"{key}: same-as has no refs; remove them")
        elif e.get("method") and method_sections(root, e["method"]) is None:
            errs.append(f"{key}: method heading {e['method']} is missing; write the section")
        elif not e.get("method"):
            errs.append(f"{key}: write method = \"docs/methods/<module>.md#<heading>\"")
        for r in e.get("refs", []):
            if r.get("work") not in works:
                errs.append(f"{key}: ref names no work {r.get('work')!r}; add it to works.toml")
            if r.get("read") not in READS:
                errs.append(f"{key}: ref of {r.get('work')}: write read as direct, via or none")
            if r.get("role") not in ROLES:
                errs.append(f"{key}: ref of {r.get('work')}: write role as one of {', '.join(sorted(ROLES))}")
            if r.get("read") == "via" and r.get("via") not in works:
                errs.append(f"{key}: ref of {r.get('work')} has read via and no `via` work key; write one")
            if r.get("read") in ("direct", "via") and r.get("locator") in (None, "", "missing"):
                errs.append(f"{key}: ref of {r.get('work')} is read {r.get('read')} and has no locator; write one")
    for name, reason in gaps.items():
        key = covering(name, entries)
        if name not in first:
            errs.append(f"{name}: gap name is not in first-gaps.txt; the list only gets shorter")
        if name not in funcs:
            errs.append(f"{name}: name does not exist in src/; remove it from missing-citations.txt")
        if key is not None and complete(root, key, entries):
            errs.append(f"{name}: function is complete; remove it from missing-citations.txt")
    for name in funcs:
        key = covering(name, entries)
        if key is not None and name not in gaps and not complete(root, key, entries):
            errs.append(f"{name}: entry is not complete and the name is not in missing-citations.txt; write the gap reason or the source")
    errs += written(root, works, entries, gaps, funcs, check_only=True)
    return errs


def cite(w: dict) -> str:
    """Return a one-line citation of a work."""
    authors = "; ".join(w.get("authors", [])) or "no named author"
    s = f"{authors} ({w.get('year')}), {w.get('title')}"
    if w.get("container"):
        s += f", {w['container']}"
        if w.get("volume"):
            s += f" {w['volume']}"
        if w.get("issue"):
            s += f"({w['issue']})"
        if w.get("pages"):
            s += f", {w['pages']}"
    if w.get("doi"):
        s += f", doi {w['doi']}"
    elif w.get("url"):
        s += f", {w['url']}"
    return s


def bib(works: dict) -> str:
    """Return the BibTeX text of the register."""
    kinds = {"paper": "article", "book": "book", "report": "techreport", "standard": "misc"}
    out = []
    for k in sorted(works):
        w = works[k]
        f = [("author", " and ".join(w.get("authors", []))), ("title", w.get("title")), ("year", w.get("year"))]
        for a, b in (("journal", "container"), ("volume", "volume"), ("number", "issue"), ("pages", "pages"),
                     ("publisher", "publisher"), ("edition", "edition"), ("doi", "doi"), ("url", "url")):
            f.append((a, w.get(b)))
        body = ",\n".join(f"  {a} = {{{v}}}" for a, v in f if v not in (None, ""))
        out.append(f"@{kinds.get(w['kind'], 'misc')}{{{k},\n{body}\n}}\n")
    return "\n".join(out)


def users(entries: dict) -> dict[str, list[str]]:
    """Return work key -> sorted function names that cite it."""
    u: dict[str, list[str]] = {}
    for k, e in entries.items():
        for r in e.get("refs", []):
            u.setdefault(r["work"], []).append(k)
    return {k: sorted(set(v)) for k, v in u.items()}


def page(works: dict, entries: dict) -> str:
    """Return the text of docs/pages/bibliography.md."""
    u = users(entries)
    out = ["# Bibliography", "",
           "Each work below is named by a function of this library. The read state says in plain words "
           "whether the author of the entry read the work. A publication record that was checked in a "
           "register proves the data of the publication, not that the work was read.", ""]
    for k in sorted(works):
        w = works[k]
        out += [f"## {k}", "", cite(w) + ".", "", f"Data checked: {w.get('checked')}.", ""]
        refs = [(f, r) for f in u.get(k, []) for r in entries[f].get("refs", []) if r["work"] == k]
        if not refs:
            out += ["No function names this work yet.", ""]
        for f, r in refs:
            out.append(f"- `{f}`: {r.get('role')}; locator {r.get('locator')}; {READ_WORDS[r['read']]}.")
        out.append("")
    return "\n".join(out)


def refs_block(name: str, e: dict, entries: dict, works: dict) -> list[str]:
    """Return the doc comment lines (`# References`) of one function."""
    lines = ["///", "/// # References", "///"]
    if e["kind"] == "same-as":
        lines.append(f"/// - Same method and sources as [`{e['of']}`].")
        return lines
    lines.append(f"/// - Method: `{e['method']}` (kind: {e['kind']}).")
    for r in e.get("refs", []):
        w = works.get(r["work"], {})
        lines.append(f"/// - {cite(w)}; locator: {r.get('locator')}; {READ_WORDS.get(r.get('read'), '')} ({r.get('role')}).")
    if not e.get("refs"):
        lines.append("/// - No source text was read for this function.")
    return lines


def rewrite(text: str, wanted: dict[int, list[str]]) -> str:
    """Return `text` with the References block set for the fn lines in `wanted` (line index -> lines)."""
    lines = text.split("\n")
    for idx in sorted(wanted, reverse=True):
        top = idx
        while top > 0 and lines[top - 1].lstrip().startswith("#["):
            top -= 1
        start = top
        while start > 0 and lines[start - 1].lstrip().startswith("///"):
            start -= 1
        indent = re.match(r"\s*", lines[idx]).group(0)
        block = [indent + b for b in wanted[idx]]
        doc = lines[start:top]
        for j, d in enumerate(doc):
            if d.strip() == "/// # References":
                cut = j - 1 if j > 0 and doc[j - 1].strip() == "///" else j
                doc = doc[:cut]
                break
        lines[start:top] = doc + block
    return "\n".join(lines)


def readme_line(works: dict, entries: dict, gaps: dict, funcs: dict) -> str:
    """Return the README line with the true counts."""
    done = sum(1 for n in funcs if (covering(n, entries) and n not in gaps))
    return (f"Sources: {done} of {len(funcs)} public functions show a complete source and method; "
            f"{len(gaps)} are still in the gap list ([bibliography](docs/pages/bibliography.md)).")


def outputs(root: pathlib.Path, works: dict, entries: dict, gaps: dict, funcs: dict) -> dict[pathlib.Path, str]:
    """Return path -> text of every file that --write makes."""
    out: dict[pathlib.Path, str] = {
        root / "docs/bibliography/works.bib": bib(works),
        root / "docs/pages/bibliography.md": page(works, entries),
    }
    per_file: dict[pathlib.Path, dict[int, list[str]]] = {}
    for name, (path, idx) in funcs.items():
        key = covering(name, entries)
        if key is not None:
            per_file.setdefault(path, {})[idx] = refs_block(name, entries[key], entries, works)
    for path, wanted in per_file.items():
        out[path] = rewrite(path.read_text(), wanted)
    readme = root / "README.md"
    if readme.is_file():
        t = readme.read_text()
        line = readme_line(works, entries, gaps, funcs)
        pat = re.compile(r"<!-- bibliography -->\n.*\n<!-- /bibliography -->")
        if pat.search(t):
            out[readme] = pat.sub(lambda _m: f"<!-- bibliography -->\n{line}\n<!-- /bibliography -->", t)
    return out


def written(root, works, entries, gaps, funcs, check_only: bool) -> list[str]:
    """Write the generated files, or return the names of those that differ."""
    errs = []
    for path, text in outputs(root, works, entries, gaps, funcs).items():
        old = path.read_text() if path.is_file() else None
        if old != text:
            if check_only:
                errs.append(f"{path.relative_to(root)}: differs from the output of --write; run python3 -I tools/bibliography.py --write")
            else:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text)
    return errs


def main() -> int:
    """Run --check or --write."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(pathlib.Path(__file__).resolve().parent.parent))
    a = ap.parse_args()
    root = pathlib.Path(a.root)
    if a.write:
        bib_dir = root / "docs/bibliography"
        works = tomllib.loads((bib_dir / "works.toml").read_text())
        entries = tomllib.loads((bib_dir / "functions.toml").read_text())
        written(root, works, entries, load_list(root / "docs/missing-citations.txt"), public_functions(root), False)
    errs = check(root)
    for e in errs:
        print(NOT_FOUND + e)
    if errs:
        return 1
    print("bibliography: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
