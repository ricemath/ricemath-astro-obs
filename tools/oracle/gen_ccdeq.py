"""Generate CCD references using the shared oracle, condition scale and fixture writer."""

from __future__ import annotations

import argparse
import sys
from functools import partial
from importlib import import_module
from pathlib import Path
from typing import TYPE_CHECKING, Any, TypeAlias

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable

sys.path.insert(0, str(Path(__file__).resolve().parent))
gen = import_module("gen_fixtures")
fm, mp = gen.fm, gen.mp
MPFloat: TypeAlias = Any
KINDS = ("signal_to_noise", "exposure_time", "limiting_source_rate")


def reduced(kind: str, args: tuple, root: Callable) -> tuple:
    """Combine sky-estimate and digitization variance in the oracle's scalar type."""
    if kind == KINDS[0]:
        source, sky, dark, read, digit, pixels, sample, time = args
        return source, sky, dark, root(read**2 + digit**2), pixels * (1 + pixels / sample), time
    ratio, fixed, sky, dark, read, digit, pixels, sample = args
    return ratio, fixed, sky, dark, root(read**2 + digit**2), pixels * (1 + pixels / sample)


def oracle(kind: str, route: str, *args: MPFloat) -> MPFloat:
    """Reuse quadratic roots (O), forward bisection (S), or numpy textbook forms (X)."""
    if route == "x":
        return fm.x_value(kind, reduced(kind, tuple(np.float64(v) for v in args), np.sqrt))
    return getattr(fm, route + "_" + kind)(*reduced(kind, args, mp.sqrt))


class Generator(gen.Gen):
    """Extend the shared fixture writer with the CCD route X dispatch."""

    @staticmethod
    def x_values(fn: MPFloat, args: list[float]) -> dict:
        """Return the scalar numpy route for the corresponding original function."""
        return {"-": oracle(fn.name.removesuffix("_ccd"), "x", *args)}


def generate(dtype: type[np.floating], date: str) -> None:
    """Generate value, invalid-input and effective-pixel overflow rows for one type."""
    typ = gen.Typ(dtype)
    output = Generator(typ)
    for kind in KINDS:
        names = ["sky_rate", "dark_rate", "read_noise", "digitization_noise",
                 "pixels", "sky_pixels"]
        names = (["source_rate", *names, "exposure"] if kind == KINDS[0] else
                 ["snr", "source_rate" if kind == KINDS[1] else "exposure", *names])
        positive = {"snr", "exposure", "pixels", "sky_pixels"}
        if kind == KINDS[1]:
            positive.add("source_rate")
        cases = []
        for sample in (25.0, 25e6):
            for read, digit in ((5.0, 2.0), (5.0, 0.0), (0.0, 2.0), (0.0, 0.0)):
                cases.append([100.0, 20.0, 0.01, read, digit, 25.0, sample, 300.0]
                             if kind == KINDS[0] else
                             [10.0, 100.0 if kind == KINDS[1] else 300.0,
                              20.0, 0.01, read, digit, 25.0, sample])
        fn = gen.Fn(kind + "_ccd", [(n, "gt0" if n in positive else "ge0") for n in names],
                    ["-"], partial(oracle, kind, "o"), partial(oracle, kind, "s"),
                    32, cases, cases[0], s_tol=1e-55)
        for args in cases:
            output.case(fn, args)
            if typ.f32:  # Shared writer checks S automatically only for f64.
                precise = [mp.mpf(typ.r(v)) for v in args]
                value = {"-": fn.o(*precise)}
                output.s_check(fn, precise, value, output.scales(fn, precise, value))
        output.errors(fn)
        overflow = cases[0].copy()
        overflow[5 if kind == KINDS[0] else 6] = typ.max
        overflow[6 if kind == KINDS[0] else 7] = 0.5
        output.row(fn, "-", overflow, "NoValue")
    header = gen.header(typ, output, date)
    header[0] = header[0].replace("gen_fixtures.py", "gen_ccdeq.py")
    header[4] = header[4].replace("(f64 inputs only)", "(quadratics checked by bisection)")
    lines = [*header, "\t".join(gen.COLUMNS), *("\t".join(row) for row in output.rows)]
    path = gen.ROOT / "tests" / "data" / ("ccdeq_f32.tsv" if typ.f32 else "ccdeq.tsv")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    with mp.workdps(60):
        for precision in (np.float64, np.float32):
            generate(precision, options.date)
