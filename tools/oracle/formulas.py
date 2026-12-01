"""Reference definitions of ricemath-conjunction: routes O, S and X.

Route O: the defining relation of each function in mpmath (closed forms, or a one-dimensional
quadrature of a closed inner integral), at the working precision of the generator.
Route S: a second, independent mpmath calculation (another construction of the frame, another
order of integration, a quadrature in place of a series, the eigen decomposition of mpmath in
place of the closed form, a numerical maximum in place of the closed maximum).
Route X: numpy or scipy in float64 of the textbook forms: a coarse check only.

No code of the crate is called. The fields of a struct result are returned as a dict.
"""

from __future__ import annotations

import itertools
import math
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
from scipy import integrate, special, stats

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

mpf = mp.mpf
APPROACH = ["t", "miss", "speed"]
FRAME = ["x_x", "x_y", "x_z", "y_x", "y_y", "y_z", "z_x", "z_y", "z_z"]
PRINCIPAL = ["var_major", "var_minor", "angle"]
ENCOUNTER = ["xm", "zm", "sxx", "sxz", "szz"]
PC_MAX = ["pc", "k"]
BREAKS = (-8, -4, -2, -1, 0, 1, 2, 4, 8)


class NoValueError(Exception):
    """The inputs are valid, but the function has no value there."""


# Section: small helpers.


def dot(a: Sequence, b: Sequence) -> mpf:
    """Dot product."""
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a: Sequence, b: Sequence) -> list:
    """Cross product."""
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def norm(a: Sequence) -> mpf:
    """Euclidean norm."""
    return mp.sqrt(dot(a, a))


def relative(a: Sequence) -> tuple[list, list]:
    """Return the relative position and velocity r2 - r1, v2 - v1 of the arguments r1 v1 r2 v2."""
    dr = [a[6 + i] - a[i] for i in range(3)]
    dv = [a[9 + i] - a[3 + i] for i in range(3)]
    return dr, dv


def fallback_x(y: Sequence) -> list:
    """Return the x axis of the frame when the miss vector is zero (design point C6 of PLAN.md)."""
    k = 0
    for j in (1, 2):
        if abs(y[j]) < abs(y[k]):
            k = j
    e = [mpf(0), mpf(0), mpf(0)]
    e[k] = mpf(1)
    x = [e[i] - y[k] * y[i] for i in range(3)]
    n = norm(x)
    return [c / n for c in x]


def frame_dict(x: Sequence, y: Sequence, z: Sequence) -> dict:
    """Fields of a Frame."""
    return dict(zip(FRAME, [*x, *y, *z], strict=True))


def principal(sxx: mpf, sxy: mpf, syy: mpf) -> tuple[mpf, mpf, mpf]:
    """Closed-form eigenvalues (larger first) and the angle of the major axis."""
    m = (sxx + syy) / 2
    hd = (sxx - syy) / 2
    d = mp.sqrt(hd * hd + sxy * sxy)
    l1 = m + d
    l2 = (sxx * syy - sxy * sxy) / l1 if l1 > 0 else mpf(0)
    if sxy != 0:
        return l1, l2, mp.atan2(sxy, hd) / 2
    return l1, l2, (mpf(0) if sxx >= syy else mp.pi / 2)


def eigen(sxx: mpf, sxy: mpf, syy: mpf) -> tuple[mpf, mpf, list]:
    """Eigenvalues (larger first) and the major axis unit vector by mpmath.eigsy."""
    e, q = mp.eigsy(mp.matrix([[sxx, sxy], [sxy, syy]]))
    i, j = (1, 0) if e[1] >= e[0] else (0, 1)
    return e[i], e[j], [q[0, i], q[1, i]]


def rotate(xm: mpf, zm: mpf, angle: mpf) -> tuple[mpf, mpf]:
    """Coordinates of the miss point on the principal axes."""
    c, s = mp.cos(angle), mp.sin(angle)
    return xm * c + zm * s, -xm * s + zm * c


