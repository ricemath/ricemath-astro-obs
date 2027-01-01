"""Make the PHP declarations, the wrapper class and the function table from the C headers.

Run `python3 -I tools/gen_php.py` to write the files, or `--check` to compare them.
"""

from __future__ import annotations

import importlib
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))

plain = importlib.import_module("check_pages").plain
camel = importlib.import_module("gen_java_propagate").camel

HEADERS = (
    "capi/include/ricemath_astroobs.h",
    "capi/include/ricemath_astroobs_settings.h",
    "capi/include/ricemath_astro_obs_uncertain.h",
)
DECL = "php/src/declarations.h"
WRAPPER = "php/src/AstroObs.php"
PAGE = "php/README.md"
BEGIN = "<!-- BEGIN GENERATED FUNCTIONS -->"
END = "<!-- END GENERATED FUNCTIONS -->"
PROTO = re.compile(
    r"^(?P<ret>[A-Za-z_0-9 ]+?[ *]+)(?P<name>rm_astro_?obs_\w+)\((?P<params>.*)\);$",
)
TYPEDEF = re.compile(r"typedef struct (\w+) \{.*?\} \w+;", re.DOTALL)
SUFFIX = re.compile(r"(_f32_u|_u_f32|_f32|_u|_propagate|_with)$")
PREFIX = re.compile(r"^rm_astro_?obs_")
MULTI = re.MULTILINE


@dataclass(frozen=True)
class Func:
    """One C function: return type, name, parameters and the comment above it."""

    ret: str
    name: str
    params: tuple[tuple[str, str], ...]
    comment: str


def split_param(text: str) -> tuple[str, str]:
    """Split a C parameter into its type and its name."""
    m = re.match(r"^(.*?)(\w+)$", text.strip())
    if m is None:
        message = f"cannot read parameter: {text}"
        raise ValueError(message)
    ctype = re.sub(r"\s*\*\s*", " *", m.group(1)).strip()
    return ctype, m.group(2)


def parse_functions(root: Path) -> list[Func]:
    """Read every function prototype of the headers, in header order."""
    found: list[Func] = []
    for rel in HEADERS:
        comment = ""
        for line in (root / rel).read_text().splitlines():
            single = re.match(r"^/\* (.*) \*/$", line)
            if single:
                comment = single.group(1)
                continue
            m = PROTO.match(line)
            if m is None:
                continue
            raw = m.group("params").strip()
            parts = [] if raw == "void" else [split_param(p) for p in raw.split(",")]
            ret = re.sub(r"\s*\*", " *", m.group("ret").strip())
            found.append(Func(ret, m.group("name"), tuple(parts), comment))
            comment = ""
    return found


def parse_types(root: Path) -> list[str]:
    """Return each struct typedef of the headers one time, without preprocessor lines."""
    seen: dict[str, str] = {}
    for rel in HEADERS:
        text = (root / rel).read_text()
        for m in TYPEDEF.finditer(text):
            seen.setdefault(m.group(1), m.group(0))
    return list(seen.values())


def render_declarations(funcs: list[Func], types: list[str]) -> str:
    """Write the C text for FFI::cdef."""
    lines = ["/* DO NOT EDIT: made by python3 -I tools/gen_php.py from capi/include. */"]
    lines += types
    for f in funcs:
        args = ", ".join(f"{t} {n}" for t, n in f.params) or "void"
        lines.append(f"{f.ret} {f.name}({args});")
    return "\n".join(lines) + "\n"


def php_name(c_name: str) -> str:
    """Return the PHP method name of a C function."""
    return camel(PREFIX.sub("", c_name))


def is_input(ctype: str, name: str) -> bool:
    """Tell if a C parameter is an input of the PHP method."""
    if "error_detail" in ctype or name.endswith("_len") or name == "capacity":
        return False
    if name == "settings":
        return True
    return "*" not in ctype or ctype.startswith("const")


