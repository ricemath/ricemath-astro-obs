"""Read the state of the GIL before and after the import of the package.

Run it in a fresh process: `python gil_probe.py` prints two words, the state before and after.
"""

import importlib
import sys


def kept(pair: tuple[bool, bool], build: str) -> bool:
    """Return True when the import kept the state; the build "free" needs both to be False."""
    before, after = pair
    if build == "free":
        return not before and not after
    return before == after


def states() -> tuple[bool, bool]:
    """Read the state of the lock, import the package, read it again."""
    state = getattr(sys, "_is_gil_enabled", lambda: True)
    before = state()
    importlib.import_module("pyrmathastroobs")
    return before, state()


if __name__ == "__main__":
    print(*states())
