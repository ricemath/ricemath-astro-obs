"""Generate independent SVERIF points; --upstream-src enables repository route X."""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
import math
import random
import sys
from pathlib import Path
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
fm = importlib.import_module("formulas")
mp = fm.mp
ccd = importlib.import_module("gen_ccdeq")
msum = importlib.import_module("gen_magsum")
shell = importlib.import_module("gen_shellrefraction")
hrate = importlib.import_module("gen_horizonrate")
wlaw = importlib.import_module("gen_wavelaw")

WAVE = ("optical_depth_power_law", "angstrom_exponent", "rayleigh_optical_depth")
FILES = [ROOT / "tests" / "fixtures" / n for n in ("values.tsv", "values_f32.tsv")]
# tests/uncertain.rs replays uncertain_reference.tsv (derivatives, not plain results).
FILES += sorted(
    p for p in (ROOT / "tests" / "data").glob("*.tsv") if p.name != "uncertain_reference.tsv"
)


def f32(v: float) -> float:
    """Round to float32 and back."""
    with np.errstate(over="ignore", invalid="ignore"):
        return float(np.float32(v))


def oracle(name: str, a: list, part: str = "-") -> object:
    """Route O value (60 digits) of one function; langley_fit gives one component."""
    args = [mp.mpf(v) for v in a]
    if name == "langley_fit":
        return fm.o_langley_fit(*args)[part]
    if name.endswith("_ccd"):
        return ccd.oracle(name.removesuffix("_ccd"), "o", *args)
    if name in msum.NAMES:
        return msum.oracle(name, *args)
    if name in hrate.NAMES:
        return hrate.oracle(name, *args)
    if name in shell.NAMES:
        return shell.oracle(name, *args)
    return (wlaw.rel(name, *args, split=False) if name in WAVE
            else getattr(fm, "o_" + name)(*args))


def scaled(name: str, a: list, part: str) -> tuple:
    """Return O and its condition scale using relative central differences of step 1e-25."""
    o = oracle(name, a, part)
    if not isinstance(o, mp.mpf) or not mp.isfinite(o):
        message = "no finite value"
        raise ValueError(message)
    scale = abs(mp.mpf(o))
    for i, v in enumerate(a):
        h = mp.mpf(abs(v)) * mp.mpf("1e-25") or mp.mpf("1e-25")
        up = list(map(mp.mpf, a))
        dn = up.copy()
        up[i] += h
        dn[i] -= h
        hi_v, lo_v = mp.mpf(oracle(name, up, part)), mp.mpf(oracle(name, dn, part))
        scale += abs(mp.mpf(v) * (hi_v - lo_v) / (2 * h))
    return o, scale


def load() -> tuple:
    """Per function: k, argument count, ranges; and the set of fixture inputs rounded to float32."""
    info: dict = {}
    seen: set = set()
    for path in FILES:
        header = None
        for line in path.read_text().splitlines():
            if line.startswith("#"):
                continue
            cells = line.split("\t")
            if header is None:
                header = cells
                if "variant" not in header or "error" not in header:
                    break  # other table layout: not a plain-result table
                continue
            row = dict(zip(header, cells, strict=True))
            args = [float(row[f"a{i}"]) for i in range(1, 9) if row[f"a{i}"] != "-"]
            seen.add((row["function"], tuple(f32(v) for v in args)))
            if row["error"] != "-" or row["function"] == "langley_fit":
                continue
            new = {"k": row["k"], "n": len(args), "lo": args.copy(), "hi": args.copy()}
            d = info.setdefault(row["function"], new)
            if len(args) == d["n"]:
                d["lo"] = list(map(min, d["lo"], args))
                d["hi"] = list(map(max, d["hi"], args))
    return info, seen


def draw(rng: ModuleType, lo: float, hi: float) -> float:
    """One value of the range, log-uniform when the range is wide and positive."""
    if lo > 0 and hi / lo > 100:
        return math.exp(rng.uniform(math.log(lo), math.log(hi)))
    return rng.uniform(lo, hi)


