# Copyright (c) 2026 Kevin J. Rice
"""The public functions over the compiled module `pyrmathconjunction._native_pyo3`.

Each function calls the compiled function of the same name and gives its result as the same
dataclass that the ctypes layer gives. The signature is the signature of the compiled function.
"""

import functools
from collections import abc
from types import ModuleType

from ._functions import pc_monte_carlo
from ._native import PROTOTYPES
from ._types import RESULTS


def _wrap(native: abc.Callable[..., object], result: str) -> abc.Callable[..., object]:
    if result == "value":

        @functools.wraps(native)
        def scalar(*args: object, **kwargs: object) -> object:
            return native(*args, **kwargs)

        return scalar
    cls = RESULTS[result]

    @functools.wraps(native)
    def record(*args: object, **kwargs: object) -> object:
        return cls(*native(*args, **kwargs))  # type: ignore[misc]

    return record


def functions(module: ModuleType) -> dict[str, abc.Callable[..., object]]:
    """Return every public function, f64 and f32, over the compiled module."""
    out = {}
    for name, _inputs, result in PROTOTYPES:
        for full in (name, f"{name}_f32"):
            out[full] = _wrap(getattr(module, full), result)
            if name == "pc_monte_carlo":
                out[full].__doc__ = pc_monte_carlo.__doc__
    return out
