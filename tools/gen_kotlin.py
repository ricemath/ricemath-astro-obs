"""Write the Kotlin wrapper files and the function table of kotlin/README.md.

Use `python3 -I tools/gen_kotlin.py` to write the files, `--check` to compare them.
The wrapper reads the Java sources and the C headers; it does no calculation.
"""

from __future__ import annotations

import importlib
import re
import sys
from pathlib import Path
from typing import NamedTuple

sys.path.insert(0, str(Path(__file__).resolve().parent))
NUMBER_FORMS = importlib.import_module("gen_c_number_forms")

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/astroobs/AstroObs.java"
HEADERS = ("ricemath_astroobs", "ricemath_astro_obs_uncertain", "ricemath_astroobs_settings")
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/astroobs/kotlin"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
JAVA_PAGE = ROOT / "java/README.md"
BEGIN = "<!-- BEGIN GENERATED FUNCTION TABLE -->"
END = "<!-- END GENERATED FUNCTION TABLE -->"
HEAD = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources and the C headers.\n"
PKG = "package com.ricemath.astroobs.kotlin\n\n"
TYPES = {
    "double": "Double",
    "float": "Float",
    "int": "Int",
    "long": "Long",
    "boolean": "Boolean",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "double[][]": "Array<DoubleArray>",
    "String": "String",
    "LineFit": "LineFit",
    "LineFitF32": "LineFitF32",
    "Measured": "Measured",
    "MeasuredResult": "MeasuredResult",
    "Settings": "Settings",
    "AstroObs.LineFit": "LineFit",
    "AstroObs.LineFitF32": "LineFitF32",
    "AstroObsException.Kind": "ErrorKind",
}
SETTINGS_FUNCTIONS = (
    (
        "settings_default",
        "defaultSettings",
        "fun defaultSettings(): Settings = Settings()",
        "Make settings that hold the default value of each key.",
    ),
    (
        "settings_get",
        "value",
        "fun Settings.value(key: String): Any = get(key)",
        "Read the value of a key: a number, or the name of a named key.",
    ),
    ("settings_get_named", "value", "", "Read the name of a named key through `value`."),
    (
        "settings_set",
        "setNumber",
        "fun Settings.setNumber(key: String, value: Double) = set(key, value)",
        "Set a number key.",
    ),
    (
        "settings_set_named",
        "setName",
        "fun Settings.setName(key: String, name: String) = setNamed(key, name)",
        "Set a named key, for example a curve name.",
    ),
    (
        "settings_apply_yaml",
        "applyYamlText",
        "fun Settings.applyYamlText(text: String): Long = applyYaml(text)",
        "Apply settings text in YAML form and return the count of keys set.",
    ),
    (
        "settings_apply_env_text",
        "applyEnvironmentText",
        "fun Settings.applyEnvironmentText(text: String): Long = applyEnvText(text)",
        "Apply settings text in environment form and return the count of keys set.",
    ),
    (
        "settings_apply_env_var",
        "applyEnvironmentVariable",
        (
            "fun Settings.applyEnvironmentVariable(name: String, value: String): Boolean =\n"
            "    applyEnvVar(name, value)"
        ),
        "Apply one environment variable; return true when the library knows its name.",
    ),
    (
        "settings_write_yaml",
        "toYaml",
        "fun Settings.toYaml(): String = yaml()",
        "Write the settings as YAML text.",
    ),
    (
        "settings_fingerprint",
        "fingerprintValue",
        "fun Settings.fingerprintValue(): Long = fingerprint()",
        "Return the fingerprint of the settings.",
    ),
    (
        "settings_validate",
        "validateSettings",
        "fun Settings.validateSettings() = validate()",
        "Check the settings and throw an error when they are not valid.",
    ),
    (
        "settings_info",
        "describeKeys",
        (
            "fun Settings.describeKeys(): Map<String, com.ricemath.astroobs.Settings.Entry> =\n"
            "    describe()"
        ),
        "Describe each key: its value, its standard deviation and its source.",
    ),
)
NOT_IN_JAVA = {
    "settings_size": "The Java Settings class uses the block size inside its own code.",
    "settings_align": "The Java Settings class uses the block alignment inside its own code.",
    "settings_key_count": "The Java Settings class has no call for the key count.",
}
MEASURED_REASON = (
    "The Java package gives measured inputs through the propagate call, not this form."
)


