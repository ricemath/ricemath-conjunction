"""Writes docs/uncertainty-scope.md: the scope table and the seams, with mpmath at 50 digits.

Run: python3 -I tools/oracle/uncertainty_scope.py > docs/uncertainty-scope.md

The seams are read from src/ (the file and the line are in the table). The step and the slopes are
calculated here with mpmath from the mathematical definition of each function. The code under
test is not called (route O of AGENTS.md section 2). Rule of the result: "corner" when the step
is at most 1 % of the std_dev that the caller can expect, else "jump".
"""

import pathlib
import re
from collections.abc import Callable
from typing import Any, TypeAlias

from mpmath import (
    atan2,
    eigsy,
    erf,
    exp,
    gammainc,
    inf,
    matrix,
    mp,
    mpf,
    nsum,
    pi,
    sqrt,
)

# mpmath constructs its numeric class at runtime; it has no static public type.
MPFloat: TypeAlias = Any

mp.dps = 50
D = mpf(10) ** (-40)
H = mpf(10) ** (-20)


def sci(x: MPFloat) -> str:
    """Format six significant digits."""
    return str(mp.nstr(x, 6))


def classify(step: MPFloat, std: MPFloat) -> str:
    """Classify the step against one percent of the expected deviation."""
    return "corner" if abs(step) <= std / 100 else "jump"


def slopes(f: Callable[[MPFloat], MPFloat], x0: MPFloat) -> tuple[MPFloat, MPFloat, MPFloat]:
    """Step across x0 and the one-sided slopes."""
    step = f(x0 + D) - f(x0 - D)
    left = (f(x0) - f(x0 - H)) / H
    right = (f(x0 + H) - f(x0)) / H
    return (step, left, right)


IN = "in scope"
LIMITS = {
    "closest_approach": "finite states; relative speed > 0 (zero gives NoValue)",
    "encounter_frame": (
        "finite states; relative speed > 0; any miss (zero miss uses a fallback axis)"
    ),
    "rtn_frame": "finite state; r and v not parallel",
    "cov_rtn_to_inertial": "finite state; finite covariance",
    "cov_inertial_to_rtn": "finite state; finite covariance",
    "encounter_plane": (
        "finite states; finite covariances; positive combined covariance in the plane"
    ),
    "encounter_plane_rtn": "finite states; finite covariances in RTN",
    "relative_state_rtn": "finite states; r and v of object 1 not parallel",
    "miss_vector_rtn": "finite states; r and v of object 1 not parallel",
    "principal_2d": "sxx >= 0, syy >= 0, sxy finite, sxy^2 <= sxx syy",
    "mahalanobis_2d": "finite fields; sxx > 0, szz > 0, sxx szz - sxz^2 > 0",
    "mahalanobis_3d_tail": (
        "has Rust mahalanobis_3d_tail_u in src/uncertain.rs; finite d >= 0; "
        "analytic first-order slope -sqrt(2/pi) d^2 exp(-d^2/2)"
    ),
    "pc_small_radius": (
        "as mahalanobis_2d; r > 0; not clamped to 1 (the estimate can "
        "exceed 1 when r is not small)"
    ),
    "pc_foster": "as mahalanobis_2d; r > 0; minor standard deviation > 0",
    "pc_chan": "as mahalanobis_2d; r > 0",
    "pc_equal_area_square": "as mahalanobis_2d; r > 0; minor standard deviation > 0",
    "pc_max_small_radius": (
        "as mahalanobis_2d; r > 0; miss distance > 0 (zero gives NoValue)"
    ),
    "pc_orientation_bounds": "as pc_max_small_radius",
    "pc_max_major_axis": "as pc_max_small_radius; miss distance rho > 0",
    "pc_max_orientation_scale": "as pc_max_small_radius; miss distance rho > 0",
    "pc_small_radius_scaled": "as pc_small_radius; scale k > 0",
    "pc_dilution_scales": (
        "as pc_small_radius; 0 < threshold <= pc_max_small_radius (above it: NoValue)"
    ),
    "apsis_gap": "a > 0 and 0 <= e < 1 for both orbits",
    "encounter_duration": "miss >= 0, speed > 0, d > 0",
    "ellipsoid_entry_exit": (
        "finite dr, dv; axes > 0; relative velocity not zero; a miss gives NoValue"
    ),
    "ellipsoid_duration": (
        "finite dr, dv; axes > 0; relative velocity not zero; a miss gives 0"
    ),
    "normal_interval": "lo <= hi, no NaN; infinite ends allowed",
    "normal_centred": "centre finite or not NaN; half >= 0",
    "normal_upper_tail": "x not NaN",
    "normal_upper_quantile": "0 < q < 1",
    "normal_quantile": "0 < p < 1",
}
AUDITED_GAPS = (
    "closest_approach",
    "cov_inertial_to_rtn",
    "cov_rtn_to_inertial",
    "ellipsoid_duration",
    "ellipsoid_entry_exit",
    "encounter_frame",
    "encounter_plane",
    "encounter_plane_rtn",
    "mahalanobis_2d",
    "miss_vector_rtn",
    "relative_state_rtn",
    "rtn_frame",
)
GAP_NOTE = (
    "has Rust _u and _propagate forms in src/uncertain_geometry.rs "
    "and C forms in capi/include/ricemath_conjunction_uncertain.h; "
)
OUT = {
    "pc_monte_carlo": (
        "takes an array of random normals and a 6x6 covariance array (array input)"
    ),
    "apsis_gap_batch": "batch function (arrays in, array out)",
    "encounter_duration_batch": "batch function (arrays in, array out)",
    "batch_kernel": "helper: returns the kernel name, no real input",
    "batch_force_scalar": "helper: switches the batch kernel, no real input",
    "mahalanobis_3d": (
        "the slope needs the derivative of the Cholesky factor of C, which has no finite value "
        "near a singular C; the caller can apply the first-order rule to the plain result"
    ),
    "mahalanobis_3d_combined": "as mahalanobis_3d",
    "mahalanobis_3d_batch": "batch function (arrays in, array out)",
}


