"""Generate magnitude extension fixtures from independent mpmath and numpy routes.

Run with the oracle Python: python -I tools/oracle/gen_magsum.py --date YYYY-MM-DD.
No code under test is called. Existing fixtures and their manifest are untouched.
"""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
import sys
from importlib.metadata import version

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fm = importlib.import_module("formulas")
mp = fm.mp
ROOT = HERE.parent.parent
NAMES = ("magnitude_total", "surface_brightness", "apparent_magnitude", "magnitude_error_from_snr")


def oracle(name: str, args: list) -> mp.mpf:
    """Route O: defining flux sum, area, distance, and first-order error relations."""
    g = mp.mpf(5) / 2
    if name == "magnitude_total":
        flux = mp.fsum(fm.o_flux_ratio_from_magnitude(a) for a in args)
        return fm.o_magnitude_from_flux_ratio(flux)
    if name == "surface_brightness":
        return args[0] - fm.o_magnitude_per_pixel(mp.mpf(0), args[1])
    if name == "apparent_magnitude":
        return args[0] + fm.o_distance_modulus(args[1])
    return g / mp.log(10) / args[0]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    groups = [
        [[12], [12, 12], [12] * 4, [-5, 0, 1, 4, 8, 12, 20, 30], [-300, -290], [0, 40]],
        [[0, 1], [21, 4], [-5, 0.01], [10, 100], [0, 1e-20], [25, 1e20]],
        [[0, 10], [5, 1], [-10, 1000], [12, 0.001], [0, 1e-20], [-5, 1e20]],
        [[1], [2], [10], [100], [1e-20], [1e20]],
    ]
    rows = [(name, a) for name, group in zip(NAMES, groups, strict=True) for a in group]
    rows += [(NAMES[0], []), (NAMES[0], [0, math.nan])]
    for bad in (math.nan, math.inf, -math.inf):
        rows.extend((name, [bad, 0]) for name in NAMES[:3])
    for bad in (0, -1, math.nan, math.inf, -math.inf):
        rows.extend(((NAMES[1], [12, bad]), (NAMES[2], [12, bad]), (NAMES[3], [bad])))
    dest = ROOT / "tests" / "data"
    dest.mkdir(exist_ok=True)
    with mp.workdps(60):
        for dtype, suffix, bits in ((np.float64, "", 52), (np.float32, "_f32", 23)):
            header = [
                ("# generator: tools/oracle/gen_magsum.py 1.0; "
                 f"python {platform.python_version()}, "
                 f"mpmath {mp.__version__}, numpy {np.__version__}, scipy {version("scipy")}; "
                 f"date {date}"),
                (f"# type: f{32 if bits == 23 else 64}; eps = 2^-{bits}; "
                 "route O at 60 digits; inputs rounded to the type "
                 "(exact float64 round-trip text)"),
                ("# route O: |y - o| <= k * eps * scale; scale = |o| + sum_i |a_i do/da_i| "
                 "(central differences of route O, relative step 1e-25); "
                 "scale 0 requires o exactly"),
                ("# route X: |y - x| <= k * eps * scale + |x - o|; "
                 "x farther than 1e-6 scale from o is dropped"),
                ("# error: InvalidInput:<name> (first invalid argument) or NoValue; "
                 "magnitude_total uses all present a1..a8 as its slice"),
                "\t".join(["function", "variant"] + [f"a{i}" for i in range(1, 9)]
                          + ["error", "o", "scale", "k", "x"]),
            ]
            content = header.copy()
            for name, raw in rows:
                args = [float(dtype(a)) for a in raw]
                error = "-"
                if name == NAMES[0]:
                    if not args or not all(math.isfinite(a) for a in args):
                        error = "InvalidInput:magnitudes"
                else:
                    labels = {
                        NAMES[1]: ["magnitude", "pixel_area"],
                        NAMES[2]: ["absolute", "distance_pc"],
                        NAMES[3]: ["snr"],
                    }[name]
                    for label, a in zip(labels, args, strict=True):
                        positive = label in {"pixel_area", "distance_pc", "snr"}
                        if not math.isfinite(a) or (positive and a <= 0):
                            error = f"InvalidInput:{label}"
                            break
                tail = ["-"] * 4
                if error == "-":
                    a = [mp.mpf(v) for v in args]
                    o = oracle(name, a)
                    scale = abs(o)
                    h = mp.mpf("1e-25")
                    for i, v in enumerate(a):
                        if v:
                            plus, minus = a.copy(), a.copy()
                            plus[i], minus[i] = v * (1 + h), v * (1 - h)
                            scale += abs((oracle(name, plus) - oracle(name, minus)) / (2 * h))
                    x_args = np.asarray(args, dtype=np.float64)
                    with np.errstate(over="ignore", divide="ignore", invalid="ignore"):
                        if name == NAMES[0]:
                            x = float(-2.5 * np.log10(np.sum(np.power(10.0, -0.4 * x_args))))
                        elif name == NAMES[1]:
                            x = float(x_args[0] + 2.5 * np.log10(x_args[1]))
                        elif name == NAMES[2]:
                            x = float(x_args[0] + 5 * np.log10(x_args[1]) - 5)
                        else:
                            x = float(2.5 * np.log10(np.e) / x_args[0])
                    keep_x = math.isfinite(x) and abs(mp.mpf(x) - o) <= mp.mpf("1e-6") * scale
                    tail = [repr(float(o)), repr(float(scale)), "32", repr(x) if keep_x else "-"]
                fields = [name, "-"] + [repr(a) for a in args] + ["-"] * (8 - len(args))
                content.append("\t".join([*fields, error, *tail]))
            (dest / f"magsum{suffix}.tsv").write_text("\n".join(content) + "\n", encoding="utf-8")
