"""Write docs/uncertainty-scope.md.

Every public function of src/, in scope or not for numbers with an
uncertainty, the input limits (read from the doc comments of src/) and the seams (steps and
slopes at 50
digits with mpmath; the formulas here are written from the mathematics, they do not call the crate).

Run from the repository root: python3 -I tools/oracle/gen_uncertainty_scope.py
Scope rule: a function that takes real numbers (f64 or f32) and returns a number or a small
record of
numbers is in scope. Seam rule: a seam is a corner when its step is at most 1 % of the std_dev
that the
caller can expect (stated per seam), otherwise a jump.
"""

import re
from pathlib import Path

import mpmath as mp

Num = float  # mpmath numbers are used as real numbers
mp.mp.dps = 50
ROOT = Path(__file__).resolve().parents[2]
SIGMA = mp.mpf("1e-3")  # typical std_dev of an angle in radian or of a magnitude


def functions() -> list:
    """List the public generic functions of src/."""
    out = []
    for path in sorted((ROOT / "src").glob("*.rs")):
        text = path.read_text()
        lines = text.splitlines()
        for m in re.finditer(
            r"^pub fn (\w+)<T: Float>\((.*?)\)\s*->\s*([^{]*)\{",
            text,
            re.DOTALL | re.MULTILINE,
        ):
            line_no = text[: m.start()].count("\n")
            doc = []
            i = line_no - 1
            while i >= 0 and lines[i].startswith("///"):
                doc.append(lines[i][3:].strip())
                i -= 1
            doc.reverse()
            params = " ".join(m.group(2).split()).rstrip(",")
            out.append((m.group(1), path.stem, params, m.group(3).strip(), doc))
    return sorted(out)


def limits(doc: list) -> str:
    """Return the input limits from the doc lines."""
    keep = [
        d
        for d in doc
        if re.search(r"must be|must lie|is finite|in \[", d)
        and not d.startswith("[`Error")
    ]
    text = " ".join(keep).replace("|", "/").replace("`", "")
    return text[:300] if text else "see the doc of the function"


# Seams: formula pieces written from the mathematics, evaluated at the switch point.
def seam_airmass_spherical() -> tuple:
    """Return seam place, step and the two slopes."""
    r = mp.mpf(758)
    top = 2 * r + 1

    def a(z: Num) -> Num:
        rc = r * mp.cos(z)
        return top / (mp.hypot(rc, mp.sqrt(top)) + rc)

    def b(z: Num) -> Num:
        rc = r * mp.cos(z)
        return mp.hypot(rc, mp.sqrt(top)) - rc

    z0 = mp.pi / 2
    return (
        "zenith = pi/2 (cos = 0), radius_ratio 758",
        a(z0) - b(z0),
        mp.diff(b, z0),
        mp.diff(a, z0),
    )


def seam_airmass_exponential() -> tuple:
    """Return seam place, step and the two slopes."""
    r = mp.mpf(758)

    def x(z: Num) -> Num:
        s = r * mp.sin(z)
        return mp.mpf(
            mp.quad(
                lambda u: mp.exp(-u) / mp.sqrt(1 - (s / (r + u)) ** 2),
                [0, 1, 10, 100, mp.inf],
            )
        )

    h = mp.mpf("1e-25")
    return (
        "zenith = 0 (returns 1), radius_ratio 758",
        x(h * h) - 1,
        mp.mpf(0),
        (x(h) - 1) / h,
    )


def seam_refraction_from_true() -> tuple:
    """Return seam place, step and the two slopes."""
    z = mp.mpf(1)

    def r_a(n: Num) -> Num:
        c, s = mp.cos(z), mp.sin(z)
        root = mp.sqrt((n - 1) * (n + 1) + c * c)
        return mp.asin(s / n * (n - 1) * (n + 1) / (root + c))

    def r_b(n: Num) -> Num:
        c, s = mp.cos(z), mp.sin(z)
        root = n * mp.sqrt(1 - (s / n) ** 2)
        return mp.asin(s / n * (n - 1) * (n + 1) / (root + c))

    n0 = mp.mpf(2)
    return (
        "index = 2 (root formula changes), true_zenith 1 rad",
        r_a(n0) - r_b(n0),
        mp.diff(r_a, n0),
        mp.diff(r_b, n0),
    )


def seam_magnitude_sum() -> tuple:
    """Return seam place, step and the two slopes."""

    def f_low(
        m1: Num,
    ) -> Num:  # magnitude_1 below magnitude_2 (lo = m1), magnitude_2 = 10
        d = 10 - m1
        return m1 - mp.mpf(5) / 2 * mp.log10(1 + 10 ** (-mp.mpf(2) / 5 * d))

    def f_high(m1: Num) -> Num:  # magnitude_1 above magnitude_2 (lo = m2)
        d = m1 - 10
        return 10 - mp.mpf(5) / 2 * mp.log10(1 + 10 ** (-mp.mpf(2) / 5 * d))

    m0 = mp.mpf(10)
    return (
        "magnitude_1 = magnitude_2 (min and abs switch)",
        f_low(m0) - f_high(m0),
        mp.diff(f_low, m0),
        mp.diff(f_high, m0),
    )


