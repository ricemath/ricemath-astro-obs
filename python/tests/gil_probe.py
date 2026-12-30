"""Print the state of the GIL before and after the import of the package, one fresh process each.

Usage: gil_probe.py. It prints two words: the state before, the state after (True or False).
"""

import importlib
import sys


def kept(before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the import kept the state; on a free-threaded build both are False."""
    if free_threaded:
        return not before and not after
    return before == after


def main() -> None:
    """Read the state of the lock, import the package, read it again."""
    state = getattr(sys, "_is_gil_enabled", lambda: True)
    before = state()
    importlib.import_module("pyrmathastroobs")
    print(before, state())


if __name__ == "__main__":
    main()