def row(
    fn: str,
    where: str,
    src: str,
    values: tuple[MPFloat, MPFloat, MPFloat],
    uncertainty: tuple[str, MPFloat, str],
) -> tuple[str, ...]:
    """Format one seam with its expected uncertainty and classification."""
    step, left, right = values
    std_text, std, note = uncertainty
    return (
        fn,
        where,
        src,
        sci(step),
        sci(left),
        sci(right),
        classify(step, std),
        std_text,
        note,
    )


def gap_seams() -> list[tuple[str, ...]]:
    """Calculate the gap seam rows."""
    rows = []

    def gap(a1: MPFloat, e1: MPFloat, a2: MPFloat, e2: MPFloat) -> MPFloat:
        return max(a1 * (1 - e1), a2 * (1 - e2)) - min(a1 * (1 + e1), a2 * (1 + e2))

    one, e1, e2 = (mpf(1), mpf(1) / 10, mpf(1) / 4)
    a2q = one * (1 - e1) / (1 - e2)
    s, left, right = slopes(lambda a2: gap(one, e1, a2, e2), a2q)
    rows.append(
        row(
            "apsis_gap",
            "q1 = q2 (a2 varied)",
            "src/screen.rs:99-104",
            (s, left, right),
            ("a std_dev of 0.01 (length unit of a)", mpf(1) / 100, ""),
        )
    )
    e2b = mpf(1) / 20
    a2b = one * (1 + e1) / (1 + e2b)
    s, left, right = slopes(lambda a2: gap(one, e1, a2, e2b), a2b)
    rows.append(
        row(
            "apsis_gap",
            "apo1 = apo2 (a2 varied)",
            "src/screen.rs:99-104",
            (s, left, right),
            ("a std_dev of 0.01 (length unit of a)", mpf(1) / 100, ""),
        )
    )
    return rows


def duration_seams() -> list[tuple[str, ...]]:
    """Calculate the duration seam rows."""
    rows = []
    d, v = (mpf(1), mpf(15) / 2)

    def dur(m: MPFloat) -> MPFloat:
        return 2 * sqrt((d - m) * (d + m)) / v if m < d else mpf(0)

    step = dur(d + D) - dur(d - D)
    left = (dur(d - mpf(10) ** (-12)) - dur(d - 2 * mpf(10) ** (-12))) / mpf(10) ** (
        -12
    )
    rows.append(
        row(
            "encounter_duration",
            "miss = d (left slope at d - 1e-12)",
            "src/screen.rs:151",
            (step, left, mpf(0)),
            (
                "a miss std_dev of 0.1 (the slope is unbounded at the seam)",
                mpf(1) / 10,
                (
                    "no finite miss/radius slope at the tangent; "
                    "exact inputs give zero uncertainty; "
                    "interior points near the tangent give near_limit"
                ),
            ),
        )
    )
    return rows


