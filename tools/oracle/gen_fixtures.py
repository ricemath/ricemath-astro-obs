"""Writes the fixtures of ricemath-astro-obs and their MANIFEST.

Run from the repository root (about 1 to 3 minutes):

    nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, or when a row cannot be computed.

Each row holds one scalar result: `variant` is `-` for a scalar result or the field name of a
struct result, `a1` .. `a8` the arguments in the order of the signature (for `langley_fit` the
airmass values, then the magnitudes), `error` the expected error (`-`, `NoValue` or
`InvalidInput:<name>`), `o` the route O value, `scale` the condition scale
`|o| + sum_i |a_i d o / d a_i|` (the change of `o` under a relative rounding of each argument),
`k` the tolerance factor, and `x` the route X value (`-` when there is none). A result `y` passes
route O when `|y - o| <= k eps scale` (`eps` of the type of the file).
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import platform
import sys
from dataclasses import dataclass
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
import scipy

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fm = importlib.import_module("formulas")

if TYPE_CHECKING:
    from collections.abc import Callable

VERSION = "1.0"
DPS = 60
FLOAT64_MAX = mp.mpf(np.finfo(np.float64).max)
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
COLUMNS = ["function", "variant", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8"]
COLUMNS += ["error", "o", "scale", "k", "x"]
DELTA = mp.mpf(10) ** -25
PI = math.pi
HALF_PI = math.pi / 2
NAN = float("nan")
INF = float("inf")

BAD = {
    "finite": [NAN, INF, -INF],
    "gt0": [0.0, -1.0, NAN, INF],
    "ge0": [-1.0, NAN, INF],
    "zen_open": [-0.1, HALF_PI, 2.0, NAN, INF],
    "zen": [-0.1, 1.58, NAN],
    "zen_pi": [-0.1, 3.2, NAN],
    "zen80": [-0.1, 1.4, NAN],
    "zen85": [-0.1, 1.49, NAN],
    "ang_pi": [-0.1, PI, NAN],
    "sym": [-HALF_PI, HALF_PI, NAN],
    "lat": [-1.6, 1.6, NAN],
    "ratio": [0.0, -1.0, NAN, INF],
    "index": [0.99, NAN, INF],
}


class Typ:
    """A float type of a fixture file, with the constants of the type."""

    def __init__(self, dtype: type) -> None:
        """Set the limits of the type."""
        self.dtype = dtype
        self.max = float(np.finfo(dtype).max)
        self.tiny = float(np.finfo(dtype).tiny)
        self.f32 = dtype is np.float32
        self.half_pi = self.r(HALF_PI)
        self.pi = self.r(PI)

    def r(self, v: float) -> float:
        """Return the input rounded to the type, as an exact float64."""
        with np.errstate(over="ignore"):
            return float(self.dtype(v))

    def ok(self, rule: str, v: float) -> bool:
        """Whether v passes the input rule (the constants rounded to the type)."""
        if not math.isfinite(v):
            return False
        return {
            "finite": True,
            "gt0": v > 0,
            "ge0": v >= 0,
            "zen_open": 0 <= v < self.half_pi,
            "zen": 0 <= v <= self.half_pi,
            "zen_pi": 0 <= v <= self.pi,
            "zen80": 0 <= v <= self.r(math.radians(80)),
            "zen85": 0 <= v <= self.r(math.radians(85)),
            "ang_pi": 0 <= v < self.pi,
            "sym": abs(v) < self.half_pi,
            "lat": abs(v) <= self.half_pi,
            "ratio": 0 < v <= self.max / 4,
            "index": v >= 1,
        }[rule]


@dataclass
class Fn:
    """One public function: its arguments, routes and cases."""

    name: str
    args: list[tuple[str, str]]  # (error name, rule)
    fields: list[str]
    o: Callable[..., object]
    s: Callable[..., object] | None
    k: int
    cases: list[list[float]]
    defaults: list[float]
    s_tol: float = 1e-30
    leave_out: Callable[[list[float]], bool] | None = None


def as_dict(fields: list[str], out: object) -> dict:
    """Return a scalar result as {field: value}."""
    return out if isinstance(out, dict) else {fields[0]: out}


def text(v: float | None) -> str:
    """Shortest round-trip text of a float64, or `-`."""
    return "-" if v is None else repr(float(v))


class Gen:
    """Rows of one fixture file."""

    def __init__(self, typ: Typ) -> None:
        """Start an empty file."""
        self.typ = typ
        self.rows: list[list[str]] = []
        self.s_rows = 0
        self.s_worst = mp.mpf(0)
        self.x_dropped = 0
        self.left_out = 0
        self.counts: dict[str, list[int]] = {}

    def row(self, fn: Fn, variant: str, a: list[float], error: str, rest: tuple = ()) -> None:
        """Add one row; rest is (o, scale, k, x) for a value row."""
        o, scale, k, x = rest or (None, None, None, None)
        cols = [text(v) for v in a] + ["-"] * (8 - len(a))
        self.rows.append(
            [
                fn.name,
                variant,
                *cols,
                error,
                "-" if o is None else text(o),
                "-" if scale is None else text(scale),
                "-" if k is None else str(k),
                text(x),
            ],
        )
        c = self.counts.setdefault(fn.name, [0, 0])
        c[0] += 1
        c[1] += error != "-"

    def first_bad(self, fn: Fn, a: list[float]) -> str | None:
        """Return the error name of the first argument that fails its rule."""
        if fn.name == "langley_fit":
            h = len(a) // 2
            for i, v in enumerate(a):
                if not math.isfinite(v):
                    return "airmass" if i < h else "magnitude"
            return "airmass" if h < 2 else None
        for (ename, rule), v in zip(fn.args, a, strict=True):
            if not self.typ.ok(rule, v):
                return ename
        return None

    def case(self, fn: Fn, raw: list[float]) -> None:
        """All rows of one case: the input error, NoValue, or one row per field."""
        a = [self.typ.r(v) for v in raw]
        bad = self.first_bad(fn, a)
        if bad is not None:
            self.row(fn, fn.fields[0], a, f"InvalidInput:{bad}")
            return
        if fn.leave_out is not None and fn.leave_out(a):
            self.left_out += 1
            return
        mpa = [mp.mpf(v) for v in a]
        try:
            o = as_dict(fn.fields, fn.o(*mpa))
        except fm.NoValueError:
            self.row(fn, fn.fields[0], a, "NoValue")
            return
        if self.outside_range(fn, a, o):
            return
        scale = self.scales(fn, mpa, o)
        if any(s > FLOAT64_MAX for s in scale.values()):
            self.left_out += 1
            return
        if not self.typ.f32:
            self.s_check(fn, mpa, o, scale)
        self.emit_rows(fn, a, o, scale)

    def outside_range(self, fn: Fn, a: list[float], o: dict) -> bool:
        """Return True when the case is left out or is NoValue (its row is written here)."""
        if any(isinstance(v, mp.mpc) for v in o.values()):
            # outside the real domain (a value of the type just above pi/2): left out
            self.left_out += 1
            return True
        if any(abs(v) > self.typ.max for v in o.values()):
            self.row(fn, fn.fields[0], a, "NoValue")
            return True
        if any(0 < abs(v) < self.typ.tiny for v in o.values()):
            self.left_out += 1
            return True
        return False

    def emit_rows(self, fn: Fn, a: list[float], o: dict, scale: dict) -> None:
        """One row per field of a case with a finite result."""
        x = self.x_values(fn, a)
        for f in fn.fields:
            xv = x.get(f) if x else None
            if xv is not None and not (abs(mp.mpf(xv) - o[f]) <= 1e-6 * scale[f]):
                self.x_dropped += 1
                xv = None
            self.row(fn, f, a, "-", (o[f], scale[f], fn.k, xv))

    def scales(self, fn: Fn, mpa: list, o: dict) -> dict:
        """|o| + sum_i |a_i d o / d a_i| by central differences of route O."""
        s = {f: abs(v) for f, v in o.items()}
        for i, ai in enumerate(mpa):
            if ai == 0:
                continue
            outs = []
            for sign in (1, -1):
                b = list(mpa)
                b[i] = ai * (1 + sign * DELTA)
                try:
                    outs.append(as_dict(fn.fields, fn.o(*b)))
                except (fm.NoValueError, ValueError, ZeroDivisionError):
                    outs.append(None)
            lo, hi = outs[1], outs[0]
            width = 2 * DELTA
            if lo is None or hi is None:
                lo, hi, width = (o, hi, DELTA) if lo is None else (lo, o, DELTA)
            if lo is None or hi is None:
                continue
            for f in o:
                s[f] += abs(hi[f] - lo[f]) / width
        return s

    def s_check(self, fn: Fn, mpa: list, o: dict, scale: dict) -> None:
        """Route S must agree with route O."""
        if fn.s is None:
            return
        with mp.workdps(DPS + 10):
            try:
                s = fn.s(*mpa)
            except fm.NoValueError:
                return
        s = as_dict(fn.fields, s)
        for f in fn.fields:
            d = abs(o[f] - s[f]) / max(scale[f], mp.mpf(10) ** -300)
            if d > fn.s_tol:
                where = f"{fn.name} {f} {[float(v) for v in mpa]}"
                msg = f"{where}: routes O and S differ: {o[f]} {s[f]}"
                raise SystemExit(msg)
            self.s_worst = max(self.s_worst, d)
        self.s_rows += 1

    @staticmethod
    def x_values(fn: Fn, a: list[float]) -> dict | None:
        """Route X values (float64), or None."""
        try:
            x = fm.x_value(fn.name, a)
        except (ValueError, ZeroDivisionError, OverflowError, RuntimeError, np.linalg.LinAlgError):
            return None
        if x is None:
            return None
        out = as_dict(fn.fields, x)
        return {f: v for f, v in out.items() if v is not None and math.isfinite(v)}

    def errors(self, fn: Fn) -> None:
        """Add the input error rows: each bad value of each argument, others at the defaults."""
        for i, (_, rule) in enumerate(fn.args):
            for bad in BAD[rule]:
                a = list(fn.defaults)
                a[i] = bad
                self.case(fn, a)


# ---------------------------------------------------------------- functions and cases

ZEN = [0.0, 1e-8, 1e-4, 0.1, 0.5, 1.0, 1.2, 1.4, 1.5, 1.55, 1.565, 1.5707]
ZEN += [HALF_PI - 1e-6, HALF_PI - 1e-9]
RATIO = [1e-3, 1.0, 10.0, 100.0, 758.0, 1000.0, 1e4, 1e6, 1e30, 1e38]
INDEX = [1.0, 1.0 + 1e-8, 1.000293, 1.0003, 1.01, 1.33, 1.5]
MAG = [-1.5, 0.0, 10.3, 25.0]
KEXT = [0.0, 0.15, 0.3, 1.2]
AIRMASS = [1.0, 1.5, 3.0, 38.0]
DIAM = [25.4, 50.0, 100.0, 200.0, 1000.0]
WAVE = [300.0, 500.0, 800.0, 2200.0]
R0 = [0.05, 0.1, 0.2]
SEEING = [1e-6, 1e-5, 4.8e-6]
WAVE_REF = [550.0, 1000.0]
TAU = [-1.0, 0.0, 1e-8, 0.1, 1.0, 1e3, 1e30]
HOUR = [0.0, 1e-9, 0.3, -1.2, 3.1, 7.0, -40.0]
DEC = [-1.2, -0.3, 0.0, 0.5, 0.6981, 1.57]
LAT = [0.6981, -0.5, 0.0, 1.5707]
LANGLEY = [
    [1.0, 1.5, 2.0, 2.5, 10.15, 10.225, 10.3, 10.375],
    [1.02, 1.31, 1.87, 2.6, 12.31, 12.36, 12.52, 12.7],
    [1.0, 2.0, 5.0, 5.2],
    [1.1, 1.1000001, 3.0, 8.0, 8.0000001, 8.5],
    [1.0, 1.0000001, 1.0000002, 7.0, 7.0000001, 7.0000002],
    [1.2, 1.8, 2.4, 3.3, -0.5, -0.41, -0.32, -0.195],
    [1.5, 1.5, 1.5, 9.0, 9.1, 9.2],
    [1.0, 5.0],
    [1.0, NAN, 2.0, 5.0],
    [1.0, 2.0, 5.0, INF],
]


def near_one(u: float, margin: float = 1e-6) -> bool:
    """Whether u is within margin of 1 (a NoValue edge that rounding could cross)."""
    return abs(u - 1) < margin


def apparent_edge(a: list[float]) -> bool:
    """refraction_from_apparent: n sin z near 1."""
    return near_one(a[1] * math.sin(a[0]))


def airy_edge(a: list[float]) -> bool:
    """diffraction_limit: the sine of the angle near 1."""
    return near_one(1.2196698912665045 * a[0] / a[1])


def parallactic_edge(a: list[float]) -> bool:
    """parallactic_angle: no direction (zenith or pole) or a result near the wrap at +-pi."""
    h, dec, lat = (mp.mpf(v) for v in a)
    y = mp.sin(h) * mp.cos(lat)
    x = mp.sin(lat) * mp.cos(dec) - mp.cos(lat) * mp.sin(dec) * mp.cos(h)
    if abs(x) < mp.mpf(10) ** -12 and abs(y) < mp.mpf(10) ** -12:
        return True
    return abs(abs(mp.atan2(y, x)) - mp.pi) < mp.mpf(10) ** -6


def hour_edge(a: list[float]) -> bool:
    """hour_angle_at_zenith_distance: cos h near +-1, or the object at a pole of the sphere."""
    z, dec, lat = (mp.mpf(v) for v in a)
    den = mp.cos(lat) * mp.cos(dec)
    if abs(den) < mp.mpf(10) ** -6:
        return True
    c = (mp.cos(z) - mp.sin(lat) * mp.sin(dec)) / den
    return abs(abs(c) - 1) < mp.mpf(10) ** -6


def grid(*axes: list[float]) -> list[list[float]]:
    """Return the outer product of the axes."""
    out: list[list[float]] = [[]]
    for ax in axes:
        out = [[*c, v] for c in out for v in ax]
    return out


def scalar(name: str, args: list, k: int, cases: list, defaults: list, **kw: object) -> Fn:
    """Return a function with one result and the routes O and S of formulas.py."""
    return Fn(
        name,
        args,
        ["-"],
        getattr(fm, f"o_{name}"),
        getattr(fm, f"s_{name}"),
        k,
        cases,
        defaults,
        **kw,
    )


def build_seed_and_optics() -> list[Fn]:
    """Return the airmass, refraction, plate-scale and diffraction functions."""
    zen = ("zenith", "zen")
    ratio = ("radius_ratio", "ratio")
    exp_cases = grid([0.0, 0.1, 0.5, 1.0, 1.3, 1.5, 1.55, 1.5707, HALF_PI], [1.0, 10.0, 758.0])
    exp_cases += grid([0.3, 1.2, 1.5707, HALF_PI], [0.01, 1e4, 1e6])
    app = ("apparent_zenith", "zen")
    tru = ("true_zenith", "zen")
    zr = [0.0, 1e-6, 0.1, 0.5, 1.0, 1.3, 1.5, 1.55, 1.5707, HALF_PI]
    focal = ("focal_length", "gt0")
    return [
        scalar(
            "airmass_plane_parallel",
            [("zenith", "zen_open")],
            32,
            [[z] for z in ZEN],
            [1.0],
        ),
        *[
            scalar(
                name,
                [("zenith", rule)],
                32,
                [
                    [z]
                    for z in [*ZEN, *([math.radians(lim)] if lim else [])]
                    if z <= math.radians(lim or 90)
                ],
                [1.0],
            )
            for name, rule, lim in [
                ("airmass_young_irvine", "zen80", 80),
                ("airmass_hardie", "zen85", 85),
                ("airmass_rozenberg", "zen", 0),
                ("airmass_kasten_young", "zen", 0),
                ("airmass_young", "zen", 0),
                ("airmass_pickering", "zen", 0),
            ]
        ],
        scalar(
            "airmass_spherical",
            [zen, ratio],
            32,
            grid([*ZEN, HALF_PI], RATIO),
            [1.0, 758.0],
            s_tol=1e-40,
        ),
        scalar("airmass_exponential", [zen, ratio], 128, exp_cases, [1.0, 758.0], s_tol=1e-40),
        scalar(
            "refraction_from_apparent",
            [app, ("index", "index")],
            32,
            grid(zr, INDEX),
            [1.0, 1.000293],
            leave_out=apparent_edge,
        ),
        scalar(
            "refraction_from_true",
            [tru, ("index", "index")],
            32,
            grid(zr, INDEX),
            [1.0, 1.000293],
        ),
        scalar(
            "differential_refraction",
            [tru, ("index_1", "index"), ("index_2", "index")],
            32,
            grid(zr, [1.000293, 1.0003, 1.33], [1.0, 1.000293, 1.0002931, 1.0003, 1.34]),
            [1.0, 1.000293, 1.0003],
        ),
        scalar(
            "refraction_tan_series",
            [("apparent_zenith", "zen_open"), ("a", "finite"), ("b", "finite")],
            32,
            grid(
                [0.0, 1e-6, 0.1, 0.5, 0.7853981633974483, 1.0, 1.3, 1.5, 1.55],
                [2.83e-4, 1.0, -1.0, 0.0],
                [-3.2e-7, 1.0, 0.5, 0.0],
            ),
            [1.0, 2.83e-4, -3.2e-7],
        ),
        scalar("plate_scale", [focal], 32, [[f] for f in [1e-3, 1.0, 2000.0, 1e5]], [2000.0]),
        scalar(
            "angular_size",
            [("size", "ge0"), focal],
            32,
            grid([0.0, 1e-6, 3.76e-3, 36.0, 2000.0], [0.5, 1.0, 2000.0]),
            [1.0, 2000.0],
        ),
        scalar(
            "size_from_angle",
            [("angle", "ang_pi"), focal],
            32,
            grid([0.0, 1e-9, 1e-5, 0.01, 1.0, 3.0, 3.14], [1.0, 2000.0]),
            [0.01, 2000.0],
        ),
        scalar(
            "focal_plane_angle",
            [("offset", "finite"), focal],
            32,
            grid([-50.0, 0.0, 1e-6, 10.0, 1e5], [1.0, 2000.0]),
            [10.0, 2000.0],
        ),
        scalar(
            "focal_plane_offset",
            [("angle", "sym"), focal],
            32,
            grid([-1.0, 0.0, 1e-9, 0.01, 0.5, 1.5, 1.57], [1.0, 2000.0]),
            [0.01, 2000.0],
        ),
        scalar(
            "diffraction_limit",
            [("wavelength", "gt0"), ("aperture", "gt0")],
            32,
            grid([5.5e-7, 2.2e-6, 0.21], [0.1, 0.25, 8.2, 100.0]),
            [5.5e-7, 8.2],
            leave_out=airy_edge,
        ),
    ]


def build_photometry() -> list[Fn]:
    """Return the extinction, magnitude and flux-density functions."""
    mag = ("magnitude", "finite")
    coef = ("coefficient", "finite")
    am = ("airmass", "ge0")
    fns = [
        scalar(
            "observed_magnitude",
            [mag, coef, am],
            32,
            grid(MAG, KEXT, AIRMASS),
            [10.0, 0.2, 1.5],
        ),
        scalar(
            "extra_atmospheric_magnitude",
            [mag, coef, am],
            32,
            [*grid(MAG, KEXT, AIRMASS), [0.3, 0.2, 1.5]],
            [10.0, 0.2, 1.5],
        ),
        scalar(
            "transmission",
            [("optical_depth", "ge0"), am],
            32,
            grid([0.0, 1e-6, 0.1, 0.35, 2.0, 50.0, 800.0], [0.0, 1.0, 2.5, 40.0]),
            [0.1, 1.5],
        ),
        scalar(
            "extinction_from_optical_depth",
            [("optical_depth", "finite")],
            32,
            [[t] for t in TAU],
            [0.1],
        ),
        scalar(
            "optical_depth_from_extinction",
            [("coefficient", "finite")],
            32,
            [[t] for t in TAU],
            [0.1],
        ),
        Fn(
            "langley_fit",
            [],
            fm.LINE_FIT,
            fm.o_langley_fit,
            fm.s_langley_fit,
            64,
            LANGLEY,
            [],
        ),
        scalar(
            "magnitude_from_flux_ratio",
            [("ratio", "gt0")],
            32,
            [[r] for r in [1e-30, 1e-6, 0.01, 0.5, 1.0, 1.0 + 1e-12, 2.512, 100.0, 1e30, 1e300]],
            [2.0],
        ),
        scalar(
            "flux_ratio_from_magnitude",
            [("magnitude_difference", "finite")],
            32,
            [[d] for d in [-800.0, -100.0, -10.0, -1.0, -1e-9, 0.0, 1e-12, 0.5, 1.0, 5.0, 25.0]]
            + [[d] for d in [100.0, 500.0, 800.0]],
            [1.0],
        ),
        scalar(
            "magnitude_sum",
            [("magnitude_1", "finite"), ("magnitude_2", "finite")],
            32,
            [
                [0.0, 0.0],
                [5.0, 5.0000001],
                [10.0, 10.75],
                [1.0, 20.0],
                [-1.0, 30.0],
                [0.0, 60.0],
                [25.0, 24.0],
                [-26.7, -12.7],
                [20.0, 20.0],
                [300.0, 301.0],
                [-300.0, -290.0],
            ],
            [10.0, 11.0],
        ),
        scalar(
            "distance_modulus",
            [("distance_pc", "gt0")],
            32,
            [[d] for d in [1e-6, 1.0, 10.0, 10.000001, 100.0, 8.2e3, 7.7e5, 1e9, 1e30]],
            [100.0],
        ),
        scalar(
            "distance_from_modulus",
            [("modulus", "finite")],
            32,
            [[m] for m in [-30.0, -5.0, 0.0, 1e-9, 5.0, 18.5, 30.0, 180.0, 1000.0, 1600.0]],
            [5.0],
        ),
        scalar(
            "absolute_magnitude",
            [mag, ("distance_pc", "gt0")],
            32,
            [[0.03, 7.68], [10.0, 10.0], [15.0, 1e3], [-1.0, 2.64], [25.0, 1e9], [5.0, 1e-3]],
            [10.0, 100.0],
        ),
        scalar(
            "magnitude_per_pixel",
            [("surface_brightness", "finite"), ("pixel_area", "gt0")],
            32,
            [[21.5, 0.04], [18.0, 1.0], [22.0, 2.25], [0.0, 1e-6], [-3.0, 1e6]],
            [21.5, 0.04],
        ),
        scalar(
            "count_rate",
            [mag, ("zero_point", "finite")],
            32,
            [
                *([20.0, 25.0], [10.0, 25.3], [25.0, 25.0], [25.0, 25.0000001], [0.0, 30.0]),
                *([35.0, 24.0], [-80.0, 25.0], [900.0, 25.0]),
            ],
            [20.0, 25.0],
        ),
    ]
    flux = ("flux_density", "gt0")
    lam = ("wavelength", "gt0")
    fns += [
        scalar(
            "ab_magnitude",
            [flux],
            32,
            [[f] for f in [1e-9, 3.6e-6, 1.0, 3630.78, 3631.0, 1e6]],
            [1.0],
        ),
        scalar(
            "flux_density_from_ab",
            [mag],
            32,
            [[m] for m in [-5.0, 0.0, 8.9, 10.0, 20.0, 25.0, 30.0]],
            [20.0],
        ),
        scalar(
            "st_magnitude",
            [flux],
            32,
            [[f] for f in [1e-20, 3.6e-9, 1e-17, 1.0]],
            [1e-17],
        ),
        scalar(
            "flux_density_from_st",
            [mag],
            32,
            [[m] for m in [-21.1, 0.0, 10.0, 20.0, 30.0]],
            [20.0],
        ),
        scalar(
            "flux_nu_from_lambda",
            [("flux_density", "finite"), lam],
            32,
            grid([1e-17, -2e-16, 3.6e-9], [912.0, 5500.0, 2.2e4, 1e8]),
            [1e-17, 5500.0],
        ),
        scalar(
            "flux_lambda_from_nu",
            [("flux_density", "finite"), lam],
            32,
            grid([1e-6, 1.0, 3631.0, -0.5], [912.0, 5500.0, 2.2e4, 1e8]),
            [1.0, 5500.0],
        ),
    ]
    return fns


def build_snr_and_sky() -> list[Fn]:
    """Return the signal-to-noise and the observer's sky functions."""
    noise = [("sky_rate", "ge0"), ("dark_rate", "ge0"), ("read_noise", "ge0"), ("pixels", "gt0")]
    snr_cases = [
        [100.0, 20.0, 0.01, 5.0, 25.0, 60.0],
        [0.0, 20.0, 0.1, 5.0, 25.0, 60.0],
        [1e5, 0.0, 0.0, 0.0, 1.0, 1.0],
        [0.5, 50.0, 0.1, 10.0, 100.0, 3600.0],
        [1e-3, 1e-2, 0.0, 3.0, 9.0, 1e4],
        [1e6, 1e3, 0.0, 2.0, 16.0, 1e-3],
        [0.0, 0.0, 0.0, 0.0, 4.0, 10.0],
        [3.0, 0.0, 0.0, 4.0, 1.0, 2.0],
    ]
    exp_cases = [
        [10.0, 100.0, 20.0, 0.01, 5.0, 25.0],
        [100.0, 1e5, 0.0, 0.0, 0.0, 1.0],
        [5.0, 0.5, 50.0, 0.1, 10.0, 100.0],
        [3.0, 1e-3, 1e-2, 0.0, 3.0, 9.0],
        [1e3, 1e6, 1e3, 0.0, 2.0, 16.0],
        [0.1, 1.0, 1.0, 1.0, 1.0, 1.0],
        [7.0, 2.0, 0.0, 0.0, 50.0, 4.0],
    ]
    lim_cases = [
        [5.0, 300.0, 20.0, 0.01, 5.0, 25.0],
        [10.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        [3.0, 3600.0, 50.0, 0.1, 10.0, 100.0],
        [100.0, 1e-3, 1e3, 0.0, 2.0, 16.0],
        [1e-3, 10.0, 1.0, 0.0, 1.0, 4.0],
    ]
    sky = [("hour_angle", "finite"), ("declination", "lat"), ("latitude", "lat")]
    return [
        scalar(
            "signal_to_noise",
            [("source_rate", "ge0"), *noise, ("exposure", "gt0")],
            32,
            snr_cases,
            snr_cases[0],
        ),
        scalar(
            "exposure_time",
            [("snr", "gt0"), ("source_rate", "gt0"), *noise],
            32,
            exp_cases,
            exp_cases[0],
            s_tol=1e-40,
        ),
        scalar(
            "limiting_source_rate",
            [("snr", "gt0"), ("exposure", "gt0"), *noise],
            32,
            lim_cases,
            lim_cases[0],
            s_tol=1e-40,
        ),
        scalar("zenith_distance", sky, 32, grid(HOUR, DEC, LAT), [0.3, 0.5, 0.6981]),
        scalar(
            "parallactic_angle",
            sky,
            32,
            grid(HOUR, DEC, LAT),
            [0.3, 0.5, 0.6981],
            leave_out=parallactic_edge,
        ),
        scalar(
            "hour_angle_at_zenith_distance",
            [("zenith", "zen_pi"), sky[1], sky[2]],
            64,
            grid([0.0, 1e-9, 0.3, 0.9, 1.2, 1.5, 1.5707964, 2.0, 3.0], DEC, LAT),
            [1.0, 0.5, 0.6981],
            s_tol=1e-40,
            leave_out=hour_edge,
        ),
    ]


def build_seeing() -> list[Fn]:
    """Return the Dawes limit and the two seeing methods (src/seeing.rs)."""
    pos = ("wavelength", "gt0")
    return [
        scalar("dawes_limit", [("aperture", "gt0")], 32, [[d] for d in DIAM], [100.0]),
        scalar("seeing_fwhm_fried", [pos, ("r0", "gt0")], 32, grid(WAVE, R0), [500.0, 0.1]),
        scalar(
            "seeing_fwhm_power",
            [("fwhm_ref", "gt0"), pos, ("reference_wavelength", "gt0")],
            32,
            grid(SEEING, WAVE, WAVE_REF),
            [1e-5, 500.0, 550.0],
        ),
    ]


def build() -> list[Fn]:
    """Every public function with its arguments, routes and cases."""
    return build_seed_and_optics() + build_photometry() + build_snr_and_sky() + build_seeing()


def generate(typ: Typ, fns: list[Fn]) -> Gen:
    """All rows of one type."""
    g = Gen(typ)
    for fn in fns:
        for case in fn.cases:
            g.case(fn, case)
        g.errors(fn)
    return g


def header(typ: Typ, g: Gen, date: str) -> list[str]:
    """Return the header lines of a fixture file."""
    eps = "2^-23" if typ.f32 else "2^-52"
    return [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; "
            f"python {platform.python_version()}, mpmath {mp.__version__}, "
            f"numpy {np.__version__}, scipy {scipy.__version__}; date {date}"
        ),
        (
            f"# type: {'f32' if typ.f32 else 'f64'}; eps = {eps}; route O at {DPS} digits; "
            "inputs rounded to the type (shortest round-trip text)"
        ),
        (
            "# route O: |y - o| <= k * eps * scale; scale = |o| + sum_i |a_i do/da_i| "
            "(central differences of route O, relative step 1e-25); a row with scale 0 "
            "must give o exactly"
        ),
        (
            "# route X: |y - x| <= k * eps * scale + |x - o| where x is given (x farther "
            f"than 1e-6 scale from o is dropped: {g.x_dropped} values dropped)"
        ),
        (
            f"# route S (f64 inputs only): {g.s_rows} cases, largest |o - s| / scale = "
            f"{mp.nstr(g.s_worst, 3)}"
        ),
        (
            "# cases left out (a NoValue edge within 1e-6, an angle within 1e-6 of the wrap at "
            "pi, a result below the smallest normal value of the type, or a scale above the "
            f"largest float64): {g.left_out}"
        ),
        "# error: InvalidInput:<name> (the first argument that fails its rule) or NoValue",
    ]


