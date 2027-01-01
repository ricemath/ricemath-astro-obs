"""Write the Swift wrapper files and the function table of swift/README.md.

Use `python3 -I tools/gen_swift.py` to write the files, `--check` to compare them.
The wrapper reads the C headers and the Java page; it does no calculation.
"""
from __future__ import annotations

import importlib.util
import re
import sys
from itertools import starmap
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("ricemath_astroobs", "ricemath_astro_obs_uncertain", "ricemath_astroobs_settings")
SRC = ROOT / "swift/Sources/RiceMathAstroObs"
TESTS = ROOT / "swift/tests/RiceMathAstroObsTests"
PAGE = ROOT / "swift/README.md"
JAVA_PAGE = ROOT / "java/README.md"
REFERENCE = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- BEGIN GENERATED FUNCTION TABLE -->"
END = "<!-- END GENERATED FUNCTION TABLE -->"
HEAD = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n\n"
MANUAL = {
    "error_kind", "error_kind_name", "version", "note_text",
}
SCALARS = {
    "double": "Double", "float": "Float", "int32_t": "Int32",
    "rm_measured": "Measured", "rm_measured_f32": "MeasuredF32",
}
ARRAYS = {"const double*": "Double", "const float*": "Float"}
OUTS = {
    "double*": ("Double", "var out = 0.0", "out"),
    "float*": ("Float", "var out: Float = 0", "out"),
    "rm_measured_out*": ("MeasuredResult", "var out = rm_measured_out()", "MeasuredResult(out)"),
    "rm_measured_out_f32*": (
        "MeasuredResultF32", "var out = rm_measured_out_f32()", "MeasuredResultF32(out)",
    ),
    "rm_astroobs_line_fit*": (
        "LineFit", "var out = rm_astroobs_line_fit()",
        "LineFit(slope: out.slope, intercept: out.intercept)",
    ),
    "rm_astroobs_line_fit_f32*": (
        "LineFitF32", "var out = rm_astroobs_line_fit_f32()",
        "LineFitF32(slope: out.slope, intercept: out.intercept)",
    ),
}
KEYWORDS = {"in", "for", "func", "let", "var", "is", "as", "default", "repeat"}
SUFFIXES = (("_f32_u", "uncertain float"), ("_f32", "float"), ("_u", "uncertain"))


class Proto(NamedTuple):
    """One C prototype: its name without the prefix, its parameters and its result unit."""

    name: str
    params: list[tuple[str, str]]
    unit: str


def parse_headers() -> list[Proto]:
    """Return the prototypes of the three headers in file order."""
    found: list[Proto] = []
    pattern = re.compile(r"^(?:int32_t|const char ?\*|size_t) ?rm_astro_?obs_(\w+)\(([^)]*)\);")
    for stem in HEADERS:
        unit = ""
        for line in (ROOT / "capi/include" / f"{stem}.h").read_text().splitlines():
            note = re.match(r"/\* Result: (.*?)\.? \*/", line)
            unit = note.group(1) if note else unit
            m = pattern.match(line.strip())
            if m:
                found.append(Proto(m.group(1), parse_params(m.group(2)), unit))
    return found


def parse_params(text: str) -> list[tuple[str, str]]:
    """Return (type, name) pairs of a C parameter list."""
    pairs = []
    for part in (p.strip() for p in text.split(",")):
        m = re.match(r"^(.*[\s*])(\w+)$", part)
        if m:
            pairs.append((re.sub(r"\s*\*", "*", m.group(1)).strip(), m.group(2)))
    return pairs


def camel(name: str) -> str:
    """Turn a snake case name into a camel case name."""
    parts = name.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def label(name: str) -> str:
    """Return the Swift label of a C parameter name."""
    text = camel(name)
    return f"`{text}`" if text in KEYWORDS else text


def split_name(name: str) -> tuple[str, str]:
    """Return the base name and the form of a C function name."""
    form = "double"
    for suffix, text in SUFFIXES:
        if name.endswith(suffix):
            name, form = name[: -len(suffix)], text
            break
    if name.endswith("_with"):
        name = name[: -len("_with")]
        form += ", with settings"
    return name, form


def is_settings(ctype: str, name: str) -> bool:
    """Return true for the settings block parameter."""
    return ctype == "const uint8_t*" and name == "settings"


