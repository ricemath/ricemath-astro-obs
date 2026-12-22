"""Compare concurrent native calls with serial calls on every replay argument."""

from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import pyrmathastroobs as package
from test_replay import FUNCTIONS, Row, bits_of, built, read_rows


def outcome(row: Row) -> tuple[object, ...]:
    """Return result bits or error identity without sharing output storage."""
    entry = FUNCTIONS[row.name]
    args = list(row.args)
    for position in entry.integers:
        args[position] = int(args[position])
    if row.name == "langley_fit":
        length = int(args[0])
        arguments = (args[1 : 1 + length], args[1 + length :])
    elif row.name in {"ozone_cross_section_interpolated", "ozone_optical_depth_from_table"}:
        nx, ny = int(args[0]), int(args[1])
        arguments = (args[2 : 2 + nx], args[2 + nx : 2 + nx + ny], *args[2 + nx + ny :])
    elif row.name == "magnitude_total":
        arguments = (args,)
    else:
        arguments = tuple(args)
    function = entry.f32 if row.lane == "f32" else entry.f64
    try:
        result = function(*arguments)
    except package.AstroObsError as error:
        return type(error), error.status, error.name
    values = (result.slope, result.intercept) if isinstance(result, package.LineFit) else (result,)
    return tuple(bits_of(value) for value in values)


def test_threads_equal_serial_bits_and_errors() -> None:
    """Given eight threads, when every row runs four times, then serial outcomes match."""
    started = monotonic()
    all_rows, count = read_rows()
    assert len(all_rows) == count > 0
    rows = built(all_rows)
    assert {(row.name, row.lane) for row in rows} == {
        (name, lane) for name in FUNCTIONS for lane in ("f64", "f32")
    }
    serial = [outcome(row) for row in rows]
    assert any(row.status == 0 for row in rows)
    assert any(row.status != 0 for row in rows)
    # The C library has no state. Each call makes its own detail struct, and
    # ctypes.CDLL releases the Python lock during the native call.
    with ThreadPoolExecutor(max_workers=8) as pool:
        concurrent = list(pool.map(outcome, rows * 4))
    assert concurrent == serial * 4
    assert monotonic() - started < 20, "thread replay must finish within 20 seconds"
