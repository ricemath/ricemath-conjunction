"""Writes the fixtures of ricemath-conjunction and their MANIFEST.

Run from the repository root (about 1 to 3 minutes; 4 worker processes):

    nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, or when a row cannot be computed.

Each row holds one scalar result: `variant` is the field name of a struct result (`-` for a
scalar result), `args` the arguments in the order of the signature separated by one space (a
struct argument is spread into its fields in the order of the struct, a 3-vector into its
parts), `error` the expected error (`-`, `NoValue` or `InvalidInput:<name>`), `o` the route O
value, `scale` the condition scale `|o| + sum_i |a_i d o / d a_i|` (the change of `o` under a
relative rounding of each argument), `k` the tolerance factor, and `x` the route X value (`-`
when there is none). A result `y` passes route O when `|y - o| <= k eps scale` (`eps` of the
type of the file).
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import multiprocessing
import pathlib
import platform
import sys
from dataclasses import dataclass, field
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
import scipy

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fm = importlib.import_module("formulas")

if TYPE_CHECKING:
    from collections.abc import Callable

VERSION = "1.0"
DPS = 60
SCALE_DPS = 40
DELTA = mp.mpf(10) ** -12
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
COLUMNS = ["function", "variant", "args", "error", "o", "scale", "k", "x"]
TINY = {False: 1e-290, True: 1e-30}
INF = float("inf")
NAN = float("nan")
BAD = {
    "finite": [NAN, INF, -INF],
    "gt0": [0.0, -1.0, NAN, INF],
    "ge0": [-1.0, NAN, INF],
    "e_ell": [1.0, -0.5, NAN, INF],
    "notnan": [NAN],
}
WRAPPED = {"principal_2d": "angle"}


def rule_ok(rule: str, v: float) -> bool:
    """Whether v passes the input rule."""
    if rule == "notnan":
        return not math.isnan(v)
    if not math.isfinite(v):
        return False
    return {
        "finite": True,
        "gt0": v > 0,
        "ge0": v >= 0,
        "e_ell": 0 <= v < 1,
    }[rule]


@dataclass
class Fn:
    """One public function: its arguments, routes and cases."""

    name: str
    args: list[tuple[str, str]]  # (error name, rule), in the order of the signature
    fields: list[str]
    o: Callable[..., object]
    s: Callable[..., object] | None
    x: Callable[..., object] | None
    k: int
    cases: list[list[float]]
    defaults: list[float]
    s_tol: float = 1e-30
    after: dict[int, Callable[[list[float], type], str | None]] = field(default_factory=dict)
    extra_errors: list[list[float]] = field(default_factory=list)


class Typ:
    """A float type of a fixture file."""

    def __init__(self, dtype: type) -> None:
        """Set the limits of the type."""
        self.dtype = dtype
        self.max = float(np.finfo(dtype).max)
        self.f32 = dtype is np.float32

    def r(self, v: float) -> float:
        """Return the input rounded to the type, as an exact float64."""
        with np.errstate(over="ignore"):
            return float(self.dtype(v))


def as_dict(fields: list[str], out: object) -> dict:
    """Return a scalar result as {field: value}."""
    return out if isinstance(out, dict) else {fields[0]: out}


def text(v: float | None) -> str:
    """Shortest round-trip text of a float64, or `-`."""
    return "-" if v is None else repr(float(v))


def first_bad(fn: Fn, a: list[float], dtype: type) -> str | None:
    """Return the error name of the first argument that fails its rule (in check order)."""
    for i, (ename, rule) in enumerate(fn.args):
        if not rule_ok(rule, a[i]):
            return ename
        rel = fn.after.get(i)
        if rel is not None:
            bad = rel(a, dtype)
            if bad is not None:
                return bad
    return None


def scales(fn: Fn, mpa: list, o: dict) -> dict:
    """|o| + sum_i |a_i d o / d a_i| by central differences of route O."""
    s = {f: abs(v) for f, v in o.items()}
    with mp.workdps(SCALE_DPS):
        for i, ai in enumerate(mpa):
            if ai == 0 or not mp.isfinite(ai):
                continue
            outs = []
            for sign in (1, -1):
                b = list(mpa)
                b[i] = ai * (1 + sign * DELTA)
                try:
                    outs.append(as_dict(fn.fields, fn.o(*b)))
                except (fm.NoValueError, ValueError, ZeroDivisionError):
                    outs.append(None)
            lo, hi = outs[1], outs[0]
            width = 2 * DELTA
            if lo is None or hi is None:
                lo, hi, width = (o, hi, DELTA) if lo is None else (lo, o, DELTA)
            if lo is None or hi is None:
                continue
            for f in o:
                s[f] += abs(hi[f] - lo[f]) / width
    return s


def s_check(fn: Fn, mpa: list, o: dict, scale: dict) -> mp.mpf | None:
    """Route S must agree with route O; returns the largest |o - s| / scale."""
    if fn.s is None:
        return None
    with mp.workdps(DPS + 10):
        try:
            s = fn.s(*mpa)
        except fm.NoValueError:
            return None
    if s is None:
        return None
    s = as_dict(fn.fields, s)
    worst = mp.mpf(0)
    floor = mp.mpf(10) ** -40 * max([mp.mpf(1)] + [abs(v) for v in mpa if mp.isfinite(v)])
    for f in fn.fields:
        d = abs(o[f] - s[f]) / max(scale[f], floor)
        if d > fn.s_tol:
            msg = f"{fn.name} {f} {[float(v) for v in mpa]}: routes O and S differ: {o[f]} {s[f]}"
            raise SystemExit(msg)
        worst = max(worst, d)
    return worst


def x_values(fn: Fn, a: list[float]) -> dict | None:
    """Route X values (float64), or None."""
    if fn.x is None:
        return None
    try:
        with np.errstate(all="ignore"):
            x = fn.x(*a)
    except (ValueError, ZeroDivisionError, OverflowError, np.linalg.LinAlgError):
        return None
    if x is None:
        return None
    out = as_dict(fn.fields, x)
    return {f: v for f, v in out.items() if v is not None and math.isfinite(v)}


def row(fn: Fn, variant: str, a: list[float], error: str, rest: list[str] | None = None) -> list:
    """One fixture row."""
    tail = rest if rest is not None else ["-", "-", "-", "-"]
    return [fn.name, variant, " ".join(text(v) for v in a), error, *tail]


def case_rows(fn: Fn, raw: list[float], *, f32: bool) -> dict:
    """All rows of one case: the input error, NoValue, or one row per field."""
    typ = Typ(np.float32 if f32 else np.float64)
    a = [typ.r(v) for v in raw]
    first = fn.fields[0] if len(fn.fields) > 1 else "-"
    out: dict = {"rows": [], "s": None, "dropped": 0, "left_out": 0}
    bad = first_bad(fn, a, typ.dtype)
    if bad is not None:
        out["rows"].append(row(fn, first, a, f"InvalidInput:{bad}"))
        return out
    mp.mp.dps = DPS
    mpa = [mp.mpf(v) for v in a]
    try:
        o = as_dict(fn.fields, fn.o(*mpa))
    except fm.NoValueError:
        out["rows"].append(row(fn, first, a, "NoValue"))
        return out
    if any(abs(v) > typ.max for v in o.values()):
        out["rows"].append(row(fn, first, a, "NoValue"))
        return out
    if any(v != 0 and abs(v) < TINY[f32] for v in o.values()):
        out["left_out"] = 1
        return out
    wrapped = WRAPPED.get(fn.name)
    if wrapped is not None and a[1] != 0 and abs(abs(o[wrapped]) - mp.pi / 2) < mp.mpf(10) ** -6:
        out["left_out"] = 1
        return out
    scale = scales(fn, mpa, o)
    if any(s > typ.max for s in scale.values()):
        out["left_out"] = 1
        return out
    if not f32:
        out["s"] = s_check(fn, mpa, o, scale)
    x = x_values(fn, a)
    for f in fn.fields:
        xv = x.get(f) if x else None
        if xv is not None and not (abs(mp.mpf(xv) - o[f]) <= mp.mpf(10) ** -6 * scale[f]):
            out["dropped"] += 1
            xv = None
        variant = f if len(fn.fields) > 1 else "-"
        rest = [text(o[f]), text(scale[f]), str(fn.k), text(xv)]
        out["rows"].append(row(fn, variant, a, "-", rest))
    return out


# ---------------------------------------------------------------- functions and cases

STATES = [  # r1 v1 r2 v2
    [7000.0, 0.0, 0.0, 0.0, 7.5, 0.0, 7000.1, 0.5, -0.2, 0.0, -7.4, 0.3],
    [6778.137, 12.5, -3.25, 0.1, 7.6, 1.2, 6778.2, 11.9, -3.0, -0.05, 1.2, 7.55],
    [
        -4.2e6,
        3.1e6,
        4.4e6,
        -5100.0,
        -2300.0,
        -3300.0,
        -4.2e6 + 350.0,
        3.1e6 - 80.0,
        4.4e6 + 12.0,
        4100.0,
        5200.0,
        -1800.0,
    ],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1e4, 1e-3, 0.0, -7.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 0.0, -1.0, 0.0, 0.0],
    [1.0, 2.0, 3.0, 1.0, 0.0, 0.0, 1.0, 2.0, 3.0, 0.0, 1.0, 1.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 1.0, -1.0, 3.0, 0.5, 0.25],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1e-12, 0.0, -1.0, 0.0, 0.0],
    [4.2164e7, 0.0, 0.0, 0.0, 3074.66, 0.0, 4.2164e7 + 25.0, -4.0, 9.0, 0.0, 3074.0, 1.5],
    [7000.0, 1.0, 2.0, 0.0, 7.5, 0.0, 7000.5, 1.2, 1.9, 1e-6, 7.5, -2e-6],
    [100.0, 200.0, 300.0, 1.0, 2.0, 3.0, 101.0, 199.0, 300.5, 1.0, 2.0, 3.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, -2.0],
    [6500.0, -1200.0, 300.0, 1.1, 6.9, -2.3, 6499.0, -1201.5, 299.0, -6.8, 1.2, 2.4],
]
STATE_DEFAULT = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.5, 0.0, -1.0, 0.0, 0.0]
COV = [
    [0.01, 0.002, -0.001, 0.04, 0.003, 0.0025],
    [1e-4, 0.0, 0.0, 1e-4, 0.0, 1e-4],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    [1e4, 2e3, -500.0, 9e4, 1.5e3, 2.5e3],
    [4.0, -1.0, 0.5, 1.0, 0.2, 0.25],
]
PAIRS = [
    (0, 0, 1),
    (1, 1, 2),
    (2, 3, 3),
    (3, 4, 1),
    (4, 1, 0),
    (5, 0, 4),
    (6, 4, 2),
    (8, 3, 2),
    (9, 0, 0),
    (12, 4, 4),
    (7, 1, 1),
    (11, 0, 2),
]
ENC = [  # xm zm sxx sxz szz r
    [0.5, 0.0, 1.0, 0.0, 1.0, 0.3],
    [3.0, 0.0, 1.0, 0.0, 0.25, 0.2],
    [30.0, 0.0, 1.0, 0.0, 1.0, 0.01],
    [0.0, 0.0, 1e-4, 0.0, 1e-4, 1.0],
    [0.2, 0.1, 1e-6, 0.0, 1.0, 0.5],
    [0.2, 0.1, 0.5, 0.3, 0.4, 0.05],
    [1.0, -2.0, 4.0, -1.5, 2.0, 0.02],
    [0.0, 0.5, 1.0, 0.999, 1.0, 0.1],
    [0.25, 0.02, 0.04, 0.004, 0.0009, 0.02],
    [150.0, -20.0, 4e4, 4e3, 900.0, 15.0],
    [2.0, 1.0, 1.0, 0.2, 0.5, 1e-4],
    [5.0, 0.0, 1.0, 0.0, 1.0, 2.0],
    [0.0, 0.0, 1.0, 0.0, 1.0, 1.0],
    [10.0, 10.0, 4.0, 0.0, 9.0, 1.0],
    [0.0, 3.0, 1.0, 0.0, 0.01, 0.5],
    [1e-3, 0.0, 1e-6, 0.0, 1e-6, 2e-3],
    [0.3, -0.4, 0.09, -0.05, 0.16, 0.6],
    [8.0, 0.0, 1.0, 0.0, 1.0, 0.5],
]
ENC_DEFAULT = [1.0, 0.5, 1.0, 0.2, 0.5, 0.1]
ENC_ARGS = [("xm", "finite"), ("zm", "finite"), ("sxx", "gt0"), ("sxz", "finite"), ("szz", "gt0")]


def det_positive(a: list[float], dtype: type) -> str | None:
    """Sxx szz - sxz^2 > 0 in the arithmetic of the type (args 2, 3, 4)."""
    sxx, sxz, szz = (dtype(a[i]) for i in (2, 3, 4))
    with np.errstate(all="ignore"):
        return None if sxx * szz - sxz * sxz > 0 else "sxz"


def psd_2(a: list[float], dtype: type) -> str | None:
    """sxy^2 <= sxx syy in the arithmetic of the type (args 0, 1, 2)."""
    sxx, sxy, syy = (dtype(a[i]) for i in (0, 1, 2))
    with np.errstate(all="ignore"):
        return None if sxy * sxy <= sxx * syy else "sxy"


def cov_ok(name: str, at: int) -> Callable[[list[float], type], str | None]:
    """Return the 2 x 2 minors of a Cov3 (xx xy xz yy yz zz at index at) in the type."""

    def check(a: list[float], dtype: type) -> str | None:
        xx, xy, xz, yy, yz, zz = (dtype(v) for v in a[at : at + 6])
        with np.errstate(all="ignore"):
            ok = xy * xy <= xx * yy and xz * xz <= xx * zz and yz * yz <= yy * zz
        return None if ok else name

    return check


def cov_args(name: str) -> list[tuple[str, str]]:
    """Return the six fields of a Cov3."""
    return [(name, r) for r in ("ge0", "finite", "finite", "ge0", "finite", "ge0")]


def enc_fn(name: str, fields: list[str], k: int, *, r: bool = True, **kw: object) -> Fn:
    """Return a function of an Encounter (and the radius r)."""
    args = ENC_ARGS + ([("r", "gt0")] if r else [])
    cases = ENC if r else [c[:5] for c in ENC]
    defaults = ENC_DEFAULT if r else ENC_DEFAULT[:5]
    n = len(args)
    extra = [[1.0, 0.0, 1.0, 1.0, 1.0, 0.1][:n], [1.0, 0.0, 4.0, -3.0, 2.0, 0.1][:n]]
    return Fn(
        name,
        args,
        fields,
        getattr(fm, f"o_{name}"),
        getattr(fm, f"s_{name}"),
        getattr(fm, f"x_{name}"),
        k,
        cases,
        defaults,
        after={4: det_positive},
        extra_errors=extra,
        **kw,  # type: ignore[arg-type]
    )


def build() -> list[Fn]:
    """Every public function of the crate."""
    state_args = [("s1", "finite")] * 6 + [("s2", "finite")] * 6
    states = [*STATES, [0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 5.0, 5.0, 5.0, 1.0, 2.0, 3.0]]
    plane_cases = [STATES[i] + COV[j] + COV[k] for i, j, k in PAIRS]
    plane_cases.append(states[-1] + COV[0] + COV[1])
    plane_default = STATE_DEFAULT + COV[1] + COV[1]
    plane_bad = [
        STATE_DEFAULT + [1.0, 2.0, 0.0, 1.0, 0.0, 1.0] + COV[1],
        STATE_DEFAULT + COV[1] + [1.0, 0.0, 0.0, 1.0, 3.0, 1.0],
    ]
    return [
        Fn(
            "closest_approach",
            state_args,
            fm.APPROACH,
            fm.o_closest_approach,
            fm.s_closest_approach,
            fm.x_closest_approach,
            32,
            states,
            STATE_DEFAULT,
        ),
        Fn(
            "encounter_frame",
            state_args,
            fm.FRAME,
            fm.o_encounter_frame,
            fm.s_encounter_frame,
            fm.x_encounter_frame,
            64,
            states,
            STATE_DEFAULT,
        ),
        Fn(
            "principal_2d",
            [("sxx", "ge0"), ("sxy", "finite"), ("syy", "ge0")],
            fm.PRINCIPAL,
            fm.o_principal_2d,
            fm.s_principal_2d,
            fm.x_principal_2d,
            32,
            [
                [1.0, 0.0, 1.0],
                [2.0, 0.0, 1.0],
                [1.0, 0.0, 2.0],
                [1.0, 0.5, 1.0],
                [1.0, -0.5, 1.0],
                [3.0, 1.0, 2.0],
                [1.0, 1e-11, 1e-20],
                [1.0, 2.0, 4.0],
                [1.0, 1e-9, 1.0 + 1e-9],
                [0.25, -0.009, 4e-4],
                [4e12, 1.5e12, 9e11],
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                [1e-6, 3e-7, 2e-6],
                [0.5, 0.5 - 1e-12, 0.5],
                [2.0, -1.0, 0.75],
            ],
            [1.0, 0.2, 0.5],
            after={2: psd_2},
            extra_errors=[[1.0, 2.0, 1.0]],
        ),
        enc_fn("mahalanobis_2d", ["-"], 64, r=False),
        enc_fn("pc_small_radius", ["-"], 64),
        Fn(
            "normal_interval",
            [("lo", "notnan"), ("hi", "notnan")],
            ["-"],
            fm.o_normal_interval,
            fm.s_normal_interval,
            fm.x_normal_interval,
            32,
            [
                [-1.0, 1.0],
                [0.0, 1.0],
                [-INF, 0.0],
                [-INF, INF],
                [0.0, INF],
                [5.0, 6.0],
                [30.0, 31.0],
                [-40.0, -38.0],
                [1.0, 1.0 + 1e-10],
                [0.3, 0.4],
                [-0.05, 0.05],
                [10.0, 10.01],
                [7.9, 8.2],
                [-INF, -35.0],
                [2.0, 2.0],
                [-1e-300, 1e-300],
                [1e-8, 2e-8],
                [-3.0, 0.1],
                [-0.2, 2.5],
                [6.0, 6.124],
                [-1.0, -0.876],
                [0.5, INF],
            ],
            [0.0, 1.0],
            after={1: lambda a, _t: None if a[1] >= a[0] else "hi"},
            extra_errors=[[2.0, 1.0], [INF, -INF]],
        ),
        Fn(
            "normal_centred",
            [("centre", "finite"), ("half", "ge0")],
            ["-"],
            fm.o_normal_centred,
            fm.s_normal_centred,
            fm.x_normal_centred,
            32,
            [
                [0.0, 1.0],
                [0.5, 0.25],
                [-2.1443198233816932, 8.566853739155889e-05],
                [30.0, 0.5],
                [-38.0, 1.0],
                [10.005, 0.005],
                [2.0, 0.0],
                [0.0, 1e-300],
                [1.0, 5e-11],
                [-6.0, 0.062],
                [0.25, 3.0],
                [-0.7, 0.2],
                [5.5, 0.5],
                [0.0, 40.0],
                [1e-8, 2e-8],
            ],
            [0.0, 1.0],
        ),
        Fn(
            "encounter_plane",
            state_args + cov_args("c1") + cov_args("c2"),
            fm.ENCOUNTER,
            fm.o_encounter_plane,
            fm.s_encounter_plane,
            fm.x_encounter_plane,
            128,
            plane_cases,
            plane_default,
            after={17: cov_ok("c1", 12), 23: cov_ok("c2", 18)},
            extra_errors=[*plane_bad, STATE_DEFAULT[:9] + [0.0, 0.0, 0.0] + COV[1] + COV[1]],
        ),
        enc_fn("pc_foster", ["-"], 256, s_tol=1e-25),
        enc_fn("pc_chan", ["-"], 128, s_tol=1e-25),
        enc_fn("pc_max_small_radius", fm.PC_MAX, 64, s_tol=1e-25),
        enc_fn("pc_equal_area_square", ["-"], 128, s_tol=1e-25),
        Fn(
            "apsis_gap",
            [("a1", "gt0"), ("e1", "e_ell"), ("a2", "gt0"), ("e2", "e_ell")],
            ["-"],
            fm.o_apsis_gap,
            fm.s_apsis_gap,
            fm.x_apsis_gap,
            32,
            [
                [7000.0, 0.001, 7100.0, 0.01],
                [7000.0, 0.0, 7000.0, 0.0],
                [42164.0, 0.0002, 26560.0, 0.7],
                [6678.0, 0.0, 6678.001, 1e-7],
                [1.0, 0.5, 3.0, 0.2],
                [1e7, 0.9, 2e7, 0.99],
                [26560.0, 0.01, 7000.0, 0.001],
                [1.0, 1.0 - 2.0**-30, 1.0, 0.0],
            ],
            [7000.0, 0.001, 7100.0, 0.01],
        ),
        Fn(
            "encounter_duration",
            [("miss", "ge0"), ("speed", "gt0"), ("d", "gt0")],
            ["-"],
            fm.o_encounter_duration,
            fm.s_encounter_duration,
            fm.x_encounter_duration,
            32,
            [
                [0.0, 7.0, 1.0],
                [0.5, 14.0, 1.0],
                [1.0, 1.0, 1.0],
                [2.0, 1.0, 1.0],
                [1.0 - 2.0**-30, 10.0, 1.0],
                [0.02, 0.001, 0.05],
                [1e-3, 15000.0, 0.02],
                [0.0, 1e-9, 1e3],
                [3.0, 0.5, 5.0],
            ],
            [0.5, 1.0, 1.0],
        ),
    ]


FNS = build()


def error_cases(fn: Fn) -> list[list[float]]:
    """Return the input error cases: each bad value of each argument, others at the defaults."""
    out = []
    for i, (_, rule) in enumerate(fn.args):
        for bad in BAD[rule]:
            a = list(fn.defaults)
            a[i] = bad
            out.append(a)
    return out + fn.extra_errors


def work(item: tuple[int, int, bool]) -> tuple[int, int, dict]:
    """One case of one function (a worker job); a failure is returned as the text `fail`."""
    i, j, f32 = item
    fn = FNS[i]
    cases = fn.cases + error_cases(fn)
    try:
        return i, j, case_rows(fn, cases[j], f32=f32)
    except SystemExit as stop:
        return i, j, {"fail": str(stop)}
    except (ValueError, ZeroDivisionError, ArithmeticError) as err:
        return i, j, {"fail": f"{fn.name} {cases[j]}: {err!r}"}


@dataclass
class Gen:
    """Rows of one fixture file and their counts."""

    rows: list[list] = field(default_factory=list)
    s_rows: int = 0
    s_worst: mp.mpf = field(default_factory=lambda: mp.mpf(0))
    x_dropped: int = 0
    left_out: int = 0
    counts: dict[str, list[int]] = field(default_factory=dict)


def generate(pool: multiprocessing.pool.Pool, *, f32: bool) -> Gen:
    """All rows of one type, in the order of FNS and their cases."""
    items = [
        (i, j, f32) for i, fn in enumerate(FNS) for j in range(len(fn.cases) + len(error_cases(fn)))
    ]
    results = sorted(pool.map(work, items, chunksize=1), key=lambda t: (t[0], t[1]))
    fails = [out["fail"] for _, _, out in results if "fail" in out]
    if fails:
        raise SystemExit("\n".join(fails))
    g = Gen()
    for i, _j, out in results:
        name = FNS[i].name
        c = g.counts.setdefault(name, [0, 0])
        for r in out["rows"]:
            g.rows.append(r)
            c[0] += 1
            c[1] += r[3] != "-"
        g.x_dropped += out["dropped"]
        g.left_out += out["left_out"]
        if out["s"] is not None:
            g.s_rows += 1
            g.s_worst = max(g.s_worst, out["s"])
    return g


def header(g: Gen, date: str, *, f32: bool) -> list[str]:
    """Return the header lines of a fixture file."""
    eps = "2^-23" if f32 else "2^-52"
    return [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; "
            f"python {platform.python_version()}, mpmath {mp.__version__}, "
            f"numpy {np.__version__}, scipy {scipy.__version__}; date {date}"
        ),
        (
            f"# type: {'f32' if f32 else 'f64'}; eps = {eps}; route O at {DPS} digits; "
            "inputs rounded to the type (shortest round-trip text), separated by one space"
        ),
        (
            "# route O: |y - o| <= k * eps * scale; scale = |o| + sum_i |a_i do/da_i| "
            f"(central differences of route O at {SCALE_DPS} digits, relative step 1e-12); "
            "a row with scale 0 must give o exactly"
        ),
        (
            "# route X: |y - x| <= k * eps * scale + |x - o| where x is given (x farther "
            f"than 1e-6 scale from o is dropped: {g.x_dropped} values dropped)"
        ),
        (
            f"# route S (f64 inputs only): {g.s_rows} cases, largest |o - s| / scale = "
            f"{mp.nstr(g.s_worst, 3)}"
        ),
        (
            "# cases left out (a result below 1e-290 in f64 or 1e-30 in f32, an angle within "
            f"1e-6 of +-pi/2, or a scale above the largest value of the type): {g.left_out}"
        ),
        "# error: InvalidInput:<name> (the first input that fails its check) or NoValue",
    ]


def main() -> None:
    """Write both fixture files and the MANIFEST."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--jobs", type=int, default=4)
    args = ap.parse_args()
    mp.mp.dps = DPS
    FIX.mkdir(parents=True, exist_ok=True)
    manifest = ["# sha256 rows path (written by tools/oracle/gen_fixtures.py)"]
    summary = []
    with multiprocessing.get_context("fork").Pool(args.jobs) as pool:
        for f32, name in ((False, "values.tsv"), (True, "values_f32.tsv")):
            g = generate(pool, f32=f32)
            lines = [*header(g, args.date, f32=f32), "\t".join(COLUMNS)]
            lines += ["\t".join(r) for r in g.rows]
            data = ("\n".join(lines) + "\n").encode()
            (FIX / name).write_bytes(data)
            digest = hashlib.sha256(data).hexdigest()
            manifest.append(f"{digest} {len(g.rows)} tests/fixtures/{name}")
            summary.append((name, g))
    for rel in ("tools/oracle/formulas.py", "tools/oracle/gen_fixtures.py"):
        data = (ROOT / rel).read_bytes()
        manifest.append(f"{hashlib.sha256(data).hexdigest()} 0 {rel}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")
    for name, g in summary:
        print(f"{name}: {len(g.rows)} rows; S cases {g.s_rows}, worst {mp.nstr(g.s_worst, 3)}")
        for fn, (n, e) in g.counts.items():
            print(f"  {fn} {n} {e}")


if __name__ == "__main__":
    main()
