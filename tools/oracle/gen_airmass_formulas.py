"""Reference values of the six interpolative air mass formulas (mpmath, 50 digits).

Run: python3 -I tools/oracle/gen_airmass_formulas.py > tests/fixtures/airmass_formulas.tsv
The formulas are written here from the equations of the task text; no crate code is used.
"""

from __future__ import annotations

import sys
from typing import Any

import mpmath as mp

ZENITH_DEG_STEP = 5
LIMITS = {"young_irvine": 80, "hardie": 85}


def airmass(name: str, zd: int) -> Any:
    """Return the airmass of formula `name` at zenith angle `zd` degrees."""
    z = mp.radians(mp.mpf(zd))
    c = mp.cos(z)
    s = 1 / c
    if name == "young_irvine":
        return s * (1 - mp.mpf("0.0012") * (s * s - 1))
    if name == "hardie":
        t = s - 1
        return s - mp.mpf("0.0018167") * t - mp.mpf("0.002875") * t * t - mp.mpf("0.0008083") * t**3
    if name == "rozenberg":
        return 1 / (c + mp.mpf("0.025") * mp.exp(-11 * c))
    if name == "kasten_young":
        return 1 / (c + mp.mpf("0.50572") * (mp.mpf("96.07995") - zd) ** mp.mpf("-1.6364"))
    if name == "young":
        num = mp.mpf("1.002432") * c**2 + mp.mpf("0.148386") * c + mp.mpf("0.0096467")
        den = c**3 + mp.mpf("0.149864") * c**2 + mp.mpf("0.0102963") * c + mp.mpf("0.000303978")
        return num / den
    if name == "pickering":
        h = 90 - zd
        arg = h + mp.mpf(244) / (165 + 47 * mp.mpf(h) ** mp.mpf("1.1"))
        return 1 / mp.sin(mp.radians(arg))
    raise ValueError(name)


def main() -> None:
    """Write the table: name, zenith degrees, airmass."""
    with mp.workdps(50):
        write_table()


def write_table() -> None:
    """Write the rows of the table to stdout."""
    names = ["young_irvine", "hardie", "rozenberg", "kasten_young", "young", "pickering"]
    out = sys.stdout
    out.write(
        "# generator: tools/oracle/gen_airmass_formulas.py 1.0; "
        "python 3, mpmath 1.3.0; date 2026-12-24\n"
    )
    out.write(
        "# type: f64; route O at 50 digits, 25 shown; "
        "columns: name, zenith degrees, airmass\n"
    )
    out.write("# name\tzenith_deg\tairmass\n")
    for name in names:
        top = LIMITS.get(name, 90)
        for zd in range(0, top + 1, ZENITH_DEG_STEP):
            out.write(f"airmass_{name}\t{zd}\t{mp.nstr(airmass(name, zd), 25)}\n")
        if top % ZENITH_DEG_STEP:
            out.write(f"airmass_{name}\t{top}\t{mp.nstr(airmass(name, top), 25)}\n")


if __name__ == "__main__":
    main()
