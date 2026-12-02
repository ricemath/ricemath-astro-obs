"""Generate horizon rates: oracle Python -I gen_horizonrate.py --date YYYY-MM-DD."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
import sys
from functools import partial

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fm = importlib.import_module("formulas")
gen = importlib.import_module("gen_fixtures")
mp = fm.mp
NAMES = ("zenith_distance_rate", "parallactic_angle_rate")
LABELS = ("hour_angle", "declination", "latitude")


def oracle(name: str, h: mp.mpf, dec: mp.mpf, lat: mp.mpf) -> mp.mpf:
    """Route O: chain rule applied to the haversine and atan2 forms."""
    sine, cosine = mp.sin(h / 2), mp.cos(h / 2)
    if name == NAMES[0]:
        hav = mp.sin((lat - dec) / 2) ** 2 + mp.cos(lat) * mp.cos(dec) * sine**2
        return mp.cos(lat) * mp.cos(dec) * sine * cosine / mp.sqrt(hav * (1 - hav))
    y = mp.sin(h) * mp.cos(lat)
    factor = 2 * mp.cos(lat) * mp.sin(dec)
    x = mp.sin(lat - dec) + factor * sine**2
    dy, dx = mp.cos(h) * mp.cos(lat), factor * sine * cosine
    return (x * dy - y * dx) / (x * x + y * y)


def mirror(name: str, args: list[float], dtype: type) -> float:
    """Typed method mirror, used only to select k and classify arithmetic NoValue."""
    h, dec, lat = (dtype(a) for a in args)
    half, one, two = dtype(0.5), dtype(1), dtype(2)
    with np.errstate(all="ignore"):
        sine, cosine = np.sin(h * half), np.cos(h * half)
        if name == NAMES[0]:
            product = np.cos(lat) * np.cos(dec)
            hav = np.minimum(np.sin((lat - dec) * half) ** 2 + product * sine * sine, one)
            result = product * sine * cosine / np.sqrt(hav * (one - hav))
        else:
            factor = two * np.cos(lat) * np.sin(dec)
            y = np.sin(h) * np.cos(lat)
            x = np.sin(lat - dec) + factor * sine * sine
            result = (x * np.cos(h) * np.cos(lat) - y * factor * sine * cosine) / (x * x + y * y)
    return float(result)


def cases() -> list[list[float]]:
    """Ordinary, meridian, near-zenith and near-pole inputs, in radians."""
    rows = [[h, math.radians(dec), math.radians(lat)]
            for lat, dec in ((-60, -20), (-30, 40), (0, 20), (30, -40), (60, 20), (80, 60))
            for h in (1e-6, 0.3, 1.4, math.pi)]
    rows += [[0, 0.2, 0.7], [1e-6, 0.7, 0.7], [0.01, 0.700001, 0.7],
             [0.4, math.pi / 2 - 1e-6, 0.7], [0.4, 0.7, math.pi / 2 - 1e-6]]
    rows += [[0, 0.7, 0.7], [0, 0, 0], [1e-30, 0, 0]]
    for index in range(3):
        for bad in (math.nan, math.inf, -math.inf, -2.0, 2.0):
            if index == 0 and math.isfinite(bad):
                continue
            row = [0.3, 0.2, 0.7]
            row[index] = bad
            rows.append(row)
    rows.append([math.nan, math.inf, math.nan])
    return rows


def build(dtype: type, date: str) -> str:
    """Build a complete type-rounded fixture with condition-scaled O and X values."""
    typ = gen.Typ(dtype)
    bits = 23 if typ.f32 else 52
    content = [
        ("# generator: tools/oracle/gen_horizonrate.py 1.0; "
         f"python {platform.python_version()}, mpmath {mp.__version__}, "
         f"numpy {np.__version__}, scipy {gen.scipy.__version__}; date {date}"),
        f"# type: f{32 if typ.f32 else 64}; eps = 2^-{bits}; precision: 60 decimal digits",
        "# Inputs rounded to the type; exact float64 round-trip text. Rates per radian of h.",
        ("# O bound: |y-o| <= k eps scale; scale = |o| + sum_i |a_i do/da_i| "
         "(central differences, relative step 1e-25); scale 0 requires exact zero."),
        ("# k: next power of two above 8 times max(1, typed mirror error/(eps scale)), "
         "shared by all value rows of each type."),
        ("# X: mpmath.diff of formulas.py angle oracle in h; drop if |O-X| > 1e-30 scale; "
         "|y-x| <= k eps scale + |x-o|. Both routes use 60 digits."),
        "# error: first InvalidInput:<name>, or NoValue for singular or nonfinite arithmetic.",
        "\t".join(gen.COLUMNS),
    ]
    records = []
    worst = mp.mpf(1)
    for name in NAMES:
        for raw in cases():
            args = [typ.r(a) for a in raw]
            error = next((f"InvalidInput:{label}" for label, a in zip(LABELS, args, strict=True)
                          if not typ.ok("finite" if label == "hour_angle" else "lat", a)), "-")
            tail = ["-"] * 4
            if error == "-":
                y = mirror(name, args, dtype)
                if not math.isfinite(y):
                    error = "NoValue"
                else:
                    a = [mp.mpf(v) for v in args]
                    o = oracle(name, *a)
                    fn = gen.Fn(name, [], ["-"], partial(oracle, name), None, 0, [], [])
                    scale = gen.Gen(typ).scales(fn, a, {"-": o})["-"]
                    angle = fm.o_zenith_distance if name == NAMES[0] else fm.o_parallactic_angle
                    x = mp.diff(partial(angle, dec=a[1], lat=a[2]), a[0])
                    keep = abs(o - x) <= mp.mpf("1e-30") * scale
                    if scale:
                        worst = max(worst, abs(mp.mpf(y) - o) / (mp.mpf(2) ** -bits * scale))
                    tail = [repr(float(o)), repr(float(scale)), "K",
                            repr(float(x)) if keep else "-"]
            fields = [name, "-"] + [repr(a) for a in args] + ["-"] * 5
            records.append([*fields, error, *tail])
    k = 2 ** math.ceil(math.log2(float(8 * worst)))
    content.extend("\t".join(str(k) if f == "K" else f for f in fields) for fields in records)
    return "\n".join(content) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    dest = HERE.parent.parent / "tests" / "data"
    with mp.workdps(60):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            (dest / f"horizonrate{suffix}.tsv").write_text(build(dtype, date), encoding="utf-8")