def guard_bound() -> Num:
    """Return the largest jump of the rounding guard at 1 ulp, in radian."""
    eps = mp.mpf(2) ** -52
    return 2 * (mp.pi / 2 - mp.asin(mp.sqrt(1 - eps)))


SEAMS = {
    "airmass_spherical": seam_airmass_spherical,
    "airmass_exponential": seam_airmass_exponential,
    "refraction_from_true": seam_refraction_from_true,
    "magnitude_sum": seam_magnitude_sum,
}
GUARDS = {
    "zenith_distance": "hav_z clamped to 1 (rounding guard)",
    "zenith_distance_rate": "hav_z clamped to 1 (rounding guard); error at the "
    "zenith (domain edge)",
    "refraction_shell_from_apparent": "ratio clamped to 1 before asin (rounding guard)",
}
EDGES = {
    "hour_angle_at_zenith_distance": "haversine range check at 0 and 1 (domain edge)",
    "diffraction_limit": "error when 1.22 lambda / D exceeds 1 (domain edge, no value)",
    "signal_to_noise": "error when the variance is zero (domain edge, no value)",
    "refraction_from_apparent": "returns 0 at index 1 and at zenith 0 (domain edge)",
    "refraction_shell_from_true": "bisection on refraction_shell_from_apparent; "
    "returns 0 at zenith 0 or index 1",
}


def fmt(x: Num) -> str:
    """Format a number with 8 digits."""
    return str(mp.nstr(x, 8))


def verdict(step: Num, slope_l: Num, slope_r: Num) -> str:
    """Return corner or jump by the 1 % rule."""
    corner = abs(step) <= SIGMA * max(abs(slope_l), abs(slope_r), mp.mpf(1)) / 100
    kind: str = "corner" if corner else "jump"
    if corner and abs(slope_l - slope_r) <= mp.mpf("1e-30"):
        kind = "corner (slopes equal: no kink)"
    return kind


def main() -> None:
    """Write the table."""
    rows = []
    seam_notes = []
    for name, mod, params, ret, doc in functions():
        in_scope = "&[" not in params and ret.startswith("Result<T, Error>")
        if not in_scope:
            reason = (
                "takes arrays (slices); not a real-number function"
                if "&[" in params
                else "returns a record of arrays"
            )
            rows.append(f"| `{name}` | `{mod}` | not in scope | {reason} | | |")
            continue
        seam = "none: one formula over the whole limit range"
        if name in SEAMS:
            where, step, sl, sr = SEAMS[name]()
            seam = (
                f"{where}; step {fmt(step)}, slope left {fmt(sl)}, "
                f"slope right {fmt(sr)}: {verdict(step, sl, sr)}"
            )
            seam_notes.append(name)
        elif name in GUARDS:
            seam = (
                f"{GUARDS[name]}; jump at most {fmt(guard_bound())} rad at 1 ulp: "
                "corner for std_dev 1e-3"
            )
        elif name in EDGES:
            seam = EDGES[name]
        rows.append(f"| `{name}` | `{mod}` | in scope | {limits(doc)} | {seam} | |")
    head = (
        "# Uncertainty scope of the plain functions\n\n"
        "Generated by `python3 -I tools/oracle/gen_uncertainty_scope.py`; do not edit by "
        "hand. The test\n"
        "`tests/plain_api_unchanged.rs` checks that each public function of `src/` has a row.\n\n"
        "In scope: a function that takes real numbers (f64 or f32) and returns a number. "
        "Not in scope: functions\n"
        "that take arrays (here `langley_fit`, `magnitude_total`, "
        "`ozone_cross_section_interpolated`,\n"
        "`ozone_optical_depth_from_table`). This crate has no public exact or integer "
        "function, callback\n"
        "function, batch or SIMD function, or helper in `src/`.\n\n"
        "A seam is a place where the formula, a table row, a clamp or a regime changes. "
        "Step and slopes are\n"
        "calculated with mpmath at 50 digits from the mathematics (not from the crate). "
        "Rule: corner when the\n"
        "step is at most 1 % of the std_dev that the caller can expect; the typical "
        "std_dev here is 1e-3 (radian\n"
        "or magnitude), so a step up to 1e-5 is a corner. Otherwise jump. A domain edge "
        "(an error, no value on\n"
        "the other side) is not a seam.\n\n"
        "| function | module | scope | input limits (from the doc in src/) | seams | |\n"
        "|---|---|---|---|---|---|\n"
    )
    out = ROOT / "docs" / "uncertainty-scope.md"
    out.write_text(head + "\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
