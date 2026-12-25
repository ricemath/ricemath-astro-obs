"""Appends Measured overloads to ada/src packages from a compact table (run once per package).

Each form: (Ada name, [(param, rust_limit_name, low, high)], prelude, gradient expression list).
"""

import re
import sys
from pathlib import Path

SRC = Path(__file__).resolve().parents[2] / "ada" / "src"
INF = "Real'Last"


def lst(prefix: str, items: list[str], suffix: str, indent: int) -> str:
    """One line when it fits in 79 columns, else one item on each line."""
    one = prefix + ", ".join(items) + suffix
    if len(one) <= 79:
        return one
    pad = " " * indent
    return prefix + (",\n" + pad).join(items) + suffix


def camel(name: str) -> str:
    return "_".join(p.capitalize() for p in name.split("_"))


def spec_text(fn: str, params: list[str]) -> str:
    n = len(params)
    names = ", ".join(camel(p) for p in params)
    return (
        f"   function {camel(fn)}\n"
        f"     ({names} : Unc.Measured;\n"
        f"      Correlation : Unc.Matrix := Unc.Identity ({n}))\n"
        "      return Unc.Propagated;\n"
    )


def body_text(fn: str, params: list[str], lims: list[tuple[str, str]], decl: str, grad: list[str]) -> str:
    n = len(params)
    f = camel(fn)
    out = ""
    for i, p in enumerate(params, 1):
        out += f'   U_N_{f}_{i} : aliased constant String := "{p}";\n'
    args = ", ".join(f"{camel(p)}.Value" for p in params)
    names = ", ".join(camel(p) for p in params)
    limits = ",\n              ".join(
        f"(U_N_{f}_{i}'Access, {lo}, {hi})" for i, (lo, hi) in enumerate(lims, 1)
    )
    out += (
        f"   function {f}\n"
        f"     ({names} : Unc.Measured;\n"
        f"      Correlation : Unc.Matrix := Unc.Identity ({n}))\n"
        "      return Unc.Propagated\n"
        "   is\n"
        f"      X : constant Real := U_Unwrap ({f} ({args}));\n"
        f"{decl}"
        "   begin\n"
        "      return\n"
        "        Unc.Propagate\n"
        f"          (Limits      => [{limits}],\n"
        f"           Plain_Value => X,\n"
        f"           Gradient    => [{', '.join(grad)}],\n"
        f"           Inputs      => [{args}],\n"
        f"           Std_Dev     => [{', '.join(camel(p) + '.Std_Dev' for p in params)}],\n"
        "           Correlation => Correlation);\n"
        f"   end {f};\n\n"
    )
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
