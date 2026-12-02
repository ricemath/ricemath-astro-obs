"""Writes the fixtures of the wavelength extinction laws of ricemath-astro-obs.

Run from the repository root:

    nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_wavelaw.py --date YYYY-MM-DD

Writes tests/data/wavelaw.tsv and tests/data/wavelaw_f32.tsv, with the columns, the header and the
bound rule (k = 32) of tests/fixtures/values.tsv. It reuses the row machinery of gen_fixtures.py.
Route O: mpmath at 60 digits of the defining relations. Route S: another mpmath form. Route X:
numpy float64. Results below the smallest normal value of the type are left out.
"""

from __future__ import annotations

import argparse
import functools
import importlib
import pathlib
import sys

import mpmath as mp  # type: ignore[import-not-found]
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
gf = importlib.import_module("gen_fixtures")
fm = importlib.import_module("formulas")

DATA = HERE.parent.parent / "tests" / "data"
K = 32


def rel(name: str, *a: mp.mpf, split: bool) -> mp.mpf:
    """Route O (split False) or S (split True): the defining relation of one function."""
    if name == "optical_depth_power_law":
        t, lam, ref, al = a
        return t * (mp.power(lam / ref, -al) if split else mp.exp(-(al * mp.log(lam / ref))))
    if name == "angstrom_exponent":
        t1, l1, t2, l2 = a
        if l1 == l2:
            raise fm.no_value()
        if split:
            return (mp.log(t1) - mp.log(t2)) / (mp.log(l2) - mp.log(l1))
        return mp.log(t1 / t2) / mp.log(l2 / l1)
    t, lam, ref, p, pr = a
    return t * mp.power(lam / ref, -4) * p / pr if split else t * (p / pr) * (ref / lam) ** 4


def x_value(name: str, a: list[float]) -> float:
    """Route X: numpy float64 of the textbook forms."""
    v = [np.float64(t) for t in a]
    with np.errstate(all="ignore"):
        if name == "optical_depth_power_law":
            return float(v[0] * (v[1] / v[2]) ** (-v[3]))
        if name == "angstrom_exponent":
            return float(-np.log(v[0] / v[2]) / np.log(v[1] / v[3]))
        return float(v[0] * (v[3] / v[4]) * (v[2] / v[1]) ** 4)


def build() -> list:
    """Return the three functions with their cases."""
    tau = ("tau_ref", "ge0")
    lam = ("wavelength", "gt0")
    ref = ("wavelength_ref", "gt0")
    power = [
        [0.1, 0.55, 0.55, 1.3],
        [0.2, 0.3, 0.55, 1.3],
        [0.2, 2.2, 0.55, 1.3],
        [0.35, 0.4, 2.2, 4.0],
        [1.0, 2.2, 0.3, -0.5],
        [0.15, 0.550001, 0.55, 1.3],
        [0.0, 0.4, 0.55, 1.3],
        [0.3, 0.3, 2.2, 0.0],
        [0.3, 1.0, 0.7, 4.0],
    ]
    ang = [
        [0.4, 0.35, 0.1, 0.55],
        [0.2, 0.5, 0.2, 1.0],
        [0.3, 0.3, 0.12, 2.2],
        [0.1, 2.2, 0.4, 0.3],
        [0.25, 0.55, 0.2499, 0.550001],
        [0.2, 0.55, 0.2, 0.55],
        [1e-3, 0.4, 2.0, 0.9],
        [0.5, 0.45, 0.15, 0.9],
    ]
    ray = [
        [0.1, 0.4, 0.55, 1013.0, 1013.0],
        [0.1, 0.3, 0.55, 800.0, 1013.0],
        [0.1, 2.2, 0.55, 1013.0, 1013.25],
        [0.1, 0.55, 0.55, 500.0, 1000.0],
        [0.12, 0.4, 0.55, 0.0, 1013.0],
        [0.0, 0.4, 0.55, 900.0, 1013.0],
        [0.1, 0.550001, 0.55, 1013.0, 1013.0],
        [0.2, 0.35, 2.2, 1013.0, 700.0],
        [0.05, 1.0, 0.3, 1200.0, 1013.0],
    ]
    return [
        gf.Fn(
            "optical_depth_power_law",
            [tau, lam, ref, ("exponent", "finite")],
            ["-"],
            functools.partial(rel, "optical_depth_power_law", split=False),
            functools.partial(rel, "optical_depth_power_law", split=True),
            K,
            power,
            [0.1, 0.5, 0.55, 1.3],
        ),
        gf.Fn(
            "angstrom_exponent",
            [("tau_1", "gt0"), ("wavelength_1", "gt0"), ("tau_2", "gt0"), ("wavelength_2", "gt0")],
            ["-"],
            functools.partial(rel, "angstrom_exponent", split=False),
            functools.partial(rel, "angstrom_exponent", split=True),
            K,
            ang,
            [0.2, 0.4, 0.1, 0.8],
            s_tol=1e-40,
        ),
        gf.Fn(
            "rayleigh_optical_depth",
            [tau, lam, ref, ("pressure", "ge0"), ("pressure_ref", "gt0")],
            ["-"],
            functools.partial(rel, "rayleigh_optical_depth", split=False),
            functools.partial(rel, "rayleigh_optical_depth", split=True),
            K,
            ray,
            [0.1, 0.4, 0.55, 900.0, 1013.0],
        ),
    ]


def main() -> None:
    """Write both data files."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    fns = build()
    DATA.mkdir(parents=True, exist_ok=True)
    vars(fm)["x_value"] = x_value
    for typ, name in ((gf.Typ(np.float64), "wavelaw.tsv"), (gf.Typ(np.float32), "wavelaw_f32.tsv")):
        g = gf.Gen(typ)
        with mp.workdps(gf.DPS):
            for fn in fns:
                for case in fn.cases:
                    g.case(fn, case)
                g.errors(fn)
        head = gf.header(typ, g, date)
        head[0] = head[0].replace("gen_fixtures.py", "gen_wavelaw.py")
        lines = [*head, "\t".join(gf.COLUMNS)] + ["\t".join(r) for r in g.rows]
        (DATA / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
        print(f"{name}: {len(g.rows)} rows; {g.counts}")


if __name__ == "__main__":
    main()
