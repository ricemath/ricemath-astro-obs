"""Appends Measured overloads to ada/src packages from a compact table (run once per package).

Each form: (Ada name, [(param, rust_limit_name, low, high)], prelude, gradient expression list).
"""

import re
import sys
from pathlib import Path

SRC = Path(__file__).resolve().parents[2] / "ada" / "src"
INF = "Real'Last"
COUNTER = 0


def lst(prefix: str, items: list[str], suffix: str, indent: int) -> str:
    """One line when it fits in 79 columns, else one item on each line."""
    one = prefix + ", ".join(items) + suffix
    if len(one) <= 79:
        return one
    pad = " " * indent
    return prefix + (",\n" + pad).join(items) + suffix


def lst(prefix: str, items: list[str], suffix: str, indent: int) -> str:
    """One line when it fits in 79 columns, else one item on each line."""
    one = prefix + ", ".join(items) + suffix
    if len(one.split("\n")[0]) <= 79:
        return one
    return prefix + (",\n" + " " * indent).join(items) + suffix


def camel(name: str) -> str:
    return "_".join(p.capitalize() for p in name.split("_"))


def head(f: str, params: list[str]) -> str:
    n = len(params)
    names = lst("     (", [camel(p) for p in params], " : Unc.Measured;\n", 6)
    if len(names.split("\n")[0]) > 79 or names.count("\n") > 1:
        names = "     (" + ",\n      ".join(camel(p) for p in params) + " : Unc.Measured;\n"
    return (
        f"   function {f}\n{names}"
        f"      Correlation : Unc.Matrix := Unc.Identity ({n}))\n"
        "      return Unc.Propagated"
    )


def spec_text(fn: str, params: list[str]) -> str:
    return head(camel(fn), params) + ";\n"


def body_text(fn: str, params: list[str], lims: list[tuple[str, str]], decl: str, grad: list[str]) -> str:
    f = camel(fn)
    global COUNTER
    COUNTER += 1
    tag = f"U2_{COUNTER}"
    out = ""
    for i, p in enumerate(params, 1):
        out += f'   {tag}_{i} : aliased constant String := "{p}";\n'
    args = [f"{camel(p)}.Value" for p in params]
    sds = [f"{camel(p)}.Std_Dev" for p in params]
    limits = [f"({tag}_{i}'Access, {lo}, {hi})" for i, (lo, hi) in enumerate(lims, 1)]
    out += head(f, params) + "\n   is\n"
    call = ", ".join(args)
    if len(f"        U_Unwrap ({f} ({call}));") > 79:
        call = ",\n               ".join(args)
        out += f"      X : constant Real :=\n        U_Unwrap\n          ({f}\n             ({call}));\n"
    else:
        out += f"      X : constant Real :=\n        U_Unwrap ({f} ({call}));\n"
    out += decl
    out += "   begin\n      return\n        Unc.Propagate\n"
    out += "          (Limits      =>\n             [" + ",\n              ".join(limits) + "],\n"
    out += "           Plain_Value => X,\n"
    out += "           Gradient    =>\n             [" + ",\n              ".join(grad) + "],\n"
    out += "           Inputs      =>\n             [" + ",\n              ".join(args) + "],\n"
    out += "           Std_Dev     =>\n             [" + ",\n              ".join(sds) + "],\n"
    out += f"           Correlation => Correlation);\n   end {f};\n\n"
    return out


def insert_before_end(path: Path, text: str, pkg: str) -> None:
    src = path.read_text()
    marker = f"end Ricemath_Astro_Obs.{pkg};"
    idx = src.rindex(marker)
    path.write_text(src[:idx] + text + src[idx:])


def apply(pkg: str, forms: list[tuple], helper: str = "") -> None:
    spec = "   --  Uncertainty overloads of part 2: Measured inputs in the plain order.\n"
    body = helper
    for fn, params, lims, decl, grad in forms:
        spec += spec_text(fn, params)
        body += body_text(fn, params, lims, decl, grad)
    insert_before_end(SRC / f"ricemath_astro_obs-{pkg.lower()}.ads", spec, pkg)
    insert_before_end(SRC / f"ricemath_astro_obs-{pkg.lower()}.adb", body, pkg)


if __name__ == "__main__":
    sys.exit("import this module from the form tables")