def normal_seams() -> list[tuple[str, ...]]:
    """Calculate the normal seam rows."""
    rows = []

    def mass(h: MPFloat, c: MPFloat | None = None) -> MPFloat:
        if c is None:
            c = mpf(0)
        return (erf((c + h) / sqrt(2)) - erf((c - h) / sqrt(2))) / 2

    s, left, right = slopes(mass, mpf(1) / 8)
    rows.append(
        row(
            "normal_interval / normal_centred",
            "half width h = 1/8 (series to erf)",
            "src/normal.rs:54-63",
            (s, left, right),
            (
                "any std_dev (the value is continuous)",
                mpf(1) / 1000,
                "two formulas for one value; no change of the true function",
            ),
        )
    )
    s, left, right = slopes(lambda h: mass(h, mpf(8)), mpf(1) / 8)
    rows.append(
        row(
            "normal_interval / normal_centred",
            "|c| h = 1 (series to erf), c = 8, h = 1/8",
            "src/normal.rs:54",
            (s, left, right),
            (
                "any std_dev (the value is continuous)",
                mpf(1) / 1000,
                "two formulas for one value",
            ),
        )
    )
    return rows


def chan_seams() -> list[tuple[str, ...]]:
    """Calculate the chan seam rows."""
    rows = []
    y = mpf(1) / 2

    def chan(x: MPFloat) -> MPFloat:
        if x == 0:
            return 1 - exp(-y)
        return nsum(
            lambda m: (
                exp(-x)
                * x**m
                / mp.factorial(m)
                * gammainc(m + 1, 0, y, regularized=True)
            ),
            [0, inf],
        )

    s = chan(mpf(10) ** (-40)) - chan(mpf(0))
    left = right = (chan((mpf(10) ** (-10)) ** 2 / 2) - chan(mpf(0))) / mpf(10) ** (-10)
    rows.append(
        row(
            "pc_chan",
            "Mahalanobis distance d = 0 (x = 0)",
            "src/chan.rs:92",
            (s, left, right),
            (
                "a Pc std_dev of 1e-3 of the value",
                mpf(1) / 1000,
                "slope in d, not in x",
            ),
        )
    )
    return rows


def principal_seams() -> list[tuple[str, ...]]:
    """Calculate the principal seam rows."""
    rows = []

    def major(sxx: MPFloat | int) -> tuple[MPFloat, MPFloat]:
        e, q = eigsy(matrix([[sxx, 0], [0, 1]]))
        i = 0 if e[0] > e[1] else 1
        return (e[i], atan2(q[1, i], q[0, i]) % pi)

    big = mpf(1) + D
    small = mpf(1) - D
    step = major(big)[1] - major(small)[1]
    left = (major(1)[0] - major(1 - H)[0]) / H
    right = (major(1 + H)[0] - major(1)[0]) / H
    rows.append(
        row(
            "principal_2d",
            "sxx = syy with sxy = 0: the angle (rad)",
            "src/gauss2.rs:96-100",
            (abs(step), left, right),
            (
                "an angle std_dev of 0.01 rad",
                mpf(1) / 100,
                "slopes are those of var_major; var_major itself has a corner",
            ),
        )
    )
    return rows


def seams() -> list[tuple[str, ...]]:
    """Calculate all seam rows in table order."""
    return (
        gap_seams()
        + duration_seams()
        + normal_seams()
        + chan_seams()
        + principal_seams()
    )


def function_names() -> list[tuple[str, str]]:
    """Read public function names from the source modules."""
    src = pathlib.Path(__file__).resolve().parents[2] / "src"
    names = []
    for p in sorted(src.glob("*.rs")):
        for line in p.read_text().splitlines():
            m = re.match("pub (?:const )?fn (\\w+)", line)
            if m:
                names.append((m.group(1), p.stem))
    return names


