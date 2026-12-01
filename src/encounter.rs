//! The encounter plane: the miss point and the combined position covariance of two objects in
//! the plane normal to their relative velocity.
//!
//! Row: `ENCOUNTER-PLANE`. Spec: `spec/encounter.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), function `encounter_plane`, variants
//! `xm`, `zm`, `sxx`, `sxz`, `szz`. The 24 arguments are `s1.r`, `s1.v`, `s2.r`, `s2.v` (3
//! parts each), then `c1` and `c2` (fields `xx xy xz yy yz zz`).
//!
//! Inputs, checked first in this order: `s1`, `s2` (`crate::error::check_state`); then `c1`,
//! then `c2`, each field by field in the order `xx xy xz yy yz zz` (each finite; `xx`, `yy`,
//! `zz` at least 0), then its three 2 x 2 principal minors `xy * xy <= xx * yy`,
//! `xz * xz <= xx * zz`, `yz * yz <= yy * zz` (in `T`, in this operation order). Every failure
//! of `c1` is `crate::error::invalid("c1", ..)`, of `c2` `invalid("c2", ..)`. Then a zero
//! relative velocity is `Error::NoValue` (from the seed functions below).
//!
//! Method (design point C9 of `PLAN.md`):
//!
//! 1. `f = crate::approach::encounter_frame(s1, s2)?` and
//!    `miss = crate::approach::closest_approach(s1, s2)?.miss`.
//! 2. `xm = miss`, `zm = 0` (exactly 0: `x` is along the miss vector).
//! 3. `C = c1 + c2` (the objects are independent). For unit vectors `a`, `b` the bilinear form
//!    `a^T C b = sum_i sum_j C_ij a_i b_j`; compute it for `c1` and `c2` separately with the
//!    nine products in the order `i = x, y, z` then `j = x, y, z` and add the two results:
//!    `sxx = x^T C x`, `sxz = x^T C z`, `szz = z^T C z` with `x = f.x`, `z = f.z`.
//! 4. Each result through `crate::error::value`.
//!
//! The tolerance of the rows is `k = 128` times `eps` times the condition scale of the row.

use crate::approach::{closest_approach, encounter_frame};
use crate::error::{Error, check_state, invalid, value};
use crate::float::Float;
use crate::types::{Cov3, Encounter, State};

/// Checks one position covariance: fields in order, then the three 2 x 2 principal minors.
fn check_cov<T: Float>(name: &'static str, c: &Cov3<T>) -> Result<(), Error> {
    let Cov3 {
        xx,
        xy,
        xz,
        yy,
        yz,
        zz,
    } = *c;
    if !(xx.is_finite() && xx >= T::ZERO) {
        return Err(invalid(name, "xx must be finite and at least 0"));
    }
    if !xy.is_finite() {
        return Err(invalid(name, "xy must be finite"));
    }
    if !xz.is_finite() {
        return Err(invalid(name, "xz must be finite"));
    }
    if !(yy.is_finite() && yy >= T::ZERO) {
        return Err(invalid(name, "yy must be finite and at least 0"));
    }
    if !yz.is_finite() {
        return Err(invalid(name, "yz must be finite"));
    }
    if !(zz.is_finite() && zz >= T::ZERO) {
        return Err(invalid(name, "zz must be finite and at least 0"));
    }
    if xy * xy > xx * yy {
        return Err(invalid(name, "the xy minor must be at least 0"));
    }
    if xz * xz > xx * zz {
        return Err(invalid(name, "the xz minor must be at least 0"));
    }
    if yz * yz > yy * zz {
        return Err(invalid(name, "the yz minor must be at least 0"));
    }
    Ok(())
}

/// `a^T C b`: the nine products `a_i C_ij b_j` in the order `i` then `j`.
fn form<T: Float>(c: &Cov3<T>, a: [T; 3], b: [T; 3]) -> T {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    let Cov3 {
        xx,
        xy,
        xz,
        yy,
        yz,
        zz,
    } = *c;
    ax * xx * bx
        + ax * xy * by
        + ax * xz * bz
        + ay * xy * bx
        + ay * yy * by
        + ay * yz * bz
        + az * xz * bx
        + az * yz * by
        + az * zz * bz
}

/// The two quadratic forms of one pair of axes, `c1` then `c2`.
fn project<T: Float>(c1: &Cov3<T>, c2: &Cov3<T>, a: [T; 3], b: [T; 3]) -> T {
    form(c1, a, b) + form(c2, a, b)
}

/// The miss point and the combined position covariance of two objects in the encounter plane.
///
/// `s1` and `s2` are the states at one epoch, and `c1` and `c2` are the position covariances
/// in that frame. The objects are independent, so the combined covariance is `c1 + c2`. With
/// the encounter-frame axes `x` and `z` and the miss distance `miss`:
///
/// ```text
/// xm = miss,  zm = 0,
/// sxx = x^T (c1 + c2) x,  sxz = x^T (c1 + c2) z,  szz = z^T (c1 + c2) z
/// ```
///
/// Each covariance is checked field by field (`xx xy xz yy yz zz`: finite, and `xx`, `yy`,
/// `zz` at least 0), then its three 2 x 2 principal minors. Method in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"s1"` or `"s2"` when a part of that state is not finite; `"c1"` or
/// `"c2"` when a field of that covariance is not finite, a diagonal entry is less than 0, or a
/// 2 x 2 principal minor is less than 0. [`Error::NoValue`] when the relative velocity is zero
/// or a result is not a finite value of the type.
///
/// # Example
///
/// ```
/// use ricemath_conjunction::{Cov3, State};
/// let s1 = State { r: [0.0_f64, 0.0, 0.0], v: [0.0, 0.0, 0.0] };
/// let s2 = State { r: [10.0, 3.0, 0.0], v: [-2.0, 0.0, 0.0] };
/// let c = Cov3 { xx: 1.0, xy: 0.0, xz: 0.0, yy: 1.0, yz: 0.0, zz: 1.0 };
/// let e = ricemath_conjunction::encounter::encounter_plane(s1, s2, c, c).unwrap();
/// assert_eq!((e.xm, e.zm, e.sxx, e.sxz, e.szz), (3.0, 0.0, 2.0, 0.0, 2.0));
/// ```
#[must_use]
pub fn encounter_plane<T: Float>(
    s1: State<T>,
    s2: State<T>,
    c1: Cov3<T>,
    c2: Cov3<T>,
) -> Result<Encounter<T>, Error> {
    check_state("s1", &s1)?;
    check_state("s2", &s2)?;
    check_cov("c1", &c1)?;
    check_cov("c2", &c2)?;
    let frame = encounter_frame(s1, s2)?;
    let miss = closest_approach(s1, s2)?.miss;
    let xm = value(miss)?;
    let zm = value(T::ZERO)?;
    let sxx = value(project(&c1, &c2, frame.x, frame.x))?;
    let sxz = value(project(&c1, &c2, frame.x, frame.z))?;
    let szz = value(project(&c1, &c2, frame.z, frame.z))?;
    Ok(Encounter {
        xm,
        zm,
        sxx,
        sxz,
        szz,
    })
}
