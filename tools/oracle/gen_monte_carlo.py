"""Independent exact-linear-motion counts and 60-digit confidence bounds.

The known rational sampling factors define the cases; no crate code is called.
Route O minimizes each exact rational quadratic in time, without vector projection.
Route X uses numpy matrix multiplication and float64 closest-time projection.
"""

import argparse
import hashlib
import pathlib
import platform
from fractions import Fraction
from itertools import chain

import mpmath as mp
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parents[2]


def cases() -> list:
    """Binary rational factors include full, singular and correlated state errors."""
    out = []
    for case in range(12):
        factor = [[Fraction(0) for _ in range(6)] for _ in range(6)]
        for i in range(6):
            factor[i][i] = Fraction(1, 2) if case % 3 or i < 3 else Fraction(0)
            for j in range(i):
                if case % 3 == 2:
                    factor[i][j] = Fraction((i + j) % 3 - 1, 8)
        mean = [
            Fraction(case % 4, 2),
            Fraction(0),
            Fraction(0),
            Fraction(0),
            Fraction(2),
            Fraction(0),
        ]
        draws = [
            [Fraction(((k + 1) * (j + 3) + case) % 11 - 5, 2) for j in range(6)]
            for k in range(16)
        ]
        out.append((mean, factor, Fraction(case % 3 + 1, 2), Fraction(1, 16), draws))
    return out


@mp.workdps(60)
def references(
    mean: list, factor: list, radius: Fraction, alpha: Fraction, draws: list
) -> tuple:
    """O uses exact quadratics; X uses an independent vectorized projection."""
    hits = 0
    for z in draws:
        sample = [
            m + sum(a * b for a, b in zip(row, z, strict=True))
            for m, row in zip(mean, factor, strict=True)
        ]
        r, v = sample[:3], sample[3:]
        aa = sum(x * x for x in v)
        bb = sum(x * y for x, y in zip(r, v, strict=True))
        cc = sum(x * x for x in r)
        minimum = cc - bb * bb / aa if aa else cc
        hits += minimum < radius * radius
    sample = np.array(draws, dtype=float) @ np.array(factor, dtype=float).T + np.array(
        mean, dtype=float
    )
    rr, vv = sample[:, :3], sample[:, 3:]
    speed2 = np.sum(vv * vv, axis=1)
    t = np.divide(
        -np.sum(rr * vv, axis=1), speed2, out=np.zeros_like(speed2), where=speed2 != 0
    )
    distances2 = np.sum((rr + t[:, None] * vv) ** 2, axis=1)
    xhits = int(np.sum(distances2 < float(radius * radius)))
    assert hits == xhits, "exact and numpy counts differ"
    n = len(draws)
    p = mp.mpf(hits) / n
    width = mp.sqrt(mp.log(2 / (mp.mpf(alpha.numerator) / alpha.denominator)) / (2 * n))
    xpc = xhits / n
    xwidth = np.sqrt(np.log(2 / float(alpha)) / (2 * n))
    return (
        [hits, p, max(0, p - width), min(1, p + width)],
        [xhits, xpc, max(0, xpc - xwidth), min(1, xpc + xwidth)],
    )


def build(date: str) -> str:
    """Emit shared f32/f64 inputs, exact counts and an a priori 64-eps bound."""
    lines = [
        (
            "# generator: tools/oracle/gen_monte_carlo.py 1.0; "
            f"python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; "
            f"scipy {scipy.__version__}; date {date}"
        ),
        "# O: exact rational quadratic minima and 60-digit interval; X: numpy float64 projection",
        "# args: mean(6) covariance row-major(36) radius alpha normals(6n); all binary rational",
        "# bound: |y-o| <= 64 eps; counts exact; shared inputs valid for f32 and f64",
        "function\tvariant\targs\terror\to\tscale\tk\tx",
    ]
    for mean, factor, radius, alpha, draws in cases():
        cov = [
            [sum(a * b for a, b in zip(row, other, strict=True)) for other in factor]
            for row in factor
        ]
        args = [
            *mean,
            *chain.from_iterable(cov),
            radius,
            alpha,
            *chain.from_iterable(draws),
        ]
        o, x = references(mean, factor, radius, alpha, draws)
        for variant, ov, xv in zip(("hits", "pc", "low", "high"), o, x, strict=True):
            lines.append(
                "\t".join(
                    [
                        "pc_monte_carlo",
                        variant,
                        " ".join(repr(float(a)) for a in args),
                        "-",
                        str(float(ov)),
                        "1",
                        "64",
                        str(float(xv)),
                    ]
                )
            )
    body = "\n".join(lines) + "\n"
    source_digest = hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest()
    body_digest = hashlib.sha256(body.encode("utf-8")).hexdigest()
    return f"# source-sha256: {source_digest}\n# body-sha256: {body_digest}\n" + body


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    text = build(parser.parse_args().date)
    (ROOT / "tests/data/monte_carlo.tsv").write_text(text, encoding="utf-8")