def normal_mass(lo: mpf, hi: mpf) -> mpf:
    """Phi(hi) - Phi(lo) without cancellation (erfc in the tails)."""
    r = 1 / mp.sqrt(2)
    if lo >= 0:
        return (mp.erfc(lo * r) - mp.erfc(hi * r)) / 2
    if hi <= 0:
        return (mp.erfc(-hi * r) - mp.erfc(-lo * r)) / 2
    return (mp.erf(hi * r) - mp.erf(lo * r)) / 2


def scaled_quad(f: Callable[[mpf], mpf], points: list) -> mpf:
    """mpmath.quad of f over the sorted points, with f scaled to a peak of about 1.

    mpmath.quad works with an absolute error target, so an integrand of size 1e-200 needs the
    scale; the largest value at the points and at the midpoints is the scale.
    """
    pts = sorted(set(points))
    probe = pts + [(a + b) / 2 for a, b in itertools.pairwise(pts)]
    top = max(abs(f(t)) for t in probe)
    if top == 0:
        top = mpf(1)
    return top * mp.quad(lambda t: f(t) / top, pts)


def mahalanobis_sq(xm: mpf, zm: mpf, sxx: mpf, sxz: mpf, szz: mpf) -> mpf:
    """m^T C^-1 m by the matrix inverse of mpmath."""
    c = mp.matrix([[sxx, sxz], [sxz, szz]])
    m = mp.matrix([xm, zm])
    return (m.T * mp.inverse(c) * m)[0]


# Section: closest approach and the encounter frame (seed).


def o_closest_approach(*a: mpf) -> dict:
    """Linear relative motion: time and distance of the closest approach, relative speed."""
    dr, dv = relative(a)
    w = dot(dv, dv)
    if w == 0:
        raise NoValueError
    t = -dot(dr, dv) / w
    miss = norm([dr[i] + t * dv[i] for i in range(3)])
    return {"t": t, "miss": miss, "speed": mp.sqrt(w)}


def s_closest_approach(*a: mpf) -> dict:
    """Root of the derivative of the squared distance; the miss distance by the cross product."""
    dr, dv = relative(a)
    w = dot(dv, dv)
    if w == 0:
        raise NoValueError
    t = mp.findroot(
        lambda t: dot([dr[i] + t * dv[i] for i in range(3)], dv),
        (mpf(0), mpf(1)),
        solver="secant",
        verify=False,
    )
    return {"t": t, "miss": norm(cross(dr, dv)) / mp.sqrt(w), "speed": norm(dv)}


def x_closest_approach(*a: float) -> dict:
    """Numpy float64 of the textbook forms."""
    v = np.array(a)
    dr, dv = v[6:9] - v[0:3], v[9:12] - v[3:6]
    t = -float(dr @ dv) / float(dv @ dv)
    return {
        "t": t,
        "miss": float(np.linalg.norm(dr + t * dv)),
        "speed": float(np.linalg.norm(dv)),
    }


def o_encounter_frame(*a: mpf) -> dict:
    """Y along the relative velocity, z along r x v, x = y x z (fallback when r x v = 0)."""
    dr, dv = relative(a)
    sp = norm(dv)
    if sp == 0:
        raise NoValueError
    y = [c / sp for c in dv]
    n = cross(dr, y)
    if all(c == 0 for c in n):
        x = fallback_x(y)
        z = cross(x, y)
    else:
        nn = norm(n)
        z = [c / nn for c in n]
        x = cross(y, z)
    return frame_dict(x, y, z)


def s_encounter_frame(*a: mpf) -> dict:
    """Gram-Schmidt: x along the miss vector dr - (dr . y) y, then z = x x y."""
    dr, dv = relative(a)
    sp = norm(dv)
    if sp == 0:
        raise NoValueError
    y = [c / sp for c in dv]
    if all(c == 0 for c in cross(dr, dv)):
        x = fallback_x(y)
    else:
        p = dot(dr, y)
        m = [dr[i] - p * y[i] for i in range(3)]
        nm = norm(m)
        x = [c / nm for c in m]
    return frame_dict(x, y, cross(x, y))


