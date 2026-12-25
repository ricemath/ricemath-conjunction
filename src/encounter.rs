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

/// Fields in order, then the three 2 x 2 principal minors. `&&` stops at the first failure.
fn check_cov<T: Float>(name: &'static str, c: &Cov3<T>) -> Result<(), Error> {
    let ok = c.xx.is_finite()
        && c.xx >= T::ZERO
        && c.xy.is_finite()
        && c.xz.is_finite()
        && c.yy.is_finite()
        && c.yy >= T::ZERO
        && c.yz.is_finite()
        && c.zz.is_finite()
        && c.zz >= T::ZERO
        && c.xy * c.xy <= c.xx * c.yy
        && c.xz * c.xz <= c.xx * c.zz
        && c.yz * c.yz <= c.yy * c.zz;
    if ok {
        Ok(())
    } else {
        Err(invalid(name, "not a positive semidefinite covariance"))
    }
}

/// `a^T C b`: nine products `a_i * C_ij * b_j`, summed `i` then `j`.
fn form<T: Float>(c: &Cov3<T>, a: [T; 3], b: [T; 3]) -> T {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    ax * c.xx * bx
        + ax * c.xy * by
        + ax * c.xz * bz
        + ay * c.xy * bx
        + ay * c.yy * by
        + ay * c.yz * bz
        + az * c.xz * bx
        + az * c.yz * by
        + az * c.zz * bz
}

/// Turns the states and the position uncertainties of two objects into the flat picture that the
/// probability functions need: a miss point and one combined uncertainty. Use it before any `pc_`
/// function when you start with raw states and 3 x 3 covariances.
///
/// The miss point and the combined position covariance of two objects in the encounter plane.
///
/// # Usage
///
/// Use this to prepare independent objects' states and position covariances for Pc;
/// use [`crate::closest_approach`] when covariance is not needed.
/// States must be finite, at the same epoch in one inertial frame, with distinct velocities.
/// Positions and output miss coordinates use `L`, velocities `L / t`, covariances `L^2`.
/// Each covariance must be finite with nonnegative diagonal and 2 x 2 principal minors.
/// Supply covariance in the states' frame, not standard deviations or another length unit.
/// Zero covariances are accepted here, but a singular projection cannot be used by Pc functions.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"s1"` or `"s2"` when a part of that state is not finite; `"c1"` or
/// `"c2"` when a field of that covariance is not finite, a diagonal entry is less than 0, or a
/// 2 x 2 principal minor is less than 0. [`Error::NoValue`] when the relative velocity is zero
/// or a result is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::{Cov3, State, encounter_plane};
/// let s1 = State { r: [0.0_f64, 0.0, 0.0], v: [0.0, 0.0, 0.0] };
/// let s2 = State { r: [10.0, 3.0, 0.0], v: [-2.0, 0.0, 0.0] };
/// let c = Cov3 { xx: 1.0, xy: 0.0, xz: 0.0, yy: 1.0, yz: 0.0, zz: 1.0 };
/// let e = encounter_plane(s1, s2, c, c).unwrap();
/// assert_eq!((e.xm, e.zm, e.sxx, e.sxz, e.szz), (3.0, 0.0, 2.0, 0.0, 2.0));
/// ```
///
/// # How it fits
///
/// Call [`crate::closest_approach`] first if you only want to screen a pass. Then call this
/// function, then a probability function: [`crate::pc_foster`] (most exact), [`crate::pc_chan`],
/// [`crate::pc_equal_area_square`] or [`crate::pc_small_radius`]. The plane is the one at right
/// angles to the relative velocity. See [covariance
/// matrix](https://en.wikipedia.org/wiki/Covariance_matrix).
///
/// # See also
///
/// - [`crate::encounter_frame`]: encounter axes without covariance projection.
/// - [`crate::closest_approach`]: closest time, distance and relative speed.
/// - [`crate::pc_foster`]: disk probability from the resulting encounter.
///
/// # References
///
/// Method: `docs/methods/encounter.md#encounter_plane`.
/// Source vallado (formula): Vallado, D. A.. (unknown). Fundamentals of Astrodynamics and Applications. Locator: missing. Read: no text of this work was read.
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
    let x = frame.x;
    let z = frame.z;
    Ok(Encounter {
        xm: value(miss)?,
        zm: value(T::ZERO)?,
        sxx: value(form(&c1, x, x) + form(&c2, x, x))?,
        sxz: value(form(&c1, x, z) + form(&c2, x, z))?,
        szz: value(form(&c1, z, z) + form(&c2, z, z))?,
    })
}
