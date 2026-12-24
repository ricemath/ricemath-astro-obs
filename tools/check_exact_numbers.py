"""Exact-number check: no rounded decimal literal in the code of the files of tools/exact_scope.txt.

Standard library only. Run with `python3 -I tools/check_exact_numbers.py` (add `--self-test` for the
cases). See docs/expansion/exact-numbers-rs.md for the rule and the marks.
"""

import re
import sys
from collections.abc import Iterator
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCOPE = ROOT / "tools" / "exact_scope.txt"
NUMBER = re.compile(
    r"(?P<int>[0-9][0-9_]*)"
    r"(?P<frac>\.(?![.A-Za-z_])(?:[0-9][0-9_]*)?)?"
    r"(?P<exp>[eE][+-]?_*[0-9][0-9_]*)?"
    r"(?P<suffix>[A-Za-z][A-Za-z0-9_]*)?"
)


OPENERS = re.compile(
    r"(?P<line>//[^\n]*)"
    r"|(?P<block>/\*)"
    r"|(?P<raw>(?<![A-Za-z0-9_])r#*\")"
    r"|(?P<string>\"(?:\\.|[^\"\\])*\")"
    r"|(?P<char>'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|.)|[^\\'])')",
    re.DOTALL,
)


def block_end(text: str, start: int) -> int:
    """Return the index after the (nested) block comment that starts at `start`."""
    depth, i = 0, start
    while i < len(text):
        two = text[i : i + 2]
        if two == "/*":
            depth += 1
            i += 2
        elif two == "*/":
            depth -= 1
            i += 2
            if depth == 0:
                return i
        else:
            i += 1
    return len(text)


def raw_end(text: str, start: int) -> int:
    """Return the index after the raw string that starts at `start`."""
    hashes = 0
    while text[start + 1 + hashes : start + 2 + hashes] == "#":
        hashes += 1
    end = text.find('"' + "#" * hashes, start + 2 + hashes)
    return len(text) if end < 0 else end + 1 + hashes


def blank(span: str) -> str:
    """Return a blank of the same lines as `span`."""
    return " " + "\n" * span.count("\n")


def scan(text: str) -> tuple[list[str], dict[int, str]]:
    """Return (code lines, line comments by line number); strings and comments are blanked."""
    out: list[str] = []
    comments: dict[int, str] = {}
    pos = 0
    while True:
        m = OPENERS.search(text, pos)
        if m is None:
            out.append(text[pos:])
            break
        out.append(text[pos : m.start()])
        kind = m.lastgroup
        end = m.end()
        if kind == "line":
            comments[text.count("\n", 0, m.start()) + 1] = m.group()
        elif kind == "block":
            end = block_end(text, m.start())
        elif kind == "raw":
            end = raw_end(text, m.start())
        out.append(blank(text[m.start() : end]) if kind != "line" else " ")
        pos = end
    return "".join(out).split("\n"), comments


NUMBER_START = re.compile(r"(?<![A-Za-z0-9_])[0-9]")


def literal_value(m: re.Match) -> Fraction | None:
    """Return the value of a decimal literal, or None when the token is not one."""
    suffix = m.group("suffix") or ""
    decimal = bool(m.group("frac") or m.group("exp")) or suffix in ("f32", "f64")
    if not decimal or re.match(r"0[xob]", m.group(0)):
        return None
    mant = (m.group("int") + (m.group("frac") or "")).replace("_", "").rstrip(".")
    ex = (m.group("exp") or "e0")[1:].replace("_", "")
    return Fraction(mant) * Fraction(10) ** int(ex)


def decimal_literals(code_line: str) -> Iterator[tuple[str, Fraction]]:
    """Yield (text, value) for each decimal literal of one line of code."""
    pos = 0
    while True:
        start = NUMBER_START.search(code_line, pos)
        if start is None:
            return
        m = NUMBER.match(code_line, start.start())
        if m is None:
            pos = start.end()
            continue
        pos = m.end()
        if code_line[: start.start()].rstrip().endswith(".") and not code_line[
            : start.start()
        ].rstrip().endswith(".."):
            continue  # a tuple index
        value = literal_value(m)
        if value is not None:
            yield m.group(0), value


def is_binary_exact(value: Fraction) -> bool:
    """Tell whether the decimal text of a literal is exact in binary."""
    den = value.denominator
    return den & (den - 1) == 0


def is_power_of_ten(value: Fraction) -> bool:
    """Tell whether the value is 10 to a power of 0 or more."""
    return value.denominator == 1 and re.fullmatch(r"10*", str(value.numerator)) is not None