def introduction(w: Callable[[str], None]) -> None:
    """Write the fixed introduction and scope table header."""
    w("# Scope of uncertain numbers")
    w("")
    w(
        "This page lists each public function of the crate. It tells which"
        " function can take a number with an"
    )
    w(
        "uncertainty, which can not, and the places in each function where"
        " the result changes its form."
    )
    w(
        "The page is made by `python3 -I "
        "tools/oracle/uncertainty_scope.py`. Do not edit it by hand."
    )
    w("")
    w("## Rule")
    w("")
    w(
        "- In scope: a function that takes real numbers (`f64` or `f32`) "
        "and returns a number or a small record of"
    )
    w("  numbers.")
    w(
        "- Not in scope: exact and integer functions, functions that take "
        "arrays or callbacks, batch and SIMD"
    )
    w("  functions, and helpers. The reason is in the table.")
    w(
        "- A seam is a place where the formula, a table row, a clamp or a "
        "regime changes. At a seam, the step is the"
    )
    w(
        "  change of the value across the seam. The slopes are the "
        "derivatives on both sides."
    )
    w(
        "- The result is `corner` when the step is at most 1 % of the "
        "std_dev that the caller can expect, and `jump`"
    )
    w("  when it is larger. The std_dev is stated for each row.")
    w("")
    w("## Table of the public functions")
    w("")
    w("| function | scope | limits of the input, or the reason |")
    w("| --- | --- | --- |")


def seam_section(w: Callable[[str], None]) -> None:
    """Write the calculated seams and their domain notes."""
    w("")
    w("## Seams of the functions in scope")
    w("")
    w(
        "Numbers are calculated with mpmath at 50 digits from the "
        "mathematical definition. The step is the value"
    )
    w(
        "on the right minus the value on the left, with a probe of 1e-40. "
        "The slopes use a probe of 1e-20."
    )
    w("")
    w(
        "| function | seam | source | step | slope left | slope right | "
        "result | typical std_dev | note |"
    )
    w("| --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    for r in seams():
        w(
            "| "
            + " | ".join((f"`{r[0]}`" if i == 0 else c for i, c in enumerate(r)))
            + " |"
        )
    w("")
    w(
        "Functions of the table with no row above have one formula over "
        "their whole input limits. Their seams"
    )
    w(
        "are the limits of the input: a bound that returns an error (for "
        "example a zero relative speed in"
    )
    w(
        "`closest_approach`, a zero miss distance in "
        "`pc_max_small_radius`, or a threshold above the maximum in"
    )
    w(
        "`pc_dilution_scales`) is a pole or an end of the domain, and a "
        "caller with an uncertainty must keep the"
    )
    w("whole interval of the input inside the limits.")
    w("")
    w("Other places to know:")
    w("")
    w(
        "- `pc_foster` and `pc_chan` clamp the result with `min(1)` "
        "(`src/foster.rs:316`, `src/chan.rs:112`). The"
    )
    w(
        "  true Pc is at most 1, so the clamp changes the value only by "
        "rounding: step 0, `corner`."
    )
    w("- `pc_small_radius` is not clamped and can exceed 1 when `r` is not small.")
    w(
        "- `closest_approach` and `encounter_frame`: when the miss vector "
        "is zero the code takes a fallback axis"
    )
    w(
        "  (`src/approach.rs:41-48`). The miss is continuous there (a "
        "cone, slopes -1 and +1, a `corner`), but the"
    )
    w("  unit vector `x` of the frame jumps (a `jump` of 2 in its norm).")


def scope_table(names: list[tuple[str, str]], w: Callable[[str], None]) -> None:
    """Validate and write the scope of each public function."""
    seen = set()
    for name, mod in names:
        if name in seen:
            continue
        seen.add(name)
        if name in LIMITS:
            note = GAP_NOTE if name in AUDITED_GAPS else ""
            w(f"| `{name}` | {IN} | {note}{LIMITS[name]} |")
        elif name.endswith("_propagate") and name.removesuffix("_propagate") in LIMITS:
            w(f"| `{name}` | not in scope | already propagates arrays of uncertain inputs |")
        elif name.endswith("_u") and name.removesuffix("_u") in LIMITS:
            w(f"| `{name}` | not in scope | already accepts measured inputs |")
        elif name in OUT:
            w(f"| `{name}` | not in scope | {OUT[name]} |")
        else:
            message = (
                f"function {name} of src/{mod}.rs has no entry in "
                "tools/oracle/uncertainty_scope.py"
            )
            raise SystemExit(message)
    for name in list(LIMITS) + list(OUT):
        if name not in seen:
            message = f"entry {name} has no function in src/"
            raise SystemExit(message)


def main() -> None:
    """Print the scope page from the public functions and independent seam values."""
    out = []
    introduction(out.append)
    scope_table(function_names(), out.append)
    seam_section(out.append)
    print("\n".join(out))


if __name__ == "__main__":
    main()
