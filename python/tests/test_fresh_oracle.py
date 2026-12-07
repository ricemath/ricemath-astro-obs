"""Replay the fresh route O rows through the ctypes package in both lanes.

Each result y meets abs(y - o) <= k * eps * scale with the row's own k and scale.
"""

import math
from pathlib import Path

import pytest
import ricemath_astro_obs as package

ROOT = Path(__file__).resolve().parents[2]
TABLE = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}


def fresh_rows() -> list[dict[str, str]]:
    """Read the fresh table: a comment line, a header line, then rows."""
    lines = [line for line in TABLE.read_text().splitlines() if line and not line.startswith("#")]
    header = lines[0].split("\t")
    return [dict(zip(header, line.split("\t"), strict=True)) for line in lines[1:]]


def call(row: dict[str, str], lane: str) -> float:
    """Call the package function of the row in one lane and give the result as a float."""
    args = [float(row[f"a{i}"]) for i in range(1, 9) if row[f"a{i}"] != "-"]
    name = row["function"]
    function = getattr(package, name if lane == "f64" else name + "_f32")
    if name == "magnitude_total":
        return function(args)
    if name == "langley_fit":
        half = len(args) // 2
        fit = function(args[:half], args[half:])
        return fit.slope if row["variant"] == "slope" else fit.intercept
    return function(*args)


def test_fresh_rows_meet_route_o() -> None:
    """Verify every fresh row in each lane is within the O bound of the row."""
    failures, checked, names = [], 0, set()
    for row in fresh_rows():
        names.add(row["function"])
        for lane in ("f64", "f32"):
            if lane == "f32" and row["types"] == "f64":
                continue
            got = call(row, lane)
            o, scale, k = float(row["o"]), float(row["scale"]), float(row["k"])
            bound = k * EPS[lane] * scale
            if not abs(got - o) <= bound:
                failures.append(f"{lane} {row}: got {got!r}, bound {bound!r}")
            checked += 1
    assert not failures, "\n".join(failures[:20])
    assert len(names) == 53
    assert checked >= 400


@pytest.mark.parametrize("lane", ["f64", "f32"])
def test_nan_first_input_then_success(lane: str) -> None:
    """Verify kind, status and first input name of a NaN error, and that successes stay equal."""
    first: dict[str, dict[str, str]] = {}
    for row in fresh_rows():
        first.setdefault(row["function"], row)
    for name, row in first.items():
        if name in {"langley_fit", "magnitude_total"}:
            continue
        good = call(row, lane)
        bad = dict(row, a1="nan")
        details = set()
        for _ in range(3):
            with pytest.raises(package.AstroObsError) as caught:
                call(bad, lane)
            error = caught.value
            assert error.status != 0, name
            assert error.position == 0, f"{name}: position {error.position}"
            assert error.name, name
            assert error.kind_name, name
            details.add((error.status, error.kind_name, error.name, error.reason))
            again = call(row, lane)
            assert again == good or (math.isnan(again) and math.isnan(good)), name
        assert len(details) == 1, f"{name}: {details}"
