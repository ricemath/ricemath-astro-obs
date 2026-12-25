"""The six interpolative air mass formulas through the package: reference table, invalid input."""

import math
from pathlib import Path

import pyrmathastroobs as package
import pytest

TABLE = Path(__file__).resolve().parents[2] / "tests" / "data" / "airmass_formulas.tsv"


def _rows() -> list[tuple[str, float, float]]:
    rows = []
    for line in TABLE.read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            continue
        name, zd, want = line.split("\t")
        rows.append((name, float(zd), float(want)))
    return rows


def test_replays_reference_table() -> None:
    """Replay every row of the reference table in both precisions."""
    rows = _rows()
    assert len(rows) == 111
    for name, zd, want in rows:
        z = math.radians(zd)
        got = getattr(package, name)(z)
        assert abs(got - want) <= 1e-12 * max(abs(want), 1.0), (name, zd, got)
        got32 = getattr(package, name + "_f32")(z)
        assert abs(got32 - want) <= 1e-4 * max(abs(want), 1.0), (name, zd, got32)


@pytest.mark.parametrize(
    "name",
    [
        "airmass_young_irvine",
        "airmass_hardie",
        "airmass_rozenberg",
        "airmass_kasten_young",
        "airmass_young",
        "airmass_pickering",
    ],
)
def test_invalid_input_raises(name: str) -> None:
    """A NaN zenith raises an error that names the input."""
    with pytest.raises(Exception, match="zenith"):
        getattr(package, name)(float("nan"))
