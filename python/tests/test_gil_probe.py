"""The import of the package does not change the state of the GIL (probe in a fresh process)."""

import multiprocessing
import sys
import sysconfig
from pathlib import Path

from gil_probe import kept, states

HERE = Path(__file__).resolve().parent
BUILD = "free" if sysconfig.get_config_var("Py_GIL_DISABLED") else "lock"


def test_import_keeps_the_gil_state_in_a_fresh_process() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is kept."""
    sys.path.insert(0, str(HERE.parent))
    with multiprocessing.get_context("spawn").Pool(1) as pool:
        pair = pool.apply(states)
    assert kept(pair, BUILD)
    if BUILD == "free":
        assert pair == (False, False)


def test_compare_finds_a_wrong_pair() -> None:
    """Given a changed or a lit state, when it is compared, then it is not kept."""
    assert kept((True, True), "lock")
    assert kept((False, False), "free")
    assert not kept((False, True), "lock")
    assert not kept((True, False), "lock")
    assert not kept((False, True), "free")
    assert not kept((True, True), "free")
