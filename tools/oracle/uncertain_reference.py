"""Generate uncertainty reference rows independently from spec/ defining formulas.

Run: python3 -I tools/oracle/uncertain_reference.py > tests/data/uncertain_reference.tsv
No Rust implementation is read or called. Derivatives use mpmath at 50 digits.
"""

from collections.abc import Callable
from typing import Any

import mpmath as mp

Number = Any


def interval(lo: Number, hi: Number) -> Number:
    """Evaluate normal mass, spec/normal.yaml."""
    return (mp.erf(hi / mp.sqrt(2)) - mp.erf(lo / mp.sqrt(2))) / 2


def centred(centre: Number, half: Number) -> Number:
    """Centred normal mass, spec/normal.yaml."""
    return interval(centre - half, centre + half)


def tail(x: Number) -> Number:
    """Evaluate the normal upper tail, spec/quantile.yaml."""
    return mp.erfc(x / mp.sqrt(2)) / 2


def upper_quantile(q: Number) -> Number:
    """Inverse upper tail from its defining equation, spec/quantile.yaml."""
    return mp.sqrt(2) * mp.erfinv(1 - 2 * q)


def quantile(p: Number) -> Number:
    """Inverse cumulative probability, spec/quantile.yaml."""
    return mp.sqrt(2) * mp.erfinv(2 * p - 1)


def gap(a1: Number, e1: Number, a2: Number, e2: Number) -> Number:
    """Radial gap, spec/screen.yaml."""
    return max(a1 * (1 - e1), a2 * (1 - e2)) - min(a1 * (1 + e1), a2 * (1 + e2))


def duration(miss: Number, speed: Number, radius: Number) -> Number:
    """Duration inside a sphere, spec/screen.yaml."""
    return 2 * mp.sqrt(radius**2 - miss**2) / speed if miss < radius else mp.mpf(0)


def chan(*inputs: Number) -> Number:
    """Chan series, spec/chan.yaml: sum of Poisson(x) weights times P(m + 1, y)."""
    xm, zm, sxx, sxz, szz, r = inputs
    det = sxx * szz - sxz**2
    y = r**2 / (2 * mp.sqrt(det))
    x = (szz * xm**2 - 2 * sxz * xm * zm + sxx * zm**2) / (2 * det)
    return mp.fsum(
        mp.exp(-x) * x**m / mp.factorial(m) * mp.gammainc(m + 1, 0, y, regularized=True)
        for m in range(80)
    )


def small_radius(*inputs: Number) -> Number:
    """Small-radius probability, spec/gauss2.yaml: r^2 / (2 sqrt(det)) exp(-d^2 / 2)."""
    xm, zm, sxx, sxz, szz, r = inputs
    det = sxx * szz - sxz**2
    q = szz * xm**2 - 2 * sxz * xm * zm + sxx * zm**2
    return r**2 / (2 * mp.sqrt(det)) * mp.exp(-q / (2 * det))


def major(sxx: Number, sxy: Number, syy: Number) -> Number:
    """Larger eigenvalue of [[sxx, sxy], [sxy, syy]], spec/gauss2.yaml."""
    return (sxx + syy) / 2 + mp.sqrt(((sxx - syy) / 2) ** 2 + sxy**2)


def emit(name: str, formula: Callable[..., Number], values: str, deviations: str) -> None:
    """Write one independent and one fully correlated row for both API forms."""
    args = tuple(map(mp.mpf, values.split()))
    sigma = tuple(map(mp.mpf, deviations.split()))
    gradient = [mp.diff(formula, args, tuple(int(i == j) for i in range(len(args))))
                for j in range(len(args))]
    for linked in (False, True):
        variance = sum(g * u for g, u in zip(gradient, sigma, strict=True)) ** 2 if linked else sum(
            (g * u) ** 2 for g, u in zip(gradient, sigma, strict=True)
        )
        for suffix in ("u", "propagate"):
            if linked and suffix == "u":
                continue
            fields = [name + "_" + suffix, "linked" if linked else "independent", values,
                      deviations, " ".join(str(mp.nstr(g, 40)) for g in gradient),
                      str(mp.nstr(mp.sqrt(variance), 40)), str(mp.nstr(formula(*args), 40))]
            print("\t".join(fields))


def main() -> None:
    """Write deterministic reference data; generated values are never hand edited."""
    print(f"# Generator: tools/oracle/uncertain_reference.py v1; mpmath {mp.__version__}; dps=50")
    print("# function\tvariant\tvalues\tstd_dev\tgradient\toutput_std_dev\tvalue")
    print("# f64 relative tolerance 1e-9; f32 relative tolerance 2e-6; no absolute tolerance")
    for name, formula, values, deviations in (
        ("normal_interval", interval, "-1 2", "0.001 0.002"),
        ("normal_interval", interval, "8 8.01", "0.0001 0.0002"),
        ("normal_centred", centred, "0.6 0.1", "0.002 0.001"),
        ("normal_centred", centred, "8 0.0000000001", "0.00001 0.000000000001"),
        ("normal_upper_tail", tail, "2", "0.001"),
        ("normal_upper_quantile", upper_quantile, "0.03", "0.0001"),
        ("normal_quantile", quantile, "0.73", "0.0001"),
        ("pc_chan", chan, "1 0.5 4 0.5 2 1.5", "0.01 0.01 0.01 0.001 0.01 0.01"),
        ("pc_small_radius", small_radius, "1 0.5 4 0.5 2 0.3", "0.01 0.01 0.01 0.001 0.01 0.01"),
        ("principal_2d", major, "3 0.5 1", "0.01 0.002 0.01"),
        ("apsis_gap", gap, "2 0.1 3 0.2", "0.001 0.0001 0.002 0.0002"),
        ("encounter_duration", duration, "0.5 2 1", "0.0001 0.0002 0.0001"),
    ):
        emit(name, formula, values, deviations)


if __name__ == "__main__":
    with mp.workdps(50):
        main()
