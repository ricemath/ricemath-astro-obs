"""Four threads run the replay rows; the free-threaded import keeps the GIL off."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest
from test_replay import built, read_rows
from test_threads import outcome


def test_four_threads_equal_one_thread_bits() -> None:
    """Given four threads, when each runs every replay row, then results equal the serial ones."""
    all_rows, count = read_rows()
    assert len(all_rows) == count > 0
    rows = built(all_rows)
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        runs = list(pool.map(lambda _: [outcome(row) for row in rows], range(4)))
    assert all(run == serial for run in runs)


def test_import_keeps_the_gil_off() -> None:
    """Given the GIL is off before the import, when the package loads, then it is still off."""
    gil_enabled = getattr(sys, "_is_gil_enabled", None)
    if gil_enabled is None:
        pytest.skip("sys._is_gil_enabled does not exist")
    if gil_enabled():
        pytest.skip("the GIL is on before the import")
    code = (
        "import sys; assert not sys._is_gil_enabled(); import pyrmathastroobs; "
        "assert not sys._is_gil_enabled()"
    )
    done = subprocess.run(  # noqa: S603, RUF100
        [sys.executable, "-c", code], check=False, timeout=30
    )
    assert done.returncode == 0
