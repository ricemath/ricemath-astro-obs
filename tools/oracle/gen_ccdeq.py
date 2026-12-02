"""Generate independent CCD references; never import or invoke the Rust implementation."""

from __future__ import annotations

import argparse
import platform
from importlib import import_module
from importlib.metadata import version
from pathlib import Path

import numpy as np

# Oracle-only dependency; run with the separate oracle Python environment.
mp = import_module("mpmath")

ROOT = Path(__file__).resolve().parents[2]
KINDS = ("signal_to_noise_ccd", "exposure_time_ccd", "limiting_source_rate_ccd")


def oracle(kind: str, args: list[mp.mpf]) -> mp.mpf:
    """Evaluate the defining variance or the positive quadratic root at 60 digits."""
    a, b, c, d, e, f, g, h = args
    if kind == KINDS[0]:
        variance = a * h + (f + f * f / g) * ((b + c) * h + d * d + e * e)
        return a * h / mp.sqrt(variance)
    weight = g + g * g / h
    if kind == KINDS[1]:
        linear = a * a * (b + weight * (c + d))
        constant = a * a * weight * (e * e + f * f)
        return (linear + mp.sqrt(linear * linear + 4 * b * b * constant)) / (2 * b * b)
    noise = weight * ((c + d) * b + e * e + f * f)
    return (a * a + mp.sqrt(a**4 + 4 * a * a * noise)) / (2 * b)


def generate(dtype: type[np.floating], date: str) -> None:
    """Write rounded inputs, condition-scaled bounds, errors and the independent X route."""
    bits = 64 if dtype == np.float64 else 32
    header = [
        (
            f"# generator: tools/oracle/gen_ccdeq.py 1.0; python {platform.python_version()}, "
            f"mpmath {mp.__version__}, numpy {np.__version__}, "
            f"scipy {version('scipy')}; date {date}"
        ),
        (
            f"# type: f{bits}; eps = 2^-{52 if bits == 64 else 23}; route O at 60 digits; "
            "inputs rounded to the type (shortest round-trip text)"
        ),
        (
            "# route O: |y - o| <= k * eps * scale; scale = |o| + sum_i |a_i do/da_i| "
            "(central differences of route O, relative step 1e-25); scale 0 requires exact o"
        ),
        "# route X: |y - x| <= k * eps * scale + |x - o|; x farther than 1e-6 scale is dropped",
        "# route S: inverse quadratic roots checked by independent bisection at 60 digits",
        "# error: InvalidInput:<name> (first invalid argument) or NoValue",
        "function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\ta7\ta8\terror\to\tscale\tk\tx",
    ]
    for kind in KINDS:
        rows = []
        for sky in (25.0, 25e6):
            for read, digit in ((5.0, 2.0), (5.0, 0.0), (0.0, 2.0), (0.0, 0.0)):
                args = [100.0, 20.0, 0.01, read, digit, 25.0, sky, 300.0]
                if kind != KINDS[0]:
                    args = [
                        10.0,
                        100.0 if kind == KINDS[1] else 300.0,
                        20.0,
                        0.01,
                        read,
                        digit,
                        25.0,
                        sky,
                    ]
                rows.append((args, "-"))
        base = rows[0][0]
        names = (
            [
                "source_rate",
                "sky_rate",
                "dark_rate",
                "read_noise",
                "digitization_noise",
                "pixels",
                "sky_pixels",
                "exposure",
            ]
            if kind == KINDS[0]
            else [
                "snr",
                "source_rate" if kind == KINDS[1] else "exposure",
                "sky_rate",
                "dark_rate",
                "read_noise",
                "digitization_noise",
                "pixels",
                "sky_pixels",
            ]
        )
        for i, name in enumerate(names):
            invalid = [float("nan"), float("inf"), -1.0]
            if name in {"snr", "exposure", "pixels", "sky_pixels"} or (
                name == "source_rate" and kind == KINDS[1]
            ):
                invalid.append(0.0)
            for bad in invalid:
                args = base.copy()
                args[i] = bad
                rows.append((args, "InvalidInput:" + name))
        args = base.copy()
        args[5 if kind == KINDS[0] else 6] = float(
            "inf"
        )  # replaced by the target maximum
        args[6 if kind == KINDS[0] else 7] = 0.5
        rows.append((args, "NoValue"))
        for inputs, error in rows:
            if error == "NoValue":
                inputs[5 if kind == KINDS[0] else 6] = float(np.finfo(dtype).max)
            rounded = [dtype(v) for v in inputs]
            args = [float(v) for v in rounded]
            fields = [kind, "-", *(str(v) for v in rounded), error]
            if error != "-":
                header.append("\t".join([*fields, "-", "-", "-", "-"]))
                continue
            precise = [mp.mpf(v) for v in args]
            result = oracle(kind, precise)
            # Independently bisect the defining forward relation for each inverse.
            if kind != KINDS[0]:
                wanted, fixed, sky, dark, read, digit, pixels, sky_pixels = precise
                lo, hi = mp.mpf(0), max(mp.mpf(1), result * 2)
                for _ in range(220):
                    mid = (lo + hi) / 2
                    source, time = (fixed, mid) if kind == KINDS[1] else (mid, fixed)
                    signal = source * time
                    variance = signal + pixels * (
                        (sky + dark) * time + read**2 + digit**2
                    )
                    variance += (
                        pixels**2
                        / sky_pixels
                        * ((sky + dark) * time + read**2 + digit**2)
                    )
                    if signal**2 < wanted**2 * variance:
                        lo = mid
                    else:
                        hi = mid
                assert abs((lo + hi) / 2 - result) <= mp.mpf("1e-55") * result
            scale = abs(result)
            for i, arg in enumerate(precise):
                if not arg:
                    continue
                step = abs(arg) * mp.mpf("1e-25")
                plus, minus = precise.copy(), precise.copy()
                plus[i], minus[i] = arg + step, arg - step
                scale += abs(
                    arg * (oracle(kind, plus) - oracle(kind, minus)) / (2 * step)
                )
            # Route X uses numpy float64 textbook forms.
            a, b, c, d, e, f, g, h = np.array(args, dtype=np.float64)
            if kind == KINDS[0]:
                x = float(
                    a
                    * h
                    / np.sqrt(a * h + f * (1 + f / g) * ((b + c) * h + d**2 + e**2))
                )
            else:
                weight = g * (1 + g / h)
                if kind == KINDS[1]:
                    v = a**2 * (b + weight * (c + d))
                    x = float(
                        (v + np.sqrt(v**2 + 4 * b**2 * a**2 * weight * (e**2 + f**2)))
                        / (2 * b**2)
                    )
                else:
                    x = float(
                        (
                            a**2
                            + np.sqrt(
                                a**4 + 4 * a**2 * weight * ((c + d) * b + e**2 + f**2)
                            )
                        )
                        / (2 * b)
                    )
            x_text = (
                repr(x) if abs(mp.mpf(x) - result) <= mp.mpf("1e-6") * scale else "-"
            )
            output = [*fields, repr(float(result)), repr(float(scale)), "32", x_text]
            header.append("\t".join(output))
    path = ROOT / "tests" / "data" / ("ccdeq.tsv" if bits == 64 else "ccdeq_f32.tsv")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(header) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    with mp.workdps(60):
        for precision in (np.float64, np.float32):
            generate(precision, options.date)
