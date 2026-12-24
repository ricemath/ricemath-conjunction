# Copyright (c) 2026 Kevin J. Rice
"""Error classes for the status codes of the C library."""

import enum

from . import _native
from ._native import Detail


class Kind(enum.IntEnum):
    """The kind in the low byte of a status code."""

    INVALID_INPUT = 1
    NO_VALUE = 2
    NO_CONVERGENCE = 3
    NULL_POINTER = 4
    PANIC = 5
    UNKNOWN_ERROR = 6
    UNAVAILABLE = 7


_NUMBERS = (
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
)


class ConjunctionError(Exception):
    """A failed call; the fields come from the status code and the detail struct."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Read the status and the detail of one call."""
        self.status = status
        self.kind = _native.LIB.rm_conjunction_error_kind(status)
        self.kind_name = _native.LIB.rm_conjunction_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, field in _NUMBERS:
            setattr(self, field, getattr(detail, field) if detail.set & bit else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(ConjunctionError, ValueError):
    """An input is invalid."""


class NoValueError(ConjunctionError, ArithmeticError):
    """The inputs have no value for the function."""


class NoConvergenceError(ConjunctionError, ArithmeticError):
    """A numeric method did not converge."""


class NullPointerError(ConjunctionError, ValueError):
    """A pointer is null."""


class PanicError(ConjunctionError, RuntimeError):
    """The library had an internal error."""


class UnknownError(ConjunctionError, RuntimeError):
    """The status kind is not known."""


class UnavailableError(ConjunctionError, ArithmeticError):
    """No output has a finite linear uncertainty; the detail names the output and the reason."""


class NearLimitWarning(UserWarning):
    """An input interval of plus or minus two standard deviations reaches a limit or a seam."""


_CLASSES = {
    Kind.INVALID_INPUT: InvalidInputError,
    Kind.NO_VALUE: NoValueError,
    Kind.NO_CONVERGENCE: NoConvergenceError,
    Kind.NULL_POINTER: NullPointerError,
    Kind.PANIC: PanicError,
    Kind.UNAVAILABLE: UnavailableError,
}


def check(code: int, detail: Detail) -> None:
    """Raise the class of the kind of `code`; do nothing for code 0."""
    if code == 0:
        return
    kind = _native.LIB.rm_conjunction_error_kind(code)
    raise _CLASSES.get(kind, UnknownError)(code, detail)
