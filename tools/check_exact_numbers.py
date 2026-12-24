"""Exact-number check: no rounded decimal literal in the code of the files of tools/exact_scope.txt.

Standard library only. Run with `python3 -I tools/check_exact_numbers.py` (add `--self-test` for the
cases). See docs/expansion/exact-numbers-rs.md for the rule and the marks.
"""

import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCOPE = ROOT / "tools" / "exact_scope.txt"
IDENT = re.compile(r"[A-Za-z0-9_]")
NUMBER = re.compile(
    r"(?P<int>[0-9][0-9_]*)"
    r"(?P<frac>\.(?![.A-Za-z_])(?:[0-9][0-9_]*)?)?"
    r"(?P<exp>[eE][+-]?_*[0-9][0-9_]*)?"
    r"(?P<suffix>[A-Za-z][A-Za-z0-9_]*)?"
)


def scan(text):
    """Return (code, comments): code has comments, strings and characters blanked, line by line."""
    code = []
    comments = {}
    i, n, line = 0, len(text), 1
    depth = 0
    cur = []

    def newline():
        nonlocal cur
        code.append("".join(cur))
        cur = []

    while i < n:
        c = text[i]
        two = text[i : i + 2]
        if depth:
            if two == "/*":
                depth += 1
                i += 2
            elif two == "*/":
                depth -= 1
                i += 2
            else:
                if c == "\n":
                    newline()
                    line += 1
                i += 1
            continue
        if two == "//":
            j = text.find("\n", i)
            j = n if j < 0 else j
            comments[line] = text[i:j]
            i = j
        elif two == "/*":
            depth = 1
            i += 2
        elif c == "r" and re.match(r'r#*"', text[i:]) and not (i and IDENT.match(text[i - 1])):
            hashes = len(re.match(r"r(#*)", text[i:]).group(1))
            end = text.find('"' + "#" * hashes, i + 2 + hashes)
            end = n if end < 0 else end + 1 + hashes
            for ch in text[i:end]:
                if ch == "\n":
                    newline()
                    line += 1
            cur.append(" ")
            i = end
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            for ch in text[i : j + 1]:
                if ch == "\n":
                    newline()
                    line += 1
            cur.append(" ")
            i = j + 1
        elif c == "'":
            m = re.match(r"'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|.)|[^\\'])'", text[i:])
            if m:
                cur.append(" ")
                i += m.end()
            else:
                cur.append(c)
                i += 1
        else:
            if c == "\n":
                newline()
                line += 1
            else:
                cur.append(c)
            i += 1
    newline()
    return code, comments


def decimal_literals(code_line):
    """Yield (text, value) for each decimal literal of one line of code."""
    pos = 0
    while pos < len(code_line):
        ch = code_line[pos]
        if not ch.isdigit() or (pos and IDENT.match(code_line[pos - 1])):
            pos += 1
            continue
        m = NUMBER.match(code_line, pos)
        text = m.group(0)
        prev = code_line[:pos].rstrip()
        pos = m.end()
        if prev.endswith(".") and not prev.endswith(".."):
            continue  # tuple index
        if re.match(r"0[xob]", text):
            continue
        suffix = m.group("suffix") or ""
        if suffix and suffix not in ("f32", "f64"):
            if not (m.group("exp") is None and suffix[0] in "eE"):
                if not m.group("frac") and not m.group("exp"):
                    continue
        if suffix in ("f32", "f64") or m.group("frac") or m.group("exp"):
            body = (m.group("int") + (m.group("frac") or "") + (m.group("exp") or "")).replace("_", "")
            mant, _, ex = re.split(r"([eE])", body, maxsplit=1) if re.search("[eE]", body) else (body, "", "0")
            value = Fraction(mant if not mant.endswith(".") else mant[:-1]) * Fraction(10) ** int(ex)
            yield text, value


def is_binary_exact(value):
    den = value.denominator
    return den & (den - 1) == 0


def is_power_of_ten(value):
    if value.denominator != 1 or value < 1:
        return False
    return set(str(value.numerator)[1:]) <= {"0"} and str(value.numerator)[0] == "1"


def check_text(text, name="<text>"):
    """Return a list of error messages."""
    errors = []
    code, comments = scan(text)
    cut = len(code)
    for idx, line in enumerate(code):
        if line.strip() == "#[cfg(test)]":
            cut = idx
            break
    cited = exact = False
    for idx in range(cut):
        no = idx + 1
        mark = comments.get(no, "")
        kind = None
        m = re.match(r"//\s*(cited-begin|cited-end|cited|exact-ok-begin|exact-ok-end|exact-ok)\b(:?)(.*)$", mark)
        if m:
            kind, colon, rest = m.group(1), m.group(2), m.group(3).strip()
            if kind in ("cited", "exact-ok", "cited-begin", "exact-ok-begin"):
                if not colon or not rest:
                    errors.append(f"{name}:{no}: mark `{kind}` has no text after the colon")
                    kind = None
        if kind == "cited-begin":
            cited = True
        elif kind == "cited-end":
            cited = False
        elif kind == "exact-ok-begin":
            exact = True
        elif kind == "exact-ok-end":
            exact = False
        for text_lit, value in decimal_literals(code[idx]):
            if is_binary_exact(value) or is_power_of_ten(value):
                continue
            if cited or exact or kind in ("cited", "exact-ok"):
                continue
            errors.append(f"{name}:{no}: decimal literal {text_lit} is not exact")
    return errors


def run_check():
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


def self_test():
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


def main(argv):
    if "--self-test" in argv:
        return self_test()
    return run_check()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
