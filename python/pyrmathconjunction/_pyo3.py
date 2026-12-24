# Copyright (c) 2026 Kevin J. Rice
"""The public functions over the compiled module `pyrmathconjunction._native_pyo3`.

Each function calls the compiled function of the same name and gives its result as the same
dataclass that the ctypes layer gives. The signature is the signature of the compiled function.
"""

import functools
from collections import abc
from types import ModuleType

from . import _uncertain
from ._native import MONTE_CARLO_DOC, PROTOTYPES
from ._types import RESULTS


def _wrap(
    native: abc.Callable[..., object], result: str, full: str
) -> abc.Callable[..., object]:
    base, f32 = (full[:-4], True) if full.endswith("_f32") else (full, False)

    def measured(
        args: tuple[object, ...], kwargs: dict[str, object], error: TypeError
    ) -> object:
        # The plain path found a nonnumeric argument: only now look for nominal and std_dev.
        return _uncertain.fallback(base, f32=f32, args=args, kwargs=kwargs, error=error)

    if result == "value":

        @functools.wraps(native)
        def scalar(*args: object, **kwargs: object) -> object:
            try:
                return native(*args, **kwargs)
            except TypeError as error:
                return measured(args, kwargs, error)

        return scalar
    cls = RESULTS[result]

    @functools.wraps(native)
    def record(*args: object, **kwargs: object) -> object:
        try:
            return cls(*native(*args, **kwargs))  # type: ignore[misc]
        except TypeError as error:
            return measured(args, kwargs, error)

    return record


def functions(module: ModuleType) -> dict[str, abc.Callable[..., object]]:
    """Return every public function, f64 and f32, over the compiled module."""
    out = {}
    for name, _inputs, result in PROTOTYPES:
        for full in (name, f"{name}_f32"):
            out[full] = _wrap(getattr(module, full), result, full)
            if name == "pc_monte_carlo":
                out[full].__doc__ = MONTE_CARLO_DOC
    return out