def php_param_type(ctype: str, name: str) -> str:
    """Return the PHP type of an input parameter."""
    if name == "settings":
        return "Settings"
    if ctype == "const char *":
        return "string"
    if "*" in ctype:
        return "?array" if name == "corr" else "array"
    if ctype.startswith("rm_measured"):
        return "Measured"
    return "int" if ctype == "int32_t" else "float"


def outputs(f: Func) -> list[tuple[str, str]]:
    """Return the output parameters of a function."""
    return [
        (t, n) for t, n in f.params
        if "*" in t and not is_input(t, n) and "error_detail" not in t
    ]


def php_return_type(f: Func) -> str:
    """Return the PHP result type of a function."""
    outs = outputs(f)
    has_detail = any("error_detail" in t for t, _ in f.params)
    if not has_detail:
        return "string" if f.ret.startswith("const char") else "int"
    if any(n == "out_grad" for _, n in outs):
        return "PropagateResult"
    if not outs:
        return "void"
    ctype = outs[0][0]
    table = {
        "rm_measured_out *": "MeasuredResult", "rm_measured_out_f32 *": "MeasuredResult",
        "rm_astroobs_line_fit *": "LineFit", "rm_astroobs_line_fit_f32 *": "LineFit",
        "rm_astroobs_key_info *": "KeyInfo", "char *": "string",
        "double *": "float", "float *": "float",
    }
    return table.get(ctype, "int")


def render_method(f: Func) -> str:
    """Write the PHP static method of one C function."""
    ins = [(t, n) for t, n in f.params if is_input(t, n)]
    sig = ", ".join(f"{php_param_type(t, n)} ${camel(n)}" for t, n in ins)
    spec = ", ".join(f"{t} {n}" for t, n in f.params)
    args = ", ".join(f"${camel(n)}" for _, n in ins)
    ret = php_return_type(f)
    call = f"Native::call('{f.name}', '{spec}', [{args}])"
    body = f"        {call};" if ret == "void" else f"        return {call};"
    doc = f.comment or f"Call {f.name}."
    return (
        f"    /** {doc} */\n"
        f"    public static function {php_name(f.name)}({sig}): {ret}\n"
        f"    {{\n{body}\n    }}\n"
    )


def render_wrapper(funcs: list[Func]) -> str:
    """Write the PHP class with one static method for each C function."""
    head = (
        "<?php\n// DO NOT EDIT: made by python3 -I tools/gen_php.py from capi/include.\n"
        "declare(strict_types=1);\n\nnamespace RiceMath\\AstroObs;\n\n"
        "/** Static methods, one for each function of the C library. */\n"
        "final class AstroObs\n{\n"
    )
    return head + "\n".join(render_method(f) for f in funcs) + "}\n"


def sections(text: str) -> dict[str, str]:
    """Map each ### function section of functions.md to its body."""
    parts = re.split(r"^#{2,4} (.*)$", text, flags=MULTI)
    return {
        h.strip().replace("`", "").split()[0].replace("_", "").lower(): b
        for h, b in zip(parts[1::2], parts[2::2], strict=False) if h.strip()
    }


def input_notes(body: str) -> dict[str, str]:
    """Return the first sentence of each input bullet of a section."""
    block = re.search(r"\*\*Inputs:\*\*\n((?:- .*\n?)+)", body)
    notes: dict[str, str] = {}
    if block is None:
        return notes
    for m in re.finditer(r"^- `(\w+)`: (.*)$", block.group(1), MULTI):
        notes[m.group(1)] = m.group(2).split(". ")[0].rstrip(".")
    return notes


def group_funcs(funcs: list[Func]) -> dict[str, list[Func]]:
    """Group the forms of a function (float, uncertain, settings) under the plain name."""
    groups: dict[str, list[Func]] = {}
    for f in funcs:
        base = SUFFIX.sub("", f.name)
        groups.setdefault(base, []).append(f)
    return groups