def is_plain(proto: Proto) -> bool:
    """Return true for a prototype that the generic writer handles."""
    if proto.name in MANUAL or proto.name.startswith("settings_"):
        return False
    return not proto.name.endswith("_propagate")


def swift_params(proto: Proto) -> list[tuple[str, str, str]]:
    """Return (label, Swift type, kind) of each input of a plain prototype."""
    body = proto.params[:-2]
    out = []
    for i, (ctype, name) in enumerate(body):
        if is_settings(ctype, name):
            out.append(("settings", "Settings", "settings"))
        elif ctype in ARRAYS:
            out.append((label(name), "[" + ARRAYS[ctype] + "]", "array"))
        elif ctype == "size_t":
            continue
        elif ctype in SCALARS:
            out.append((label(name), SCALARS[ctype], "scalar"))
        else:
            message = f"unknown C type {ctype} in {proto.name} at {i}"
            raise SystemExit(message)
    return out


def call_text(proto: Proto, params: list[tuple[str, str, str]]) -> str:
    """Write the C call with its arguments."""
    args = []
    arrays = iter([p for p in params if p[2] == "array"])
    for ctype, name in proto.params[:-2]:
        if is_settings(ctype, name):
            args.append("sp")
        elif ctype in ARRAYS:
            lab = next(arrays)[0]
            args.extend((f"p_{lab}.baseAddress", f"{lab}.count"))
        elif ctype in SCALARS:
            args.append(label(name) + (".c" if SCALARS[ctype].startswith("Measured") else ""))
    args += ["&out", "&detail"]
    return f"rm_astroobs_{proto.name}({', '.join(args)})"


def wrap_call(call: str, params: list[tuple[str, str, str]]) -> list[str]:
    """Nest the call inside the closures that give pointers."""
    inner = [call]
    for lab, _, kind in reversed(params):
        if kind == "settings":
            inner = ["settings.withPointer { sp in", *["    " + x for x in inner], "}"]
        elif kind == "array":
            inner = [
                f"safe_{lab}.withUnsafeBufferPointer {{ p_{lab} in",
                *["    " + x for x in inner], "}",
            ]
    return inner


def render_call(proto: Proto) -> str:
    """Write the Swift function of one plain C prototype."""
    base, _ = split_name(proto.name)
    params = swift_params(proto)
    out_type, out_init, out_value = OUTS[proto.params[-2][0]]
    signature = ", ".join(f"{lab}: {kind}" for lab, kind, _ in params)
    lines = [
        f"/// Call the C function `rm_astroobs_{proto.name}`."
        + (f" Result: {proto.unit}." if proto.unit else ""),
        f"public func {camel(base)}({signature}) throws -> {out_type} {{",
    ]
    for lab, kind, how in params:
        if how == "array":
            zero = "0" if kind == "[Float]" else "0.0"
            lines.append(f"    let safe_{lab} = {lab}.isEmpty ? [{zero}] : {lab}")
    lines += [f"    {out_init}", "    var detail = rm_astroobs_error_detail()"]
    wrapped = wrap_call(call_text(proto, params), params)
    lines.append("    let code = " + wrapped[0])
    lines += ["    " + x for x in wrapped[1:]]
    lines += ["    try check(code, detail)", f"    return {out_value}", "}", ""]
    return "\n".join(lines)


def functions_file(protos: list[Proto]) -> str:
    """Write Functions.swift."""
    body = "\n".join(render_call(p) for p in protos if is_plain(p))
    return HEAD + "import CRiceMathAstroObs\n\n" + body


def measured_count(protos: list[Proto], name: str) -> int:
    """Return the count of measured inputs of the uncertain form that matches a propagate."""
    stem = name[: -len("_propagate")]
    for p in protos:
        if p.name == stem + "_u":
            return sum(1 for t, _ in p.params if t == "rm_measured")
    message = f"no uncertain form for {name}"
    raise SystemExit(message)


