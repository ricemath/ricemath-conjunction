# Copyright (c) 2026 Kevin J. Rice
"""Make the package of this checkout importable when it is not installed."""

import pathlib
import sys

ROOT = str(pathlib.Path(__file__).resolve().parents[1])
if ROOT not in sys.path:
    sys.path.append(ROOT)
