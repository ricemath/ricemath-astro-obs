"""Writes the reference values of the ozone functions of ricemath-astro-obs.

Run from the repository root:

    nice -n 10 <python with mpmath and numpy> -I tools/oracle/gen_ozone.py --date YYYY-MM-DD

Writes tests/data/ozone.tsv (f64) and tests/data/ozone_f32.tsv (f32). It shares no code with the
crate and does not import the other generators. Route O: mpmath at 60 digits of the definitions
(the Dobson unit is built from the exact SI values of k, T0 and p0). Route X: numpy float64
(np.interp for the table). Inputs are rounded to the type first, so the reference is the value
of the exact inputs the crate gets. Columns: function, a1 to a4 (a list is comma separated; "-"
is no value), error, o (reference), scale (the size the tolerance uses), x (numpy float64).
"""

from __future__ import annotations

import argparse
import pathlib
import platform

import mpmath as mp  # type: ignore[import-not-found]
import numpy as np

DATA = pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "data"
DPS = 60
K = 16
COLUMNS = ["function", "a1", "a2", "a3", "a4", "error", "o", "scale", "x"]


def du_cm2() -> mp.mpf:
    """One Dobson unit in molecules per cm^2: 0.01 mm of gas at 273.15 K and 101325 Pa."""
    k_b = mp.mpf("1.380649e-23")
    n0 = mp.mpf(101325) / (k_b * mp.mpf("273.15"))  # per m^3
    return n0 * mp.mpf("1e-6") * mp.mpf("1e-3")  # per cm^3 times 0.01 mm in cm


def fmt_list(values: list[float | str]) -> str:
    """Return a comma separated list; a string value is written as it is."""
    return ",".join(v if isinstance(v, str) else repr(v) for v in values)