def x_encounter_frame(*a: float) -> dict | None:
    """Numpy float64 of the Gram-Schmidt construction (no fallback)."""
    v = np.array(a)
    dr, dv = v[6:9] - v[0:3], v[9:12] - v[3:6]
    y = dv / np.linalg.norm(dv)
    m = dr - (dr @ y) * y
    nm = np.linalg.norm(m)
    if nm == 0:
        return None
    x = m / nm
    z = np.cross(x, y)
    return frame_dict([float(c) for c in x], [float(c) for c in y], [float(c) for c in z])


# Section: the two-dimensional Gaussian (seed).


def o_principal_2d(sxx: mpf, sxy: mpf, syy: mpf) -> dict:
    """Closed-form eigenvalues and angle."""
    l1, l2, angle = principal(sxx, sxy, syy)
    return {"var_major": l1, "var_minor": l2, "angle": angle}


def s_principal_2d(sxx: mpf, sxy: mpf, syy: mpf) -> dict:
    """mpmath.eigsy; the angle of the eigenvector folded into (-pi/2, pi/2]."""
    l1, l2, v = eigen(sxx, sxy, syy)
    if sxy == 0:
        angle = mpf(0) if sxx >= syy else mp.pi / 2
    else:
        angle = mp.atan2(v[1], v[0])
        if angle > mp.pi / 2:
            angle -= mp.pi
        if angle <= -mp.pi / 2:
            angle += mp.pi
    return {"var_major": l1, "var_minor": l2, "angle": angle}


def x_principal_2d(sxx: float, sxy: float, syy: float) -> dict:
    """numpy.linalg.eigh and the textbook angle atan2(2 sxy, sxx - syy) / 2."""
    e = np.linalg.eigvalsh(np.array([[sxx, sxy], [sxy, syy]]))
    return {
        "var_major": float(e[1]),
        "var_minor": float(e[0]),
        "angle": math.atan2(2 * sxy, sxx - syy) / 2,
    }


def o_mahalanobis_2d(xm: mpf, zm: mpf, sxx: mpf, sxz: mpf, szz: mpf) -> mpf:
    """sqrt(m^T C^-1 m)."""
    return mp.sqrt(mahalanobis_sq(xm, zm, sxx, sxz, szz))


def s_mahalanobis_2d(xm: mpf, zm: mpf, sxx: mpf, sxz: mpf, szz: mpf) -> mpf:
    """Return the sum of the squared coordinates on the principal axes over the eigenvalues."""
    l1, l2, v = eigen(sxx, sxz, szz)
    p = xm * v[0] + zm * v[1]
    q = -xm * v[1] + zm * v[0]
    return mp.sqrt(p * p / l1 + q * q / l2)


def x_mahalanobis_2d(xm: float, zm: float, sxx: float, sxz: float, szz: float) -> float:
    """Numpy solve."""
    m = np.array([xm, zm])
    return math.sqrt(float(m @ np.linalg.solve(np.array([[sxx, sxz], [sxz, szz]]), m)))


def o_pc_small_radius(xm: mpf, zm: mpf, sxx: mpf, sxz: mpf, szz: mpf, r: mpf) -> mpf:
    """r^2 / (2 sqrt(det C)) exp(-m^T C^-1 m / 2)."""
    det = sxx * szz - sxz * sxz
    return r * r / (2 * mp.sqrt(det)) * mp.exp(-mahalanobis_sq(xm, zm, sxx, sxz, szz) / 2)


def s_pc_small_radius(xm: mpf, zm: mpf, sxx: mpf, sxz: mpf, szz: mpf, r: mpf) -> mpf:
    """Pi r^2 times the density at the origin, on the principal axes of mpmath.eigsy."""
    l1, l2, v = eigen(sxx, sxz, szz)
    p = xm * v[0] + zm * v[1]
    q = -xm * v[1] + zm * v[0]
    return mp.pi * r * r * mp.npdf(p, 0, mp.sqrt(l1)) * mp.npdf(q, 0, mp.sqrt(l2))