MARK = re.compile(
    r"//\s*(cited-begin|cited-end|cited|exact-ok-begin|exact-ok-end|exact-ok)\b(:?)(.*)$"
)
NEEDS_TEXT = ("cited", "exact-ok", "cited-begin", "exact-ok-begin")


def read_mark(comment: str, where: str) -> tuple[str | None, list[str]]:
    """Return the kind of the mark of a comment and the errors of a mark without text."""
    m = MARK.match(comment)
    if m is None:
        return None, []
    kind, colon, rest = m.group(1), m.group(2), m.group(3).strip()
    if kind in NEEDS_TEXT and not (colon and rest):
        return None, [f"{where}: mark `{kind}` has no text after the colon"]
    return kind, []


def check_text(text: str, name: str = "<text>") -> list[str]:
    """Return a list of error messages."""
    errors: list[str] = []
    code, comments = scan(text)
    cut = next((i for i, line in enumerate(code) if line.strip() == "#[cfg(test)]"), len(code))
    state = {"cited": False, "exact": False}
    flips = {
        "cited-begin": ("cited", True),
        "cited-end": ("cited", False),
        "exact-ok-begin": ("exact", True),
        "exact-ok-end": ("exact", False),
    }
    for idx in range(cut):
        no = idx + 1
        kind, bad = read_mark(comments.get(no, ""), f"{name}:{no}")
        errors += bad
        if kind in flips:
            state[flips[kind][0]] = flips[kind][1]
        covered = state["cited"] or state["exact"] or kind in ("cited", "exact-ok")
        for text_lit, value in decimal_literals(code[idx]):
            if not (is_binary_exact(value) or is_power_of_ten(value) or covered):
                errors.append(f"{name}:{no}: decimal literal {text_lit} is not exact")
    return errors


def run_check() -> int:
    """Check each file of the scope list; return the exit code."""
    errors = []
    for raw in SCOPE.read_text().splitlines():
        rel = raw.strip()
        if not rel:
            continue
        path = ROOT / rel
        if not path.is_file():
            print(f"check_exact_numbers: path of tools/exact_scope.txt does not exist: {rel}")
            return 1
        errors += check_text(path.read_text(), rel)
    for err in errors:
        print(f"check_exact_numbers: {err}")
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


def self_test() -> int:
    """Run the cases of each form that passes, each form that fails and each token form."""
    cases = [
        ("fn f() { let a = 0.3333333333333333; }", 1),
        ("fn f() { let a = 1.0 / 3.0; }", 0),
        ("let a = 0.5; let b = 1.5; let c = 0.125; let d = 1e3; let e = 2.0;", 0),
        ("let a = 1e5; let b = 1_000.0; let c = 3f64;", 0),
        ("let a = 1e-7;", 1),
        ("let a = 0.1; // cited: Smith 2000", 0),
        ("let a = 0.1; // cited:", 2),
        ("let a = 0.1; // exact-ok: tolerance", 0),
        ("let a = 0.1; // exact-ok", 2),
        ("// cited-begin: Table 1\nlet a = 0.1;\n// cited-end\nlet b = 0.2;", 1),
        ("// exact-ok-begin: formula\nlet a = 0.1;\n// exact-ok-end", 0),
        ("// exact-ok-begin:\nlet a = 0.1;\n// exact-ok-end", 2),
        ("let a = 2.5e3; let b = 1_000.5;", 0),
        ("let a = 0.7e0;", 1),
        ("let a = 1;let b = 0x1F; let c = 0b101; let d = 0o7; let e = 12u32;", 0),
        ("let a = pair.0; let b = x.1.max(2); let r = 1..2; let m = 1.max(2);", 0),
        ('let s = "0.1"; let c = \'0\'; // 0.1\n/* 0.1 */ let l: &\'a str = r#"0.1"#;', 0),
        ("let a = 0.1;\n#[cfg(test)]\nmod t { fn f() { let b = 0.1; } }", 1),
        ("let a = 1.0e2; let b = 3.;", 0),
        ("let a = 2.5f32; let b = 0.3f64;", 1),
    ]
    bad = 0
    for text, want in cases:
        got = len(check_text(text))
        if got != want:
            print(f"self-test FAILED: {text!r}: {got} errors, want {want}")
            bad += 1
    if bad:
        return 1
    print(f"check_exact_numbers: self-test ok ({len(cases)} cases)")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or the check."""
    if "--self-test" in argv:
        return self_test()
    return run_check()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