class Gen:
    """Rows of one float type."""

    def __init__(self, dtype: type) -> None:
        """Take the numpy type of the rows."""
        self.dtype = dtype
        self.info = np.finfo(dtype)
        self.rows: list[list[str]] = []

    def r(self, v: float) -> float:
        """Round a Python float to the type and back."""
        return float(self.dtype(v))

    def add(self, fn: str, args: list[str], error: str, *res: mp.mpf | float | None) -> None:
        """Append one row; res is (o, scale, x); an error row has no values."""
        args = [*args, *["-"] * (4 - len(args))]
        o, scale, x = res
        if error != "-" or o is None or scale is None:
            vals = ["-", "-", "-"]
        else:
            if abs(o) != 0 and abs(o) < float(self.info.tiny):
                return
            vals = [mp.nstr(o, 25), mp.nstr(scale, 25), "-" if x is None else repr(x)]
        self.rows.append([fn, *args, error, *vals])

    def finish(self, o: mp.mpf, args: list[str], fn: str, scale: mp.mpf, x: float) -> None:
        """Add a value row, or a NoValue row when the result is above the largest value."""
        if abs(o) > mp.mpf(float(self.info.max)):
            self.add(fn, args, "NoValue", None, None, None)
        else:
            self.add(fn, args, "-", o, scale, x)

    def column(self) -> None:
        """Rows of ozone_column_from_dobson."""
        fn = "ozone_column_from_dobson"
        for raw in [0.0, 1.0, 300.0, 1e-3, 250.5, 1e3, 1e30]:
            d = self.r(raw)
            o = mp.mpf(d) * du_cm2()
            x = float(np.float64(d) * np.float64(1e-6 * 1e-3 * 101325 / (1.380649e-23 * 273.15)))
            self.finish(o, [repr(d)], fn, abs(o), x)
        for bad in ["-1.0", "nan", "inf", "-inf"]:
            self.add(fn, [bad], "InvalidInput:dobson", None, None, None)

    def depth(self) -> None:
        """Rows of ozone_optical_depth."""
        fn = "ozone_optical_depth"
        du = float(du_cm2())
        for s, d in [(3e-21, 300.0), (0.0, 300.0), (3e-21, 0.0), (1e-19, 500.0), (1.5e-24, 100.0),
                     (2.2e-21, 1e-3), (1e-17, 1e3), (1e30, 1e30)]:  # fmt: skip
            sg, dd = self.r(s), self.r(d)
            o = mp.mpf(sg) * mp.mpf(dd) * du_cm2()
            x = float(np.float64(sg) * np.float64(dd) * du)
            self.finish(o, [repr(sg), repr(dd)], fn, abs(o), x)
        for a in [["-1e-21", "300.0"], ["nan", "300.0"], ["inf", "300.0"]]:
            self.add(fn, a, "InvalidInput:cross_section", None, None, None)
        for a in [["3e-21", "-1.0"], ["3e-21", "nan"], ["3e-21", "inf"]]:
            self.add(fn, a, "InvalidInput:dobson", None, None, None)

    def table(self) -> tuple[list[float], list[float]]:
        """Return a table made by a rule: wavelengths 300 + 7 k, sigma = 1e-19 / (1 + k^2 / 9)."""
        w = [self.r(300.0 + 7.0 * k) for k in range(24)]
        s = [self.r(float(mp.mpf("1e-19") / (1 + mp.mpf(k * k) / 9))) for k in range(24)]
        return w, s

    def interp(self) -> None:
        """Rows of ozone_cross_section_interpolated and ozone_optical_depth_from_table."""
        w, s = self.table()
        wl, sl = fmt_list(w), fmt_list(s)
        queries = [w[0], w[-1], w[5], 300.0 + 3.5, 300.0 + 7.0 * 11 + 2.0, 300.0 + 7.0 * 22 + 6.9,
                   457.0, 399.9]  # fmt: skip
        for raw in queries:
            q = self.r(raw)
            wm, sm = [mp.mpf(v) for v in w], [mp.mpf(v) for v in s]
            i = max(j for j in range(len(w) - 1) if wm[j] <= q or j == 0)
            i = min(i, len(w) - 2)
            o = sm[i] + (sm[i + 1] - sm[i]) * (mp.mpf(q) - wm[i]) / (wm[i + 1] - wm[i])
            scale = max(sm[i], sm[i + 1])
            x = float(np.interp(q, np.array(w, dtype=np.float64), np.array(s, dtype=np.float64)))
            fn = "ozone_cross_section_interpolated"
            self.finish(o, [wl, sl, repr(q)], fn, scale, x)
            for d in (300.0, 0.0):
                od = o * mp.mpf(d) * du_cm2()
                xd = x * d * float(du_cm2())
                self.finish(od, [wl, sl, repr(q), repr(d)], "ozone_optical_depth_from_table",
                            abs(od), xd)  # fmt: skip
        fn = "ozone_cross_section_interpolated"
        mid = repr(self.r(450.0))
        cases = [
            ("wavelength", [wl, sl, repr(self.r(299.0))]),
            ("wavelength", [wl, sl, repr(self.r(500.0))]),
            ("wavelength", [wl, sl, "nan"]),
            ("wavelength", [wl, sl, "inf"]),
            ("wavelengths", [fmt_list(w[:1]), fmt_list(s[:1]), mid]),
            ("wavelengths", [fmt_list([w[1], w[0], *w[2:6]]), fmt_list(s[:6]), mid]),
            ("wavelengths", [fmt_list([w[0], w[0], *w[2:6]]), fmt_list(s[:6]), mid]),
            ("wavelengths", [fmt_list([w[0], "nan", w[2]]), fmt_list(s[:3]), mid]),
            ("cross_sections", [wl, fmt_list(s[:5]), mid]),
            ("cross_sections", [fmt_list(w[:3]), fmt_list([s[0], -s[1], s[2]]), mid]),
            ("cross_sections", [fmt_list(w[:3]), fmt_list([s[0], "nan", s[2]]), mid]),
        ]
        for name, a in cases:
            self.add(fn, a, f"InvalidInput:{name}", None, None, None)
        self.add("ozone_optical_depth_from_table", [wl, sl, mid, "-1.0"], "InvalidInput:dobson",
                 None, None, None)  # fmt: skip
        self.add("ozone_optical_depth_from_table", [wl, sl, mid, "nan"], "InvalidInput:dobson",
                 None, None, None)  # fmt: skip
        self.add("ozone_optical_depth_from_table", [fmt_list(w[:1]), fmt_list(s[:1]), mid, "1.0"],
                 "InvalidInput:wavelengths", None, None, None)  # fmt: skip
        self.add("ozone_optical_depth_from_table", [wl, sl, repr(self.r(299.0)), "300.0"],
                 "InvalidInput:wavelength", None, None, None)  # fmt: skip

    def extinction(self) -> None:
        """Rows of ozone_extinction_magnitude."""
        fn = "ozone_extinction_magnitude"
        c = mp.mpf(5) / 2 / mp.log(10)
        for t, x in [(0.0, 1.5), (0.1, 2.0), (0.024, 1.0), (0.5, 3.7), (1e-5, 1.0001), (2.0, 40.0),
                     (1e30, 1e30)]:  # fmt: skip
            tr, xr = self.r(t), self.r(x)
            o = c * mp.mpf(tr) * mp.mpf(xr)
            xv = float(np.float64(2.5) * np.log10(np.e) * np.float64(tr) * np.float64(xr))
            self.finish(o, [repr(tr), repr(xr)], fn, abs(o), xv)
        for a in [["-0.1", "1.5"], ["nan", "1.5"], ["inf", "1.5"]]:
            self.add(fn, a, "InvalidInput:optical_depth", None, None, None)
        for a in [["0.1", "0.99"], ["0.1", "0.0"], ["0.1", "nan"], ["0.1", "inf"]]:
            self.add(fn, a, "InvalidInput:airmass", None, None, None)


def header(name: str, date: str) -> list[str]:
    """Return the comment lines of a data file."""
    return [
        f"# generator: gen_ozone.py 1; date {date}; precision {DPS} digits; k {K}",
        f"# python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}",
        f"# o: mpmath definitions; x: numpy float64; tolerance k * eps * scale; file {name}",
        "# units: cross section cm^2 per molecule, column in Dobson units, wavelength one unit",
    ]


def main() -> None:
    """Write both data files."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    DATA.mkdir(parents=True, exist_ok=True)
    for dtype, name in ((np.float64, "ozone.tsv"), (np.float32, "ozone_f32.tsv")):
        g = Gen(dtype)
        with mp.workdps(DPS):
            g.column()
            g.depth()
            g.interp()
            g.extinction()
        lines = [*header(name, date), "\t".join(COLUMNS)] + ["\t".join(r) for r in g.rows]
        (DATA / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
        print(f"{name}: {len(g.rows)} rows")


if __name__ == "__main__":
    main()
