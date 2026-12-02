"""Generate shell refraction references: oracle Python -I script --date YYYY-MM-DD."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
import sys
from functools import partial
from itertools import pairwise

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
gen = importlib.import_module("gen_fixtures")
mp = gen.mp
NAMES = ("refraction_shell_from_apparent", "refraction_shell_from_true")


def forward(z: mp.mpf, n: mp.mpf, r: mp.mpf) -> mp.mpf:
    """Route O: sine rule at the top and Snell's law, at 60 digits."""
    v = mp.sin(z) * r / (r + 1)
    if n * v > 1:
        msg = "no ray"
        raise ValueError(msg)
    return mp.asin(n * v) - mp.asin(v)


def oracle(name: str, z: mp.mpf, n: mp.mpf, r: mp.mpf) -> mp.mpf:
    """Route O inverse: high-precision bisection of the defining angles."""
    if name == NAMES[0]:
        return forward(z, n, r)
    lo, hi = mp.mpf(0), z
    for _ in range(220):
        mid = (lo + hi) / 2
        try:
            value = mid + forward(mid, n, r)
        except ValueError:
            value = mp.inf
        if value <= z:
            lo = mid
        else:
            hi = mid
    return forward(lo, n, r)


def vector_forward(z: float, n: float, r: float) -> float:
    """Route X: sphere hit, normal and tangential vector Snell, outgoing zenith."""
    ray = np.array([np.sin(z), np.cos(z)], dtype=np.float64)
    distance = (2 * r + 1) / (np.sqrt((r * ray[1]) ** 2 + 2 * r + 1) + r * ray[1])
    normal = (np.array([0.0, r]) + distance * ray) / (r + 1)
    tangent = ray - np.dot(ray, normal) * normal
    sine_squared = n * n * np.dot(tangent, tangent)
    if sine_squared > 1:
        msg = "no ray"
        raise ValueError(msg)
    outgoing = n * tangent + np.sqrt(1 - sine_squared) * normal
    return float(np.arctan2(outgoing[0], outgoing[1]) - z)


def vector_value(name: str, z: float, n: float, r: float) -> float:
    """Invert the independent vector ray trace for route X inverse rows."""
    if name == NAMES[0]:
        return vector_forward(z, n, r)
    lo, hi = 0.0, z
    for _ in range(80):
        mid = (lo + hi) / 2
        try:
            value = mid + vector_forward(mid, n, r)
        except ValueError:
            value = math.inf
        if value <= z:
            lo = mid
        else:
            hi = mid
    return vector_forward(lo, n, r)


def mirror(name: str, args: list[float], dtype: type) -> float:
    """Typed arithmetic mirror fixes k independently before Rust fixture replay."""
    z, n, r = (dtype(a) for a in args)
    one, half = dtype(1), dtype(0.5)

    def apparent(angle: float) -> float:
        sine = dtype(np.sin(angle))
        ratio = dtype(r / dtype(r + one))
        v = dtype(sine * ratio)
        u = dtype(dtype(n * ratio) * sine)
        if u > one:
            return math.inf
        numerator = dtype(dtype(dtype(dtype(n - one) * ratio) * sine)
                          * dtype(one + dtype(one / n)))
        denominator = dtype(np.sqrt(dtype((one - v) * (one + v)))
                            + dtype(np.sqrt(dtype((one - u) * (one + u))) / n))
        return dtype(np.arcsin(min(one, dtype(numerator / denominator))))

    if name == NAMES[0]:
        return float(apparent(z))
    lo, hi = dtype(0), z
    for _ in range(200):
        mid = dtype(lo + dtype(dtype(hi - lo) * half))
        if mid <= lo or mid >= hi:
            break
        if dtype(mid + apparent(mid)) <= z:
            lo = mid
        else:
            hi = mid
    return float(dtype(z - lo))