class Method(NamedTuple):
    """One public static method of the Java class."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    doc: list[str]
    c_names: list[str]


def camel_doc(lines: list[str]) -> list[str]:
    """Turn Javadoc lines into KDoc lines."""
    out = []
    for raw in lines:
        text = re.sub(r"\{@link ([\w.#]+)\}", r"[\1]", raw.strip().lstrip("*").strip())
        text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
        out.append(text)
    while out and not out[0]:
        out.pop(0)
    while out and not out[-1]:
        out.pop()
    return out


def parse_params(text: str) -> list[tuple[str, str]]:
    """Return (type, name) pairs of a Java parameter list."""
    pairs = []
    for part in (p.strip() for p in text.split(",")):
        if part:
            kind, _, name = part.rpartition(" ")
            pairs.append((kind.strip(), name))
    return pairs


def parse_java(text: str) -> list[Method]:
    """Return the public static methods of AstroObs.java in file order."""
    pattern = re.compile(
        r"(?:/\*\*((?:(?!\*/).)*)\*/\s*)?public static ([\w.\[\]]+) (\w+)\(([^)]*)\)\s*\{",
        re.DOTALL,
    )
    found = []
    matches = list(pattern.finditer(text))
    for index, m in enumerate(matches):
        doc, ret, name, params = m.groups()
        stop = matches[index + 1].start() if index + 1 < len(matches) else len(text)
        body = text[m.end() : stop]
        c_names = re.findall(r'Native\.\w+\(\s*"([a-z0-9_]+)"', body)
        found.append(
            Method(
                name,
                ret,
                parse_params(params),
                camel_doc((doc or "").splitlines()),
                c_names,
            )
        )
    return found


def kotlin_type(java_type: str) -> str:
    """Map a Java type to its Kotlin type."""
    if java_type not in TYPES:
        message = f"unknown Java type: {java_type}"
        raise SystemExit(message)
    return TYPES[java_type]


def render_method(method: Method) -> str:
    """Write the Kotlin wrapper of one Java method."""
    last = len(method.params) - 1
    params = []
    for i, (kind, name) in enumerate(method.params):
        if name == "correlation" and i == last:
            params.append(f"{name}: {kotlin_type(kind)}? = null")
        else:
            params.append(f"{name}: {kotlin_type(kind)}")
    call = ", ".join(name for _, name in method.params)
    doc = [line for line in method.doc if line] or [f"Call `{method.name}`."]
    doc = [line for line in doc if not line.startswith("@throws")] + [
        "@throws AstroObsException when the C library rejects an input or has no result",
    ]
    tags = ", ".join("rm_astroobs_" + c for c in method.c_names)
    lines = ["/**", *[(" * " + line).rstrip() for line in doc]]
    if tags:
        lines += [" *", f" * C function: {tags}"]
    lines.append(" */")
    head = f"fun {method.name}({', '.join(params)}): {kotlin_type(method.ret)}"
    if len(head) > 96:
        joined = ",\n    ".join(params)
        head = f"fun {method.name}(\n    {joined},\n): {kotlin_type(method.ret)}"
    return "\n".join(lines) + f"\n{head} =\n    AstroObs.{method.name}({call})\n"


def functions_file(methods: list[Method]) -> str:
    """Write Functions.kt."""
    body = "\n".join(render_method(m) for m in methods)
    return HEAD + PKG + "import com.ricemath.astroobs.AstroObs\n\n" + body


def types_file() -> str:
    """Write Types.kt with the names of the Java types."""
    return (
        HEAD + PKG + "/** A measured value and its standard deviation. */\n"
        "typealias Measured = com.ricemath.astroobs.Measured\n\n"
        "/** Result of a call with measured inputs: value, standard deviation, warnings. */\n"
        "typealias MeasuredResult = com.ricemath.astroobs.MeasuredResult\n\n"
        "/** The error of a call: kind, field, reason and the detail numbers. */\n"
        "typealias AstroObsException = com.ricemath.astroobs.AstroObsException\n\n"
        "/** The kind of an error. */\n"
        "typealias ErrorKind = com.ricemath.astroobs.AstroObsException.Kind\n\n"
        "/** Least-squares line in double precision: `slope` and `intercept`. */\n"
        "typealias LineFit = com.ricemath.astroobs.AstroObs.LineFit\n\n"
        "/** Least-squares line in single precision: `slope` and `intercept`. */\n"
        "typealias LineFitF32 = com.ricemath.astroobs.AstroObs.LineFitF32\n\n"
        "/** The settings of the library: keys with a value, a source and a name. */\n"
        "typealias Settings = com.ricemath.astroobs.Settings\n"
    )


def settings_file() -> str:
    """Write Settings.kt: extension functions over the Java Settings class."""
    parts = [HEAD + PKG]
    for c_name, _, code, doc in SETTINGS_FUNCTIONS:
        if code:
            tags = [f"rm_astroobs_{c}" for c, _, k, _ in SETTINGS_FUNCTIONS if k == code]
            if c_name == "settings_get":
                tags.append("rm_astroobs_settings_get_named")
            parts.append(f"/**\n * {doc}\n *\n * C function: {', '.join(tags)}\n */\n{code}\n")
    return "\n".join(parts)


def header_names() -> list[str]:
    """Return the C function names, without the prefix, from the three headers."""
    names: set[str] = set()
    for stem in HEADERS:
        text = (ROOT / "capi/include" / f"{stem}.h").read_text()
        names.update(re.findall(r"rm_astroobs_(\w+)\(", text))
    return sorted(names)


def tsv_text(methods: list[Method]) -> str:
    """Write the lines of the C functions that the Java package does not have."""
    covered = {c for m in methods for c in m.c_names}
    covered.update(c for c, _, _, _ in SETTINGS_FUNCTIONS)
    rows = []
    for name in header_names():
        if name in covered:
            continue
        reason = (
            NUMBER_FORMS.REASON
            if "rm_astroobs_" + name in NUMBER_FORMS.added_names()
            else NOT_IN_JAVA.get(name)
        )
        if reason is None:
            reason = MEASURED_REASON if re.search(r"_u$", name) else None
        if reason is None:
            message = f"C function {name} has no Java method and no reason in tools/gen_kotlin.py"
            raise SystemExit(message)
        rows.append(f"{name}\t{reason}\n")
    return "".join(rows)


def java_sections() -> dict[str, tuple[str, str]]:
    """Map each function name of the Java page to its inputs text and its result text."""
    text = JAVA_PAGE.read_text()
    out: dict[str, tuple[str, str]] = {}
    for m in re.finditer(r"^### (\w+)\n(.*?)(?=^#{2,3} )", text, re.DOTALL | re.MULTILINE):
        body = m.group(2)
        inputs = re.search(r"\*\*Inputs:\*\*\n((?:- .*\n)+)", body)
        result = re.search(r"\*\*Result:\*\* (.*)", body)
        first = "none"
        if inputs:
            first = "; ".join(
                re.sub(r"\s+", " ", line[2:]).split(". ")[0].rstrip(".")
                for line in inputs.group(1).splitlines()
            )
        out[m.group(1)] = (first, result.group(1).split(". ")[0].rstrip(".") if result else "")
    return out


def _camel_name(match: re.Match[str]) -> str:
    """Turn a backticked snake case name into a backticked camel case name."""
    return "`" + re.sub(r"_(\w)", lambda k: k.group(1).upper(), match.group(1)) + "`"


def cell(text: str) -> str:
    """Make text safe for a table cell, with camel case names for the inputs."""
    return re.sub(r"`(\w+)`", _camel_name, text).replace("|", "/")


def table_text(methods: list[Method]) -> str:
    """Write the function table: one line for each function name."""
    sections = java_sections()
    seen: dict[str, list[Method]] = {}
    for m in methods:
        seen.setdefault(m.name, []).append(m)
    rows = [
        "| Function | Forms | Inputs | Result |",
        "| --- | --- | --- | --- |",
    ]
    for name, group in seen.items():
        kinds = sorted({_form(m) for m in group})
        inputs, result = sections.get(name, ("see the Java page of the same name", ""))
        sig = "; ".join(f"{n}: {kotlin_type(t)}" for t, n in group[0].params)
        rows.append(
            f"| `{name}` | {', '.join(kinds)} | {cell(inputs or sig)} | {cell(result or '-')} |",
        )
    return "\n".join(rows) + "\n"


def details_text(methods: list[Method]) -> str:
    """Write one section for each function that the Java page documents."""
    text = JAVA_PAGE.read_text()
    first = {}
    for m in methods:
        first.setdefault(m.name, m)
    parts = []
    for m in re.finditer(r"^### (\w+)\n(.*?)(?=^#{2,3} )", text, re.DOTALL | re.MULTILINE):
        plain = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", m.group(2), re.DOTALL)
        method = first.get(m.group(1))
        if plain is None or method is None:
            continue
        params = ", ".join(f"{n}: {kotlin_type(t)}" for t, n in method.params)
        sig = f"fun {method.name}({params}): {kotlin_type(method.ret)}"
        parts.append(f"### {method.name}\n\n`{sig}`\n\n**In plain words:**{plain.group(1)}\n")
    return "\n".join(parts)


def _form(method: Method) -> str:
    """Name the form of a method for the table."""
    names = {t for t, _ in method.params}
    if method.name.endswith("Propagate"):
        return "uncertain (arrays)"
    if "Settings" in names:
        return "with settings"
    if "Measured" in names:
        return "uncertain"
    return "float" if {"float", "float[]"} & names else "double"


def page_text(methods: list[Method]) -> str:
    """Return the page with a new function table between the markers."""
    page = PAGE.read_text()
    if BEGIN not in page or END not in page:
        message = "kotlin/README.md has no function table markers"
        raise SystemExit(message)
    head, rest = page.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    body = table_text(methods) + "\n## Function details\n\n" + details_text(methods)
    return head + BEGIN + "\n" + body + END + tail


def outputs() -> dict[Path, str]:
    """Return each generated file with its text."""
    methods = parse_java(JAVA.read_text())
    return {
        OUT / "Functions.kt": functions_file(methods),
        OUT / "Types.kt": types_file(),
        OUT / "Settings.kt": settings_file(),
        TSV: tsv_text(methods),
        PAGE: page_text(methods),
    }


def main() -> int:
    """Write the files, or with --check compare them and fail on a difference."""
    check = "--check" in sys.argv
    bad = 0
    for path, text in outputs().items():
        if check:
            if not path.exists() or path.read_text() != text:
                print(f"gen_kotlin: {path.relative_to(ROOT)} differs; run tools/gen_kotlin.py")
                bad += 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