def render_propagate(proto: Proto, count: int) -> str:
    """Write the Swift function of one propagate prototype."""
    stem = proto.name[: -len("_propagate")]
    base, _ = split_name(stem)
    extra = [(label(n), t) for t, n in proto.params[:-8] if not is_settings(t, n)]
    has_settings = any(starmap(is_settings, proto.params))
    head = (["settings: Settings"] if has_settings else [])
    head += [f"{lab}: {SCALARS[t]}" for lab, t in extra]
    head += [
        "values: [Double]", "stdDevs: [Double]", "correlation: [Double]? = nil",
    ]
    args = (["sp"] if has_settings else []) + [lab for lab, _ in extra]
    args += [
        "pv.baseAddress", "ps.baseAddress", "pc", "&outValue", "&outStdDev", "&outNote",
        "pg.baseAddress", "&detail",
    ]
    call = f"rm_astroobs_{proto.name}({', '.join(args)})"
    inner = [
        "values.withUnsafeBufferPointer { pv in",
        "    stdDevs.withUnsafeBufferPointer { ps in",
        "        safeCorrelation.withUnsafeBufferPointer { pcb in",
        "            gradient.withUnsafeMutableBufferPointer { pg in",
        "                let pc = correlation == nil ? nil : pcb.baseAddress",
        f"                return {call}",
        "            }", "        }", "    }", "}",
    ]
    if has_settings:
        inner = ["settings.withPointer { sp in", *["    " + x for x in inner], "}"]
    lines = [
        f"/// Call the C function `rm_astroobs_{proto.name}`: values, standard deviations and an",
        "/// optional row-major correlation matrix. The result holds the gradient.",
        f"public func {camel(base)}Propagate({', '.join(head)}) throws -> PropagateResult {{",
        f"    try checkPropagateInputs(values, stdDevs, correlation, count: {count})",
        "    let safeCorrelation = correlation ?? [0.0]",
        "    var outValue = 0.0",
        "    var outStdDev = 0.0",
        "    var outNote: Int32 = 0",
        f"    var gradient = [Double](repeating: 0.0, count: {count})",
        "    var detail = rm_astroobs_error_detail()",
        "    let code = " + inner[0],
        *["    " + x for x in inner[1:]],
        "    try check(code, detail)",
        "    return PropagateResult(",
        "        value: outValue, stdDev: outStdDev, noteCode: outNote, gradient: gradient)",
        "}", "",
    ]
    return "\n".join(lines)


def propagate_file(protos: list[Proto]) -> str:
    """Write Propagate.swift."""
    parts = [
        render_propagate(p, measured_count(protos, p.name))
        for p in protos if p.name.endswith("_propagate")
    ]
    helper = (
        "/// Check the counts of the arrays of a propagate call before the C library reads them.\n"
        "func checkPropagateInputs(\n"
        "    _ values: [Double], _ stdDevs: [Double], _ correlation: [Double]?, count: Int\n"
        ") throws {\n"
        "    guard values.count == count, stdDevs.count == count else {\n"
        "        throw AstroObsError(\n"
        '            kind: .invalidInput, field: "values",\n'
        '            reason: "expected \\(count) values and \\(count) standard deviations")\n'
        "    }\n"
        "    if let matrix = correlation, matrix.count != count * count {\n"
        "        throw AstroObsError(\n"
        '            kind: .invalidInput, field: "correlation",\n'
        '            reason: "expected \\(count * count) numbers, row by row")\n'
        "    }\n"
        "}\n\n"
    )
    return HEAD + "import CRiceMathAstroObs\n\n" + helper + "\n".join(parts)


def scalar_arg(kind: str, index: int, *, single: bool) -> str:
    """Write the expression of one scalar argument of the replay table."""
    if kind == "Int32":
        return f"Int32(v[{index}])"
    return f"Float(v[{index}])" if single else f"v[{index}]"


def dispatch_case(proto: Proto, *, single: bool) -> str:
    """Write one case of the replay switch for a plain function."""
    base, _ = split_name(proto.name)
    params = swift_params(proto)
    arrays = [p for p in params if p[2] == "array"]
    cast = "Float" if single else "Double"
    lines = [f'    case "{base}":']
    if not arrays:
        args = ", ".join(
            f"{lab}: {scalar_arg(kind, i, single=single)}"
            for i, (lab, kind, _) in enumerate(params)
        )
        lines.append(f"        return [Double(try {camel(base)}({args}))]")
    elif len(arrays) == 1:
        arg = f"{arrays[0][0]}: v.map {{ {cast}($0) }}"
        lines.append(f"        return [Double(try {camel(base)}({arg}))]")
    else:
        lines += array_pair_case(base, params, single=single)
    return "\n".join(lines)