SEEING_FNS = {"dawes_limit", "seeing_fwhm_fried", "seeing_fwhm_power"}


def main() -> None:
    """Write both fixture files and the MANIFEST."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    mp.mp.dps = DPS
    fns = build()
    FIX.mkdir(parents=True, exist_ok=True)
    manifest = ["# sha256 rows path (written by tools/oracle/gen_fixtures.py)"]
    summary = []
    # Seeing rows go to their own files: the other language replays read only values*.tsv.
    for typ, name, seeing_name in (
        (Typ(np.float64), "values.tsv", "seeing.tsv"),
        (Typ(np.float32), "values_f32.tsv", "seeing_f32.tsv"),
    ):
        g = generate(typ, fns)
        for out, rows in (
            (name, [r for r in g.rows if r[0] not in SEEING_FNS]),
            (seeing_name, [r for r in g.rows if r[0] in SEEING_FNS]),
        ):
            lines = [*header(typ, g, date), "\t".join(COLUMNS)] + ["\t".join(r) for r in rows]
            data = ("\n".join(lines) + "\n").encode()
            (FIX / out).write_bytes(data)
            manifest.append(f"{hashlib.sha256(data).hexdigest()} {len(rows)} tests/fixtures/{out}")
        summary.append((name, g))
    for rel in ("tools/oracle/formulas.py", "tools/oracle/gen_fixtures.py"):
        data = (ROOT / rel).read_bytes()
        manifest.append(f"{hashlib.sha256(data).hexdigest()} 0 {rel}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")
    for name, g in summary:
        print(f"{name}: {len(g.rows)} rows; S cases {g.s_rows}, worst {mp.nstr(g.s_worst, 3)}")
        for fn, (n, e) in g.counts.items():
            print(f"  {fn} {n} {e}")


if __name__ == "__main__":
    main()
