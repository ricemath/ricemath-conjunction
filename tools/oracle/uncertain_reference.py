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


def foster(*inputs: Number) -> Number:
    """Disk probability, spec/foster.yaml: the Gaussian mass in the disk of radius r.

    Chord form: integrate the marginal of x over [-r, r] times the conditional mass of z.
    """
    xm, zm, sxx, sxz, szz, r = inputs
    slope = sxz / sxx
    cvar = szz - sxz**2 / sxx

    def chord(x: Number) -> Number:
        half = mp.sqrt(max(r**2 - x**2, mp.mpf(0)))
        centre = zm + slope * (x - xm)
        scale = mp.sqrt(2 * cvar)
        mass = (mp.erf((centre + half) / scale) - mp.erf((centre - half) / scale)) / 2
        return mp.exp(-((x - xm) ** 2) / (2 * sxx)) / mp.sqrt(2 * mp.pi * sxx) * mass

    return mp.quad(chord, [-r, 0, r])


def small_radius(*inputs: Number) -> Number:
    """Small-radius probability, spec/gauss2.yaml: r^2 / (2 sqrt(det)) exp(-d^2 / 2)."""
    xm, zm, sxx, sxz, szz, r = inputs
    det = sxx * szz - sxz**2
    q = szz * xm**2 - 2 * sxz * xm * zm + sxx * zm**2
    return r**2 / (2 * mp.sqrt(det)) * mp.exp(-q / (2 * det))


def major(sxx: Number, sxy: Number, syy: Number) -> Number:
    """Larger eigenvalue of [[sxx, sxy], [sxy, syy]], spec/gauss2.yaml."""
    return (sxx + syy) / 2 + mp.sqrt(((sxx - syy) / 2) ** 2 + sxy**2)


def axes(xm: Number, zm: Number, sxx: Number, sxz: Number, szz: Number) -> tuple[Number, ...]:
    """Miss distance and principal standard deviations (spec/pc_shape.yaml): rho, s1, s2."""
    h = (sxx - szz) / 2
    s = mp.sqrt(h**2 + sxz**2)
    return mp.sqrt(xm**2 + zm**2), mp.sqrt((sxx + szz) / 2 + s), mp.sqrt((sxx + szz) / 2 - s)


def square(*inputs: Number) -> Number:
    """Equal-area square probability, spec/square.yaml: the product of the two side masses.

    The principal axes come from mpmath's symmetric eigensolver, not from the crate.
    """
    xm, zm, sxx, sxz, szz, r = inputs
    eigenvalues, vectors = mp.eigsy(mp.matrix([[sxx, sxz], [sxz, szz]]))
    half = r * mp.sqrt(mp.pi) / 2
    total = mp.mpf(1)
    for k in range(2):
        p = vectors[0, k] * xm + vectors[1, k] * zm
        s = mp.sqrt(eigenvalues[k])
        upper, lower = (half - p) / s, (-half - p) / s
        # erfc keeps the far tails: the difference of two erf values at 1 would be lost.
        if upper + lower <= 0:
            side = (mp.erfc(-upper / mp.sqrt(2)) - mp.erfc(-lower / mp.sqrt(2))) / 2
        else:
            side = (mp.erfc(-lower / mp.sqrt(2)) - mp.erfc(-upper / mp.sqrt(2))) / 2
        total *= side
    return total


SIG6 = "0.01 0.01 0.01 0.001 0.01 0.01"


def max_small_radius(which: int) -> Callable[..., Number]:
    """Maximum over the scale k (spec/alfano.yaml): pc = r^2 / (e d^2 sqrt(det))."""

    def f(*inputs: Number) -> Number:
        xm, zm, sxx, sxz, szz, r = inputs
        det = sxx * szz - sxz**2
        d2 = (szz * xm**2 - 2 * sxz * xm * zm + sxx * zm**2) / det
        return (r**2 / (mp.e * d2 * mp.sqrt(det)), mp.sqrt(d2 / 2))[which]

    return f


def major_axis(which: int) -> Callable[..., Number]:
    """Maximum over the major deviation (spec/pc_shape.yaml): pc and scale k."""

    def f(*inputs: Number) -> Number:
        xm, zm, sxx, sxz, szz, r = inputs
        rho, s1, s2 = axes(xm, zm, sxx, sxz, szz)
        return ((r / rho) * (r / s2) / 2 / mp.sqrt(mp.e), rho / s1)[which]

    return f


def orientation_scale(which: int) -> Callable[..., Number]:
    """Maximum over orientation and scale (spec/pc_shape.yaml): pc and scale k."""

    def f(*inputs: Number) -> Number:
        xm, zm, sxx, sxz, szz, r = inputs
        rho, s1, s2 = axes(xm, zm, sxx, sxz, szz)
        return ((r / rho) ** 2 * (s1 / s2) / mp.e, rho / (s1 * mp.sqrt(2)))[which]

    return f


def bounds(which: int) -> Callable[..., Number]:
    """Smallest and largest small-radius Pc over rotations (spec/pc_shape.yaml)."""

    def f(*inputs: Number) -> Number:
        xm, zm, sxx, sxz, szz, r = inputs
        rho, s1, s2 = axes(xm, zm, sxx, sxz, szz)
        t = (rho / s2, rho / s1)[which]
        return (r / s1) * (r / s2) / 2 * mp.exp(-(t**2) / 2)

    return f