def array_pair_case(
    base: str, params: list[tuple[str, str, str]], *, single: bool,
) -> list[str]:
    """Write the lines of a replay case that takes two arrays and optional scalars."""
    cast = "Float" if single else "Double"
    first, second = params[0][0], params[1][0]
    scalars = params[2:]
    split = f"splitArrays(v, wire: wire, scalars: {len(scalars)})"
    rest = "rest" if scalars else "_"
    lines = [f"        let (xs, ys, {rest}) = {split}"]
    args = [
        f"{first}: xs.map {{ {cast}($0) }}", f"{second}: ys.map {{ {cast}($0) }}",
    ]
    args += [f"{lab}: {cast}(rest[{i}])" for i, (lab, _, _) in enumerate(scalars)]
    call = f"{camel(base)}({', '.join(args)})"
    if base == "langley_fit":
        lines.extend((
            f"        let fit = try {call}",
            "        return [Double(fit.slope), Double(fit.intercept)]",
        ))
    else:
        lines.append(f"        return [Double(try {call})]")
    return lines


def dispatch_file(protos: list[Proto]) -> str:
    """Write Dispatch.swift: replay tables for the test target."""
    plain = [p for p in protos if is_plain(p) and not has_special(p)]
    doubles = [p for p in plain if not p.name.endswith("_f32")]
    singles = [p for p in plain if p.name.endswith("_f32")]
    names = sorted({split_name(p.name)[0] for p in protos if is_plain(p)})
    parts = [HEAD + "import RiceMathAstroObs\n\n"]
    for single, group in ((False, doubles), (True, singles)):
        fn = "callSingle" if single else "callDouble"
        head = (
            f"func {fn}(_ name: String, _ v: [Double], wire: Bool) throws -> [Double]? {{\n"
            "    switch name {\n"
        )
        cases = "\n".join(dispatch_case(p, single=single) for p in group)
        parts.extend((head, cases, "\n    default:\n        return nil\n    }\n}\n\n"))
    props = [p for p in protos if p.name.endswith("_propagate") and "_with_" not in p.name]
    parts.append(
        "func callPropagate(_ name: String, _ v: [Double]) throws -> PropagateResult? {\n"
        "    let zero = [Double](repeating: 0.0, count: v.count)\n    switch name {\n"
    )
    for p in props:
        stem = split_name(p.name[: -len("_propagate")])[0]
        parts.append(
            f'    case "{stem}":\n        return try {camel(stem)}Propagate('
            "values: v, stdDevs: zero)\n"
        )
    parts.append("    default:\n        return nil\n    }\n}\n\n")
    quoted = ",\n    ".join(f'"{n}"' for n in names)
    parts.append(f"let wrappedFunctionNames: [String] = [\n    {quoted},\n]\n")
    return "".join(parts)


def has_special(proto: Proto) -> bool:
    """Return true for a function that the replay table leaves out."""
    types = {t for t, _ in proto.params}
    return bool({"rm_measured", "rm_measured_f32"} & types) or any(
        starmap(is_settings, proto.params)
    )


def java_sections() -> dict[str, tuple[str, str]]:
    """Return the Java page sections through the Kotlin generator."""
    spec = importlib.util.spec_from_file_location("gen_kotlin", ROOT / "tools/gen_kotlin.py")
    if spec is None or spec.loader is None:
        message = "cannot load tools/gen_kotlin.py"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    sys.modules["gen_kotlin"] = module
    spec.loader.exec_module(module)
    return module.java_sections()


def _camel_name(match: re.Match[str]) -> str:
    """Turn a backticked snake case name into a backticked camel case name."""
    return "`" + camel(match.group(1)) + "`"


def cell(text: str) -> str:
    """Make text safe for a table cell, with camel case names for the inputs."""
    return re.sub(r"`(\w+)`", _camel_name, text).replace("|", "/")