def x_pc_small_radius(xm: float, zm: float, sxx: float, sxz: float, szz: float, r: float) -> float:
    """Numpy float64 of the closed form."""
    det = sxx * szz - sxz * sxz
    m = np.array([xm, zm])
    v = float(m @ np.linalg.solve(np.array([[sxx, sxz], [sxz, szz]]), m))
    return r * r / (2 * math.sqrt(det)) * math.exp(-v / 2)


# Section: the standard normal mass of an interval (seed).


def o_normal_interval(lo: mpf, hi: mpf) -> mpf:
    """Phi(hi) - Phi(lo) by erf and erfc."""
    if lo == hi:
        return mpf(0)
    return normal_mass(lo, hi)


def s_normal_interval(lo: mpf, hi: mpf) -> mpf | None:
    """mpmath.quad of the density over [lo, hi] (finite bounds only)."""
    if lo == hi or not (mp.isfinite(lo) and mp.isfinite(hi)):
        return None
    c = min(max(mpf(0), lo), hi)
    return scaled_quad(mp.npdf, [lo, c, hi])


def x_normal_interval(lo: float, hi: float) -> float:
    """scipy.special.ndtr(hi) - ndtr(lo)."""
    return float(special.ndtr(hi) - special.ndtr(lo))


def o_normal_centred(c: mpf, h: mpf) -> mpf:
    """Phi(c + h) - Phi(c - h) by erf and erfc."""
    return o_normal_interval(c - h, c + h)


def s_normal_centred(c: mpf, h: mpf) -> mpf | None:
    """mpmath.quad of the density over [-h, h] about c."""
    if h == 0:
        return None
    return scaled_quad(lambda t: mp.npdf(c + t), [-h, min(max(-c, -h), h), h])


def x_normal_centred(c: float, h: float) -> float:
    """scipy.special.ndtr(c + h) - ndtr(c - h)."""
    return float(special.ndtr(c + h) - special.ndtr(c - h))


# Section: encounter plane (row ENCOUNTER-PLANE).


def cov_matrix(c: Sequence) -> mp.matrix:
    """Return the symmetric 3 x 3 matrix of (xx, xy, xz, yy, yz, zz)."""
    xx, xy, xz, yy, yz, zz = c
    return mp.matrix([[xx, xy, xz], [xy, yy, yz], [xz, yz, zz]])


def o_encounter_plane(*a: mpf) -> dict:
    """Frame of o_encounter_frame; quadratic forms x^T C x, x^T C z, z^T C z of C = C1 + C2."""
    f = o_encounter_frame(*a[:12])
    x = [f["x_x"], f["x_y"], f["x_z"]]
    z = [f["z_x"], f["z_y"], f["z_z"]]
    dr, dv = relative(a)
    miss = norm(cross(dr, dv)) / norm(dv)
    c = cov_matrix(a[12:18]) + cov_matrix(a[18:24])
    xv, zv = mp.matrix(x), mp.matrix(z)
    return {
        "xm": miss,
        "zm": mpf(0),
        "sxx": (xv.T * c * xv)[0],
        "sxz": (xv.T * c * zv)[0],
        "szz": (zv.T * c * zv)[0],
    }


def s_encounter_plane(*a: mpf) -> dict:
    """Gram-Schmidt frame; the 2 x 3 projection P C1 P^T + P C2 P^T; the miss vector on x, z."""
    f = s_encounter_frame(*a[:12])
    x = [f["x_x"], f["x_y"], f["x_z"]]
    z = [f["z_x"], f["z_y"], f["z_z"]]
    p = mp.matrix([x, z])
    c = p * cov_matrix(a[12:18]) * p.T + p * cov_matrix(a[18:24]) * p.T
    dr, dv = relative(a)
    t = -dot(dr, dv) / dot(dv, dv)
    m = [dr[i] + t * dv[i] for i in range(3)]
    return {"xm": dot(m, x), "zm": dot(m, z), "sxx": c[0, 0], "sxz": c[0, 1], "szz": c[1, 1]}