def scaled(*inputs: Number) -> Number:
    """Small-radius Pc at covariance k^2 C (spec/pc_dilution.yaml)."""
    xm, zm, sxx, sxz, szz, r, k = inputs
    det = sxx * szz - sxz**2
    q = szz * xm**2 - 2 * sxz * xm * zm + sxx * zm**2
    return (r / k) ** 2 / (2 * mp.sqrt(det)) * mp.exp(-q / (2 * det * k**2))


def dilution(which: int) -> Callable[..., Number]:
    """Return the scale k below or above the maximum where scaled Pc equals the threshold."""

    def f(*inputs: Number) -> Number:
        xm, zm, sxx, sxz, szz, r, t = inputs
        det = sxx * szz - sxz**2
        kmax = mp.sqrt((szz * xm**2 - 2 * sxz * xm * zm + sxx * zm**2) / (2 * det))

        def g(k: Number) -> Number:
            return scaled(xm, zm, sxx, sxz, szz, r, k) - t

        lo, hi = kmax / 2, kmax
        if which:
            lo, hi = kmax, kmax * 2
            while g(hi) > 0:
                hi *= 2
        else:
            while g(lo) > 0:
                lo /= 2
        return mp.findroot(g, (lo, hi), solver="anderson", tol=mp.mpf(10) ** -48, maxsteps=200)

    return f


def emit(
    name: str, formula: Callable[..., Number], values: str, deviations: str, step: Number = None
) -> None:
    """Write one independent and one fully correlated row for both API forms."""
    args = tuple(map(mp.mpf, values.split()))
    sigma = tuple(map(mp.mpf, deviations.split()))
    gradient = [
        mp.diff(formula, args, tuple(int(i == j) for i in range(len(args))), h=step)
        for j in range(len(args))
    ]
    for linked in (False, True):
        variance = (
            sum(g * u for g, u in zip(gradient, sigma, strict=True)) ** 2
            if linked
            else sum((g * u) ** 2 for g, u in zip(gradient, sigma, strict=True))
        )
        for suffix in ("u", "propagate"):
            if linked and suffix == "u":
                continue
            base, _, part = name.partition(":")
            variant = ("linked" if linked else "independent") + ("/" + part if part else "")
            fields = [
                base + "_" + suffix,
                variant,
                values,
                deviations,
                " ".join(str(mp.nstr(g, 40)) for g in gradient),
                str(mp.nstr(mp.sqrt(variance), 40)),
                str(mp.nstr(formula(*args), 40)),
            ]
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
        ("pc_chan", chan, "1 0.5 4 0.5 2 1.5", SIG6),
        ("pc_foster", foster, "1 0.5 4 0.5 2 1.5", SIG6),
        ("pc_small_radius", small_radius, "1 0.5 4 0.5 2 0.3", SIG6),
        ("pc_max_small_radius:pc", max_small_radius(0), "1 0.5 4 0.5 2 0.3", SIG6),
        ("pc_max_small_radius:k", max_small_radius(1), "1 0.5 4 0.5 2 0.3", SIG6),
        ("pc_max_major_axis:pc", major_axis(0), "1 0.5 4 0.5 2 0.3", SIG6),
        ("pc_max_major_axis:k", major_axis(1), "1 0.5 4 0.5 2 0.3", SIG6),
        ("pc_max_orientation_scale:pc", orientation_scale(0), "1 0.5 4 0.5 2 0.3", SIG6),
        ("pc_max_orientation_scale:k", orientation_scale(1), "1 0.5 4 0.5 2 0.3", SIG6),
        ("pc_orientation_bounds:lo", bounds(0), "1 0.5 4 0.5 2 0.3", SIG6),
        ("pc_orientation_bounds:hi", bounds(1), "1 0.5 4 0.5 2 0.3", SIG6),
        (
            "pc_small_radius_scaled",
            scaled,
            "1 0.5 4 0.5 2 0.3 1.5",
            "0.01 0.01 0.01 0.001 0.01 0.01 0.01",
        ),
        (
            "pc_dilution_scales:lo",
            dilution(0),
            "1 0.5 4 0.5 2 0.3 0.01",
            "0.01 0.01 0.01 0.001 0.01 0.01 0.0001",
        ),
        (
            "pc_dilution_scales:hi",
            dilution(1),
            "1 0.5 4 0.5 2 0.3 0.01",
            "0.01 0.01 0.01 0.001 0.01 0.01 0.0001",
        ),
        ("principal_2d", major, "3 0.5 1", "0.01 0.002 0.01"),
        ("apsis_gap", gap, "2 0.1 3 0.2", "0.001 0.0001 0.002 0.0002"),
        ("encounter_duration", duration, "0.5 2 1", "0.0001 0.0002 0.0001"),
        (
            "pc_equal_area_square",
            square,
            "0.01 0.005 0.0004 0.00002 0.0002 0.01",
            "0.001 0.001 0.00001 0.000001 0.00001 0.0001",
        ),
    ):
        step = mp.mpf("1e-12") if name == "pc_foster" else None
        emit(name, formula, values, deviations, step)


if __name__ == "__main__":
    with mp.workdps(50):
        main()
