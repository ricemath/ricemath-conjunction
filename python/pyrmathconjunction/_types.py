# Copyright (c) 2026 Kevin J. Rice
"""The result and input dataclasses, shared by the ctypes layer and the pyo3 route."""

import dataclasses

from ._native import STRUCTS


def _dataclass(kind: str) -> type:
    name = "".join(part.capitalize() for part in kind.split("_"))
    fields = [
        (
            n,
            int
            if kind == "monte_carlo" and n in {"hits", "samples"}
            else float
            if k is None
            else tuple[float, ...],
        )
        for n, k in STRUCTS[kind]
    ]
    cls = dataclasses.make_dataclass(name, fields, frozen=True)
    cls.__module__ = __package__ or "pyrmathconjunction"
    return cls


RESULTS = {kind: _dataclass(kind) for kind in STRUCTS}
State, Cov3, Approach, Frame, Encounter, Principal2, PcMax, Pair, MonteCarlo, Vec3 = (
    RESULTS.values()
)
