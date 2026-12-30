"""The import of the package does not change the state of the GIL (probe in a fresh process)."""

import os
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import kept

HERE = Path(__file__).resolve().parent
FREE = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_gil_state_in_a_fresh_process() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is kept."""
    done = subprocess.run(
        [sys.executable, str(HERE / "gil_probe.py")],
        capture_output=True,
        text=True,
        check=True,
        env={**os.environ, "PYTHONPATH": str(HERE.parent)},
    )
    before, after = (word == "True" for word in done.stdout.split())
    assert kept(before, after, FREE)
    if FREE:
        assert not before
        assert not after


def test_compare_finds_a_wrong_pair() -> None:
    """Given a changed or a lit state, when it is compared, then it is not kept."""
    assert kept(True, True, False)
    assert kept(False, False, True)
    assert not kept(False, True, False)
    assert not kept(True, False, False)
    assert not kept(False, True, True)
    assert not kept(True, True, True)