def points(name: str, d: dict, rng: ModuleType, seen: set) -> list:
    """Three float32-exact main points, one float64 point, two near-end points."""
    plans = ["main"] * 3 + ["f64"] + ["lo", "hi"]
    out = []
    for slot, plan in enumerate(plans):
        for _ in range(400):
            a = [draw(rng, lo, hi) for lo, hi in zip(d["lo"], d["hi"], strict=True)]
            j = slot % d["n"]
            span = d["hi"][j] - d["lo"][j]
            if plan == "lo":
                a[j] = d["lo"][j] + span * 1e-3
            elif plan == "hi":
                a[j] = d["hi"][j] - span * 1e-3
            a = [a[i] if plan == "f64" else f32(a[i]) for i in range(len(a))]
            key = (name, tuple(f32(v) for v in a))
            if key in seen:
                continue
            radius = a[1] if name.startswith("airmass_") and len(a) > 1 else 0
            radius = a[2] if name in shell.NAMES else radius
            if radius > float(np.finfo(np.float32).max) / 4:
                continue
            if not all(math.isfinite(v) for v in a):
                continue
            try:
                o, scale = scaled(name, a, "-")
            except (ValueError, ZeroDivisionError, fm.NoValueError):
                continue
            if not (1e-30 < abs(o) < 1e30 and scale < 1e30):
                continue
            seen.add(key)
            out.append((name, "-", a, "f64" if plan == "f64" else "both", o, scale))
            break
    return out


def langley(rng: ModuleType) -> list:
    """Four Langley fits (the last one float64), slope and intercept rows."""
    out = []
    for slot in range(4):
        xs = sorted(rng.sample(range(100, 300), 4))
        x = [f32(v / 100) if slot < 3 else v / 100 + 1e-9 * slot for v in xs]
        y = [10 + 0.2 * v + rng.uniform(-0.05, 0.05) for v in x]
        y = [f32(v) if slot < 3 else v for v in y]
        a = x + y
        for part in ("slope", "intercept"):
            o, scale = scaled("langley_fit", a, part)
            out.append(("langley_fit", part, a, "f64" if slot == 3 else "both", o, scale))
    return out


def main() -> None:
    """Write the table."""
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--date", default=dt.datetime.now(dt.UTC).date().isoformat())
    ap.add_argument("--upstream-src", default=None)
    ns = ap.parse_args()
    upstream = ns.upstream_src is not None and Path(ns.upstream_src).is_dir()
    info, seen = load()
    rng = random
    rng.seed(20261206)
    total = info["magnitude_total"]
    total["n"] = 3
    total["lo"] = [min(info["magnitude_sum"]["lo"])] * 3
    total["hi"] = [max(info["magnitude_sum"]["hi"])] * 3
    rows = []
    for name in sorted(info):
        rows += points(name, info[name], rng, seen)
    rows += langley(rng)
    ver = f"numpy {np.__version__}" if upstream else "none"
    head = (f"# generator: tools/sverif/fresh_points.py {ns.date} "
            f"mpmath {mp.__version__} upstream {ver}")
    cols = ["function", "variant"] + [f"a{i}" for i in range(1, 9)]
    lines = [head, "\t".join([*cols, "types", "o", "scale", "k", "x"])]
    for name, part, a, types, o, scale in rows:
        x = "-"
        if upstream:
            v = fm.x_value(name, a)
            x = repr(v[part]) if isinstance(v, dict) else ("-" if v is None else repr(v))
        cells = [name, part] + [repr(v) for v in a] + ["-"] * (8 - len(a))
        cells += [types, mp.nstr(o, 17), mp.nstr(scale, 6), info.get(name, {"k": "64"})["k"], x]
        lines.append("\t".join(cells))
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    with mp.workprec(200):
        main()
