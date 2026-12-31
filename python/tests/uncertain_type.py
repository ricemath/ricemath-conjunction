# Copyright (c) 2026 Kevin J. Rice
"""An offline test type: a linear uncertain number that keeps its shared sources.

Each number holds its nominal value and its derivatives with respect to independent unit-variance
sources, so two numbers made from the same source are correlated and a difference of them has the
combined derivative.
"""

import itertools
import math
import typing

_IDS = itertools.count()


class Lin:
    """A number with a nominal value and derivatives with respect to unit-variance sources."""

    def __init__(self, nominal: float, derivs: dict[int, float]) -> None:
        """Keep the nominal value and the derivatives."""
        self.nominal = nominal
        self.derivs = derivs

    @classmethod
    def var(cls, nominal: float, std_dev: float) -> "Lin":
        """Return a new independent source."""
        return cls(nominal, {next(_IDS): std_dev})

    @classmethod
    def linked(cls, nominals: typing.Sequence[float], devs: typing.Sequence[float]) -> list["Lin"]:
        """Numbers that all move with one shared source (correlation one)."""
        source = next(_IDS)
        return [cls(n, {source: s}) for n, s in zip(nominals, devs, strict=True)]

    @property
    def std_dev(self) -> float:
        """The standard deviation from the derivatives."""
        return math.sqrt(sum(d * d for d in self.derivs.values()))

    def covariance(self, other: "Lin") -> float:
        """Return the covariance with another number of this type."""
        return sum(d * other.derivs.get(k, 0.0) for k, d in self.derivs.items())

    def _combine(self, other: object, sign: float) -> "Lin":
        if isinstance(other, Lin):
            keys = self.derivs.keys() | other.derivs.keys()
            derivs = {k: self.derivs.get(k, 0.0) + sign * other.derivs.get(k, 0.0) for k in keys}
            return Lin(self.nominal + sign * other.nominal, derivs)
        return Lin(
            self.nominal + sign * float(typing.cast("typing.SupportsFloat", other)),
            self.derivs.copy(),
        )

    def __add__(self, other: object) -> "Lin":
        """Sum."""
        return self._combine(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: object) -> "Lin":
        """Difference."""
        return self._combine(other, -1.0)

    def __rsub__(self, other: object) -> "Lin":
        """Reversed difference."""
        derivs = {k: -d for k, d in self.derivs.items()}
        return Lin(float(typing.cast("typing.SupportsFloat", other)) - self.nominal, derivs)

    def __mul__(self, factor: float) -> "Lin":
        """Product with a plain number."""
        return Lin(self.nominal * factor, {k: d * factor for k, d in self.derivs.items()})

    __rmul__ = __mul__