def table_row(base: str, forms: list[Func], ref: dict[str, str]) -> str:
    """Write one table line: all forms, inputs with units, result with unit."""
    names = ", ".join(f"`{php_name(f.name)}`" for f in forms)
    main = forms[0]
    body = ref.get(php_name(base).lower())
    notes = input_notes(body) if body else {}
    ins = [n for t, n in main.params if is_input(t, n) and n != "settings"]
    parts = [f"`{n}`" + (f" ({notes[n]})" if n in notes else "") for n in ins]
    result = main.comment.replace("Result: ", "").rstrip(".") or "see the C header"
    return f"| {names} | {'; '.join(parts) or 'none'} | {result} |"


def render_table(funcs: list[Func], ref_text: str) -> str:
    """Write the function table and the plain words of each documented function."""
    ref = sections(ref_text)
    lines = ["| Methods | Inputs | Result |", "| --- | --- | --- |"]
    for base, forms in group_funcs(funcs).items():
        lines.append(table_row(base, forms, ref))
    return "\n".join(lines)


def render_sections(funcs: list[Func], ref_text: str, names: list[str]) -> str:
    """Write one section for each public function of the Rust crate."""
    ref = sections(ref_text)
    by_name = {php_name(f.name).lower(): f for f in funcs}
    out: list[str] = []
    for name in names:
        key = camel(name).lower()
        text = plain(ref.get(key, ""))
        func = by_name.get(key)
        if text is None or func is None:
            continue
        out.append(f"### {camel(name)}\n\n**In plain words:** {text}\n")
    return "\n".join(out)


def public_names(root: Path) -> list[str]:
    """Return the function names that src/lib.rs re-exports at the crate root."""
    text = (root / "src/lib.rs").read_text()
    names: list[str] = []
    for block in re.findall(r"^pub use \w+::(?:\{([^}]*)\}|(\w+));", text, MULTI):
        names += [w.strip() for w in (block[0] or block[1]).split(",") if w.strip()]
    return [n for n in names if n.islower() or "_" in n]


def render_page(root: Path, funcs: list[Func]) -> str:
    """Return the page with the generated block between the two marker comments."""
    page = (root / PAGE).read_text()
    ref_text = (root / "docs/pages/functions.md").read_text()
    block = (
        render_table(funcs, ref_text) + "\n\n## Function details\n\n"
        + render_sections(funcs, ref_text, public_names(root))
    )
    head, rest = page.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    return f"{head}{BEGIN}\n{block}\n{END}{tail}"


def outputs_by_path(root: Path) -> dict[str, str]:
    """Return the text of each generated file, by path."""
    funcs = parse_functions(root)
    sys.path.insert(0, str(ROOT / "tools"))
    number_forms = __import__("gen_c_number_forms")
    added = number_forms.added_names()
    batch = {
        "rm_astroobs_airmass_plane_parallel_batch": "the other languages get the batch calls with a later task",
        "rm_astroobs_observed_magnitude_batch": "the other languages get the batch calls with a later task",
        "rm_astroobs_signal_to_noise_batch": "the other languages get the batch calls with a later task",
    }
    return {
        DECL: render_declarations(funcs, parse_types(root)),
        "php/not-in-this-package.tsv": "# function\treason\n"
        + "".join(f"{name}\t{number_forms.REASON}\n" for name in sorted(added))
        + "".join(f"{name}\t{reason}\n" for name, reason in sorted(batch.items())),
        WRAPPER: render_wrapper([f for f in funcs if f.name not in added]),
        PAGE: render_page(root, [f for f in funcs if f.name not in added]),
    }


def read_or_empty(path: Path) -> str:
    """Return the text of a file, or an empty text when the file is absent."""
    return path.read_text() if path.exists() else ""


def main() -> int:
    """Write the generated files, or compare them with `--check`."""
    texts = outputs_by_path(ROOT)
    check = "--check" in sys.argv
    stale = [p for p, t in texts.items() if read_or_empty(ROOT / p) != t]
    if check:
        for p in stale:
            print(f"gen_php: {p} is not up to date; run python3 -I tools/gen_php.py")
        return 1 if stale else 0
    for p in stale:
        (ROOT / p).write_text(texts[p])
        print(f"gen_php: wrote {p}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