def x_encounter_plane(*a: float) -> dict | None:
    """Numpy float64 of the Gram-Schmidt construction."""
    f = x_encounter_frame(*a[:12])
    if f is None:
        return None
    x = np.array([f["x_x"], f["x_y"], f["x_z"]])
    z = np.array([f["z_x"], f["z_y"], f["z_z"]])

    def cov(c: Sequence) -> np.ndarray:
        xx, xy, xz, yy, yz, zz = c
        return np.array([[xx, xy, xz], [xy, yy, yz], [xz, yz, zz]])

    c = cov(a[12:18]) + cov(a[18:24])
    v = np.array(a)
    dr, dv = v[6:9] - v[0:3], v[9:12] - v[3:6]
    t = -float(dr @ dv) / float(dv @ dv)
    m = dr + t * dv
    return {
        "xm": float(m @ x),
        "zm": float(m @ z),
        "sxx": float(x @ c @ x),
        "sxz": float(x @ c @ z),
        "szz": float(z @ c @ z),
    }


# Section: probability of collision (rows FOSTER-PC, CHAN-PC, ALFANO-MAX-PC, EQUAL-AREA-SQUARE-PC).


def o_pc_foster(xm: mpf, zm: mpf, sxx: mpf, sxz: mpf, szz: mpf, r: mpf) -> mpf:
    """Return the disk integral on the principal axes.

    A 1-D quadrature in t (p = r sin t) of the density of p times the closed normal mass of the
    chord.
    """
    l1, l2, angle = principal(sxx, sxz, szz)
    s1, s2 = mp.sqrt(l1), mp.sqrt(l2)
    xp, zp = rotate(xm, zm, angle)

    def f(t: mpf) -> mpf:
        h = r * mp.cos(t)
        return h * mp.npdf(r * mp.sin(t), xp, s1) * normal_mass((-h - zp) / s2, (h - zp) / s2)

    pts = [-mp.pi / 2, mp.pi / 2]
    for j in BREAKS:
        q = (xp + j * s1) / r
        if -1 < q < 1:
            pts.append(mp.asin(q))
        q = (abs(zp) + j * s2) / r
        if 0 < q < 1:
            pts.extend([mp.acos(q), -mp.acos(q)])
    return scaled_quad(f, pts)


def s_pc_foster(xm: mpf, zm: mpf, sxx: mpf, sxz: mpf, szz: mpf, r: mpf) -> mpf:
    """Return the disk integral on the input axes: the conditional normal of z given x."""
    sx = mp.sqrt(sxx)
    b = sxz / sxx
    sc = mp.sqrt((sxx * szz - sxz * sxz) / sxx)

    def f(t: mpf) -> mpf:
        x = r * mp.sin(t)
        h = r * mp.cos(t)
        mu = zm + b * (x - xm)
        return h * mp.npdf(x, xm, sx) * normal_mass((-h - mu) / sc, (h - mu) / sc)

    pts = [-mp.pi / 2 + mp.pi * k / 32 for k in range(33)]
    for j in BREAKS:
        q = (xm + j * sx) / r
        if -1 < q < 1:
            pts.append(mp.asin(q))
    return scaled_quad(f, pts)


def x_pc_foster(xm: float, zm: float, sxx: float, sxz: float, szz: float, r: float) -> float:
    """scipy.integrate.quad of the conditional form in float64."""
    sx = math.sqrt(sxx)
    b = sxz / sxx
    sc = math.sqrt((sxx * szz - sxz * sxz) / sxx)

    def f(x: float) -> float:
        h = math.sqrt(max(r * r - x * x, 0.0))
        mu = zm + b * (x - xm)
        mass = special.ndtr((h - mu) / sc) - special.ndtr((-h - mu) / sc)
        return float(stats.norm.pdf(x, xm, sx) * mass)

    return float(integrate.quad(f, -r, r, limit=200)[0])


def o_pc_chan(xm: mpf, zm: mpf, sxx: mpf, sxz: mpf, szz: mpf, r: mpf) -> mpf:
    """sum_m Poisson(m; v/2) P(m + 1, u/2), u = r^2 / sqrt(det C), v = m^T C^-1 m."""
    u = r * r / mp.sqrt(sxx * szz - sxz * sxz)
    v = mahalanobis_sq(xm, zm, sxx, sxz, szz)
    if v == 0:
        return -mp.expm1(-u / 2)
    total = mpf(0)
    m = 0
    while True:
        w = mp.exp(-v / 2 + m * mp.log(v / 2) - mp.loggamma(m + 1))
        term = w * mp.gammainc(m + 1, 0, u / 2, regularized=True)
        total += term
        if m > v and term <= total * mpf(10) ** (-mp.mp.dps - 5):
            return total
        m += 1


