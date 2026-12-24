"""Write python/pyrmathastroobs/__init__.pyi with plain-first overload pairs.

Each plain float function gets the original signature, then the uncertain one.
Run: python3 -I tools/gen_python_stub.py.
The input is the stub itself: the first `def` of each name is the plain signature, so a second run
changes nothing. The array functions and the f32 lane keep one plain signature.
"""

import re
from pathlib import Path

STUB = Path(__file__).resolve().parents[1] / "python" / "pyrmathastroobs" / "__init__.pyi"
DEF = re.compile(r"^def (\w+)\((.*?)\) -> (\w+): \.\.\.$", re.DOTALL | re.MULTILINE)
OVERLAP = "  # pyright: ignore[reportOverlappingOverload]"
PREAMBLE = "from typing import Final\n"
NEW_PREAMBLE = (
    "from typing import Final, Protocol, TypeVar, overload\n\n"
    "class _Measured(Protocol):\n"
    "    @property\n"
    "    def nominal(self) -> float: ...\n"
    "    @property\n"
    "    def std_dev(self) -> float: ...\n\n"
    '_M = TypeVar("_M", bound=_Measured)\n'
)


def line(name: str, params: list[tuple[str, str]], result: str) -> str:
    """One def; it is split over lines when it is long."""
    flat = ", ".join(f"{n}: {t}" for n, t in params)
    text = f"def {name}({flat}) -> {result}: ..."
    if len(text) <= 100:
        return text
    body = "".join(f"    {n}: {t},\n" for n, t in params)
    return f"def {name}(\n{body}) -> {result}: ..."


def mark(text: str) -> str:
    """Put the overlap note on the first line of a def."""
    first, _, rest = text.partition("\n")
    return first + OVERLAP + ("\n" + rest if rest else "")


def main() -> None:
    """Rewrite the stub."""
    text = STUB.read_text(encoding="utf-8")
    text = re.sub(r"  # pyright:[^\n]*", "", text)
    text = text.replace('M = TypeVar("M"', '_M = TypeVar("_M"')
    text = text.replace("__M", "_M")
    first = DEF.search(text)
    assert first is not None
    head = re.sub(r"(@overload\n)+$", "", text[: first.start()])
    if "_Measured" not in head:
        head = head.replace(PREAMBLE, NEW_PREAMBLE, 1)
        head = head.replace(
            "class AstroObsError(Exception):",
            "class NearLimitWarning(UserWarning): ...\n\nclass AstroObsError(Exception):",
            1,
        )
    seen: set[str] = set()
    out = []
    for match in DEF.finditer(text):
        name, raw, result = match.groups()
        if name in seen:
            continue
        seen.add(name)
        params = [
            (p.split(":")[0].strip(), p.split(":")[1].strip())
            for p in raw.replace("\n", " ").split(",")
            if p.strip()
        ]
        scalar = result == "float" and all(t == "float" for _, t in params)
        if scalar and not name.endswith("_f32"):
            out.append("@overload")
            out.append(mark(line(name, params, "float")))
            out.append("@overload")
            out.append(line(name, [(n, "_M | float") for n, _ in params], "_M"))
        else:
            out.append(line(name, params, result))
    STUB.write_text(head + "\n".join(out) + "\n", encoding="utf-8")


main()
