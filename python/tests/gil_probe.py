# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import json
import sys


def compare(pair: tuple[object, object], build: str) -> bool:
    """Return True when the import left the GIL as the Python build requires."""
    before, after = pair
    if build == "free":
        return before is False is after
    return before == after


def main() -> None:
    """Read the state, import the package, read the state again, print both."""
    check = getattr(sys, "_is_gil_enabled", lambda: True)
    before = check()
    importlib.import_module("pyrmathconjunction")

    print(json.dumps({"before": before, "after": check()}))


if __name__ == "__main__":
    main()