def s_pc_chan(xm: mpf, zm: mpf, sxx: mpf, sxz: mpf, szz: mpf, r: mpf) -> mpf:
    """Return the Rice distribution function.

    The integral over rho in [0, sqrt(u)] of rho exp(-(rho^2 + v)/2) I0(rho sqrt(v)).
    """
    u = r * r / mp.sqrt(sxx * szz - sxz * sxz)
    l1, l2, vec = eigen(sxx, sxz, szz)
    p = xm * vec[0] + zm * vec[1]
    q = -xm * vec[1] + zm * vec[0]
    v = p * p / l1 + q * q / l2
    sv = mp.sqrt(v)
    top = mp.sqrt(u)
    pts = [mpf(0), top]
    for j in BREAKS:
        c = sv + j
        if 0 < c < top:
            pts.append(c)
    return scaled_quad(lambda t: t * mp.exp(-(t * t + v) / 2) * mp.besseli(0, t * sv), pts)


def x_pc_chan(xm: float, zm: float, sxx: float, sxz: float, szz: float, r: float) -> float:
    """scipy.stats.ncx2.cdf(u, 2, v) (chi2 when v = 0)."""
    u = r * r / math.sqrt(sxx * szz - sxz * sxz)
    m = np.array([xm, zm])
    v = float(m @ np.linalg.solve(np.array([[sxx, sxz], [sxz, szz]]), m))
    if v == 0:
        return float(stats.chi2.cdf(u, 2))
    return float(stats.ncx2.cdf(u, 2, v))


def o_pc_max_small_radius(xm: mpf, zm: mpf, sxx: mpf, sxz: mpf, szz: mpf, r: mpf) -> dict:
    """Return the maximum over k > 0 of the small-radius Pc of the covariance k^2 C."""
    v = mahalanobis_sq(xm, zm, sxx, sxz, szz)
    if v == 0:
        raise NoValueError
    det = sxx * szz - sxz * sxz
    return {"pc": r * r / (mp.e * v * mp.sqrt(det)), "k": mp.sqrt(v / 2)}


def s_pc_max_small_radius(xm: mpf, zm: mpf, sxx: mpf, sxz: mpf, szz: mpf, r: mpf) -> dict:
    """Root of the derivative of ln Pc(k) in s = ln k by mpmath.findroot, then Pc there."""
    l1, l2, vec = eigen(sxx, sxz, szz)
    p = xm * vec[0] + zm * vec[1]
    q = -xm * vec[1] + zm * vec[0]
    v = p * p / l1 + q * q / l2
    if v == 0:
        raise NoValueError
    s = mp.findroot(lambda s: -2 + v * mp.exp(-2 * s), mp.log(v) / 3)
    k = mp.exp(s)
    pc = r * r / (2 * k * k * mp.sqrt(l1 * l2)) * mp.exp(-v / (2 * k * k))
    return {"pc": pc, "k": k}


def x_pc_max_small_radius(
    xm: float, zm: float, sxx: float, sxz: float, szz: float, r: float
) -> dict:
    """Numpy float64 of the closed form."""
    m = np.array([xm, zm])
    v = float(m @ np.linalg.solve(np.array([[sxx, sxz], [sxz, szz]]), m))
    det = sxx * szz - sxz * sxz
    return {"pc": r * r / (math.e * v * math.sqrt(det)), "k": math.sqrt(v / 2)}


def o_pc_equal_area_square(xm: mpf, zm: mpf, sxx: mpf, sxz: mpf, szz: mpf, r: mpf) -> mpf:
    """Return the square of side r sqrt(pi) on the principal axes: two normal masses."""
    l1, l2, angle = principal(sxx, sxz, szz)
    s1, s2 = mp.sqrt(l1), mp.sqrt(l2)
    xp, zp = rotate(xm, zm, angle)
    a = r * mp.sqrt(mp.pi) / 2
    return normal_mass((-a - xp) / s1, (a - xp) / s1) * normal_mass((-a - zp) / s2, (a - zp) / s2)