def groups(protos: list[Proto]) -> dict[str, list[str]]:
    """Map each Swift function name to the forms that it has, in file order."""
    seen: dict[str, list[str]] = {}
    for p in protos:
        if p.name in MANUAL or p.name.startswith("settings_"):
            continue
        base, form = split_name(p.name)
        if p.name.endswith("_propagate"):
            base, form = split_name(p.name[: -len("_propagate")])[0], "propagate"
        forms = seen.setdefault(camel(base), [])
        form = form.replace("double, with settings", "with settings")
        for part in form.split(", "):
            if part not in forms:
                forms.append(part)
    return seen


def fallback_cells(protos: list[Proto], name: str) -> tuple[str, str]:
    """Write the inputs and the result of a function that the Java page does not describe."""
    for p in protos:
        base, _ = split_name(p.name)
        if camel(base) == name and is_plain(p) and not has_special(p):
            inputs = "; ".join(f"`{lab}`: {kind}" for lab, kind, _ in swift_params(p))
            return inputs or "none", f"Result unit: {p.unit}" if p.unit else "The result"
    return "see the details below", "see the details below"


def table_text(protos: list[Proto]) -> str:
    """Write the function table: one line for each function name."""
    sections = java_sections()
    rows = ["| Function | Forms | Inputs | Result |", "| --- | --- | --- | --- |"]
    for name, forms in groups(protos).items():
        inputs, result = sections.get(name, ("", ""))
        if not inputs:
            inputs, result = fallback_cells(protos, name)
        rows.append(f"| `{name}` | {', '.join(forms)} | {cell(inputs)} | {cell(result)} |")
    return "\n".join(rows) + "\n"


def details_text(protos: list[Proto]) -> str:
    """Write one section for each function that the Java page documents."""
    names = set(groups(protos))
    found: dict[str, str] = {}
    for page in (REFERENCE, JAVA_PAGE):
        pattern = r"^### (\w+)\n(.*?)(?=^#{2,3} )"
        for m in re.finditer(pattern, page.read_text(), re.DOTALL | re.MULTILINE):
            plain = re.search(
                r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", m.group(2), re.DOTALL,
            )
            key = camel(m.group(1)) if page == REFERENCE else m.group(1)
            if plain is not None and key in names:
                found[key] = plain.group(1)
    return "\n".join(f"### {k}\n\n**In plain words:**{found[k]}\n" for k in groups(protos)
                     if k in found)


def page_text(protos: list[Proto]) -> str:
    """Return the page with a new function table between the markers."""
    page = PAGE.read_text()
    if BEGIN not in page or END not in page:
        message = "swift/README.md has no function table markers"
        raise SystemExit(message)
    head, rest = page.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    body = table_text(protos) + "\n## Function details\n\n" + details_text(protos)
    return head + BEGIN + "\n" + body + END + tail


def outputs() -> dict[Path, str]:
    """Return each generated file with its text."""
    protos = parse_headers()
    sys.path.insert(0, str(ROOT / "tools"))
    number_forms = __import__("gen_c_number_forms")
    added = number_forms.added_names()
    batch = {
        "rm_astroobs_airmass_plane_parallel_batch": "the other languages get the batch calls with a later task",
        "rm_astroobs_observed_magnitude_batch": "the other languages get the batch calls with a later task",
        "rm_astroobs_signal_to_noise_batch": "the other languages get the batch calls with a later task",
    }
    protos = [p for p in protos if "rm_astroobs_" + p.name not in added]
    return {
        ROOT / "swift/not-in-this-package.tsv": "# function\treason\n"
        + "".join(f"{name}\t{number_forms.REASON}\n" for name in sorted(added))
        + "".join(f"{name}\t{reason}\n" for name, reason in sorted(batch.items())),
        SRC / "Functions.swift": functions_file(protos),
        SRC / "Propagate.swift": propagate_file(protos),
        TESTS / "Dispatch.swift": dispatch_file(protos),
        PAGE: page_text(protos),
    }


def main() -> int:
    """Write the files, or with --check list the files that differ."""
    files = outputs()
    if "--check" not in sys.argv:
        for path, text in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        return 0
    stale = [q for q, t in files.items() if not q.exists() or q.read_text() != t]
    for path in stale:
        print(f"gen_swift: {path.relative_to(ROOT)} differs; run tools/gen_swift.py")
    return int(bool(stale))


if __name__ == "__main__":
    sys.exit(main())