def cases(dtype: type) -> list:
    """Grid across refractivity, curvature, zenith and the no-ray edge; error inputs."""
    rows = []
    for raw_n in (1.0003, 1.01, 1.3):
        n = float(dtype(raw_n))
        for r in (10.0, 800.0, 1e6):
            edge = math.asin(min(1.0, (1 - 1e-6) * (r + 1) / (n * r)))
            rows.extend((NAMES[0], [z, n, r]) for z in (0.0, 0.5 * edge, edge - 1e-6))
            rows.extend((NAMES[1], [z, n, r]) for z in (0.0, 0.5, math.pi / 2))
            grid = [mp.mpf(edge - 1e-6) * i / 32 for i in range(33)]
            outgoing = [z + forward(z, mp.mpf(n), mp.mpf(r)) for z in grid]
            if not all(a < b for a, b in pairwise(outgoing)):
                msg = "nonmonotone true zenith grid"
                raise ValueError(msg)
    for name in NAMES:
        for position, bads in enumerate(((-1.0, 2.0, math.nan, math.inf),
                                         (0.9, math.nan, math.inf),
                                         (0.0, -1.0, math.nan, math.inf, 1e38))):
            for bad in bads:
                args = [0.5, 1.0003, 800.0]
                args[position] = bad
                rows.append((name, args))
        rows.extend((name, a) for a in ([0.5, 1.0, 800.0], [1e-8, 1.0003, 800.0]))
    rows.append((NAMES[0], [1.5, 1.3, 800.0]))
    return rows


def generate(dtype: type, date: str) -> str:
    """Round inputs, classify errors, compute condition scales and check the mirror."""
    typ = gen.Typ(dtype)
    bits = 23 if typ.f32 else 52
    content = [
        ("# generator: tools/oracle/gen_shellrefraction.py 1.0; "
         f"python {platform.python_version()}, mpmath {mp.__version__}, "
         f"numpy {np.__version__}, scipy {gen.scipy.__version__}; date {date}"),
        f"# type: f{32 if typ.f32 else 64}; eps = 2^-{bits}; route O at 60 digits",
        "# inputs rounded to type, exact float64 round-trip text; O: Snell and sine rule",
        "# |y - o| <= k eps scale; scale = |o| + sum |a_i do/da_i|; central step 1e-25",
        "# scale 0 requires exact zero; k = 32 verified by typed mirror",
        "# X: numpy float64 vector sphere hit and Snell; drop if |x - o| > 1e-9 scale",
        "# |y - x| <= k eps scale + |x - o|; errors name first invalid argument",
        "\t".join(gen.COLUMNS),
    ]
    for name, raw in cases(dtype):
        args = [float(dtype(a)) for a in raw]
        error = "-"
        labels = ("apparent_zenith" if name == NAMES[0] else "true_zenith", "index", "radius_ratio")
        for label, rule, a in zip(labels, ("zen", "index", "ratio"), args, strict=True):
            if not typ.ok(rule, a):
                error = f"InvalidInput:{label}"
                break
        tail = ["-"] * 4
        if error == "-":
            a = [mp.mpf(v) for v in args]
            try:
                o = oracle(name, *a)
            except ValueError:
                error = "NoValue"
            else:
                fn = gen.Fn(name, [], ["-"], partial(oracle, name), None, 32, [], [])
                scale = gen.Gen(typ).scales(fn, a, {"-": o})["-"]
                if abs(mp.mpf(mirror(name, args, dtype)) - o) > 32 * mp.mpf(2) ** -bits * scale:
                    msg = f"typed mirror exceeds fixed bound: {name} {args}"
                    raise ValueError(msg)
                x = vector_value(name, *args)
                keep = math.isfinite(x) and abs(mp.mpf(x) - o) <= mp.mpf("1e-9") * scale
                tail = [repr(float(o)), repr(float(scale)), "32", repr(x) if keep else "-"]
        fields = [name, "-"] + [repr(a) for a in args] + ["-"] * 5
        content.append("\t".join([*fields, error, *tail]))
    return "\n".join(content) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    dest = HERE.parent.parent / "tests" / "data"
    with mp.workdps(60):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            path = dest / f"shellrefraction{suffix}.tsv"
            path.write_text(generate(dtype, date), encoding="utf-8")