def s_pc_equal_area_square(xm: mpf, zm: mpf, sxx: mpf, sxz: mpf, szz: mpf, r: mpf) -> mpf:
    """Two quadratures of the normal density on the axes of mpmath.eigsy."""
    l1, l2, vec = eigen(sxx, sxz, szz)
    p = xm * vec[0] + zm * vec[1]
    q = -xm * vec[1] + zm * vec[0]
    a = r * mp.sqrt(mp.pi) / 2

    def mass(c: mpf, s: mpf) -> mpf:
        lo, hi = -a, a
        mid = min(max(c, lo), hi)
        return scaled_quad(lambda t: mp.npdf(t, c, s), [lo, mid, hi])

    return mass(p, mp.sqrt(l1)) * mass(q, mp.sqrt(l2))


def x_pc_equal_area_square(
    xm: float, zm: float, sxx: float, sxz: float, szz: float, r: float
) -> float:
    """Return the textbook erf form in float64 on the axes of numpy.linalg.eigh."""
    e, q = np.linalg.eigh(np.array([[sxx, sxz], [sxz, szz]]))
    v = q[:, 1]
    p = xm * v[0] + zm * v[1]
    w = -xm * v[1] + zm * v[0]
    a = r * math.sqrt(math.pi) / 2
    s1, s2 = math.sqrt(e[1]), math.sqrt(e[0])
    r2 = math.sqrt(2)
    fx = special.erf((a - p) / (s1 * r2)) - special.erf((-a - p) / (s1 * r2))
    fz = special.erf((a - w) / (s2 * r2)) - special.erf((-a - w) / (s2 * r2))
    return float(fx * fz / 4)


# Section: screening filters (row SCREENING-FILTERS).


def o_apsis_gap(a1: mpf, e1: mpf, a2: mpf, e2: mpf) -> mpf:
    """max(periapsis radii) - min(apoapsis radii)."""
    return max(a1 * (1 - e1), a2 * (1 - e2)) - min(a1 * (1 + e1), a2 * (1 + e2))


def s_apsis_gap(a1: mpf, e1: mpf, a2: mpf, e2: mpf) -> mpf:
    """Return the conic r = a (1 - e^2) / (1 + e cos nu) at nu = 0 and pi."""

    def radius(a: mpf, e: mpf, nu: mpf) -> mpf:
        return a * (1 - e) * (1 + e) / (1 + e * mp.cos(nu))

    q = max(radius(a1, e1, mpf(0)), radius(a2, e2, mpf(0)))
    big_q = min(radius(a1, e1, mp.pi), radius(a2, e2, mp.pi))
    return q - big_q


def x_apsis_gap(a1: float, e1: float, a2: float, e2: float) -> float:
    """float64 of the textbook form."""
    return max(a1 * (1 - e1), a2 * (1 - e2)) - min(a1 * (1 + e1), a2 * (1 + e2))


def o_encounter_duration(miss: mpf, speed: mpf, d: mpf) -> mpf:
    """2 sqrt(d^2 - miss^2) / speed, 0 when miss >= d."""
    if miss >= d:
        return mpf(0)
    return 2 * mp.sqrt((d - miss) * (d + miss)) / speed


def s_encounter_duration(miss: mpf, speed: mpf, d: mpf) -> mpf:
    """Return the two roots of |m + t v|^2 = d^2 by mpmath.polyroots."""
    if miss >= d:
        return mpf(0)
    t1, t2 = mp.polyroots([speed * speed, 0, miss * miss - d * d], extraprec=200)
    return abs(mp.re(t1) - mp.re(t2))


def x_encounter_duration(miss: float, speed: float, d: float) -> float:
    """float64 of the textbook form."""
    if miss >= d:
        return 0.0
    return 2 * math.sqrt(d * d - miss * miss) / speed
