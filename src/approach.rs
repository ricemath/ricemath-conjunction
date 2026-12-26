//! The closest approach of two objects on straight lines, and the encounter frame.
//!
//! Row: seed. Spec: `spec/approach.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `closest_approach` and `encounter_frame`.
//!
//! The relative motion is linear over the encounter (the short-encounter model): object 2
//! relative to object 1 is at `dr + t dv` at the time `t` after the epoch, with `dr = r2 - r1`
//! and `dv = v2 - v1`.
//!
//! ```text
//! speed = |dv|,  u = dv / speed
//! t     = -(dr . u) / speed                (the time of closest approach)
//! miss  = |dr x u|                         (the miss distance, no cancellation of dr + t dv)
//! frame: y = u;  z = (dr x u) / |dr x u|;  x = y x z   (x is along the miss vector)
//! ```
//!
//! When `dr x u` is the zero vector (a head-on path through object 1, or the same position),
//! the miss vector is zero and `x` is set by design point C6 of `PLAN.md`: `k` is the index of
//! the smallest `|u_k|` (the first one on ties), `e` the unit vector of axis `k`, and
//! `x = (e - u_k u) / |e - u_k u|`; then `z = x x y`.

use crate::error::{Error, check_state, invalid, no_value, value};
use crate::float::Float;
use crate::types::{Approach, Cov3, Encounter, Frame, State};
use crate::vector::{cross, div, dot, norm, scale, sub};

/// The checked relative position, velocity and speed of object 2 relative to object 1.
fn relative<T: Float>(s1: &State<T>, s2: &State<T>) -> Result<([T; 3], [T; 3], T), Error> {
    check_state("s1", s1)?;
    check_state("s2", s2)?;
    let dr = sub(s2.r, s1.r);
    let dv = sub(s2.v, s1.v);
    let speed = value(norm(dv))?;
    if speed == T::ZERO {
        return Err(no_value("the relative velocity is zero"));
    }
    Ok((dr, dv, speed))
}

/// The unit vector of the miss direction when the miss vector is zero (design point C6).
fn fallback_x<T: Float>(y: [T; 3]) -> [T; 3] {
    let [y0, y1, y2] = y;
    let (mut e, mut yk, mut best) = ([T::ONE, T::ZERO, T::ZERO], y0, y0.abs());
    if y1.abs() < best {
        (e, yk, best) = ([T::ZERO, T::ONE, T::ZERO], y1, y1.abs());
    }
    if y2.abs() < best {
        (e, yk) = ([T::ZERO, T::ZERO, T::ONE], y2);
    }
    let x = sub(e, scale(yk, y));
    div(x, norm(x))
}

/// Finds when two objects pass closest to each other, how close they get, and how fast one moves as
/// seen from the other. Use it first, to see if a close pass needs a deeper look.
///
/// The closest approach of two objects whose relative motion is linear: the time after the
/// epoch, the miss distance and the relative speed.
///
/// # Usage
///
/// Use this for the closest separation on a straight relative path; use
/// [`crate::encounter_plane`] when you also need a projected covariance.
/// Both states must be finite, at one epoch in one inertial frame.
/// Positions use one length unit `L`, velocities `L / t`; results use `t`, `L`, `L / t`.
/// Equal velocities have no single closest-approach time. A negative time is allowed:
/// it locates the closest approach before the epoch, not a future conjunction.
/// Do not mix metres and kilometres or treat this as orbit propagation.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"s1"` or `"s2"` when a part of that state is not finite;
/// [`Error::NoValue`] when the relative velocity is zero (no single time of closest approach)
/// or a result is above the largest value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::State;
/// use ricemath_conjunction::closest_approach;
/// let s1 = State { r: [0.0_f64, 0.0, 0.0], v: [0.0, 0.0, 0.0] };
/// let s2 = State { r: [10.0, 3.0, 0.0], v: [-2.0, 0.0, 0.0] };
/// let a = closest_approach(s1, s2).unwrap();
/// assert_eq!((a.t, a.miss, a.speed), (5.0, 3.0, 2.0));
/// ```
///
/// # How it fits
///
/// Call this first. It treats both objects as moving on straight lines (the short-encounter model),
/// so it does no orbit propagation. Then call [`crate::encounter_plane`] to add the position
/// uncertainty, or [`crate::encounter_duration`] to find how long the pass lasts. For the idea, see
/// [relative velocity](https://en.wikipedia.org/wiki/Relative_velocity).
///
/// # See also
///
/// - [`crate::encounter_frame`]: orientation of the encounter axes.
/// - [`crate::encounter_plane`]: miss point and projected combined covariance.
/// - [`crate::encounter_duration`]: time spent inside a screening sphere.
///
/// # References
///
/// Method: `docs/methods/approach.md#closest_approach`.
/// No outside source is named for this method.
pub fn closest_approach<T: Float>(s1: State<T>, s2: State<T>) -> Result<Approach<T>, Error> {
    let (dr, dv, speed) = relative(&s1, &s2)?;
    let u = div(dv, speed);
    let t = value(-dot(dr, u) / speed)?;
    let miss = value(norm(cross(dr, u)))?;
    Ok(Approach { t, miss, speed })
}

/// Gives three perpendicular unit axes that fit the close pass: one along the miss direction, one
/// along the relative velocity and one at right angles to both. Use it when you must look at the
/// pass from the side of the encounter.
///
/// The encounter frame of two objects: `y` along the relative velocity, `x` along the miss
/// vector, `z = x x y`.
///
/// # Usage
///
/// Use this for encounter axes; use [`crate::closest_approach`] for time and distance,
/// or [`crate::encounter_plane`] to project position covariances as well.
/// Both states must be finite, at one epoch in one inertial frame, with distinct velocities.
/// Use one length unit `L` for positions and `L / t` for velocities; output axes are unit vectors.
/// `y` follows `v2 - v1`; the encounter plane uses `x` and `z`, not `x` and `y`.
/// A zero miss is allowed and uses the deterministic fallback in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"s1"` or `"s2"` when a part of that state is not finite;
/// [`Error::NoValue`] when the relative velocity is zero or an intermediate value is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::State;
/// use ricemath_conjunction::encounter_frame;
/// let s1 = State { r: [0.0_f64, 0.0, 0.0], v: [0.0, 0.0, 0.0] };
/// let s2 = State { r: [10.0, 3.0, 0.0], v: [-2.0, 0.0, 0.0] };
/// let f = encounter_frame(s1, s2).unwrap();
/// assert_eq!((f.x, f.y, f.z), ([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]));
/// ```
///
/// # How it fits
///
/// This function and [`crate::closest_approach`] use the same relative position and velocity.
/// [`crate::encounter_plane`] calls this function, then writes the covariances on its `x` and `z`
/// axes. The axes come from a [cross product](https://en.wikipedia.org/wiki/Cross_product).
///
/// # See also
///
/// - [`crate::closest_approach`]: closest time, miss distance and relative speed.
/// - [`crate::encounter_plane`]: projects covariances onto these axes.
///
/// # References
///
/// Method: `docs/methods/approach.md#encounter_frame`.
/// Source vallado (formula): Vallado, D. A.. (unknown). Fundamentals of Astrodynamics and Applications. Locator: missing. Read: no text of this work was read.
pub fn encounter_frame<T: Float>(s1: State<T>, s2: State<T>) -> Result<Frame<T>, Error> {
    let (dr, dv, speed) = relative(&s1, &s2)?;
    let y = div(dv, speed);
    let n = cross(dr, y);
    let nn = norm(n);
    if !nn.is_finite() {
        return Err(no_value(
            "the cross product of the relative vectors is not finite",
        ));
    }
    if nn == T::ZERO {
        let x = fallback_x(y);
        return Ok(Frame {
            x,
            y,
            z: cross(x, y),
        });
    }
    let z = div(n, nn);
    Ok(Frame {
        x: cross(y, z),
        y,
        z,
    })
}

/// Gives the radial, transverse and normal axes of one object: away from the centre, along the
/// motion and across the orbit plane. Use it when a position uncertainty is given on these axes.
///
/// The radial, transverse and normal axes, returned as `x`, `y` and `z`.
/// Rows form the inertial-to-RTN matrix: `x = r/|r|`, `z = (r cross v)/|r cross v|`,
/// `y = z cross x`. Inputs are scaled before the cross product.
///
/// # Usage
/// Supply position and velocity in the same inertial axes. The returned frame
/// projects inertial vectors into radial, transverse and normal components.
///
/// # Errors
/// `InvalidInput` named `"s"` for a nonfinite state; `NoValue` for zero position,
/// zero angular momentum or a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_conjunction::{State, approach::rtn_frame};
/// let s = State { r: [7000.0_f64, 0.0, 0.0], v: [0.0, 7.5, 0.0] };
/// assert_eq!(rtn_frame(s).unwrap().x, [1.0, 0.0, 0.0]);
/// ```
///
/// # How it fits
///
/// Call this to see the axes that [`cov_inertial_to_rtn`] and [`cov_rtn_to_inertial`] use.
/// [`relative_state_rtn`] and [`miss_vector_rtn`] also write their results on these axes.
///
/// # See also
/// - [`cov_inertial_to_rtn`]: rotate a covariance into this frame.
/// - [`cov_rtn_to_inertial`]: rotate a covariance back into inertial axes.
///
/// # References
///
/// Method: `docs/methods/approach.md#rtn_frame`.
/// No outside source is named for this method.
pub fn rtn_frame<T: Float>(s: State<T>) -> Result<Frame<T>, Error> {
    check_state("s", &s)?;
    let unit_scale = |a: [T; 3]| {
        let [a0, a1, a2] = a;
        let m = a0.abs().max(a1.abs()).max(a2.abs());
        if m == T::ZERO {
            Err(no_value("zero position or angular momentum"))
        } else {
            Ok(div(a, m))
        }
    };
    let r = unit_scale(s.r)?;
    let v = unit_scale(s.v)?;
    let x = div(r, norm(r));
    let n = cross(r, v);
    let nn = value(norm(n))?;
    if nn == T::ZERO {
        return Err(no_value("zero angular momentum"));
    }
    let z = div(n, nn);
    let y = cross(z, x);
    for a in [x, y, z].into_iter().flatten() {
        value(a)?;
    }
    Ok(Frame { x, y, z })
}

/// Turns an uncertainty table that is given on the radial, transverse and normal axes of an object
/// into the same table on the fixed inertial axes. Use it when the data of an object comes on RTN
/// axes.
///
/// Rotate an RTN covariance into inertial axes: `F^T C F`, with [`rtn_frame`] rows in `F`.
///
/// # Usage
/// Supply the inertial state defining the RTN frame and a position covariance
/// expressed in that frame. Covariance entries use squared position units.
///
/// # Errors
/// `InvalidInput` for nonfinite `s`, then nonfinite `c` or negative variances;
/// `NoValue` for an undefined RTN frame or a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_conjunction::{State, Cov3, approach::cov_rtn_to_inertial};
/// let s = State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
/// let c = Cov3 { xx: 1.0, xy: 0.0, xz: 0.0, yy: 2.0, yz: 0.0, zz: 3.0 };
/// assert_eq!(cov_rtn_to_inertial(s, c).unwrap(), c);
/// ```
///
/// # How it fits
///
/// Use this before [`crate::encounter_plane`], which wants every covariance on the inertial axes of
/// its states. [`encounter_plane_rtn`] does this step for you. [`cov_inertial_to_rtn`] is the
/// inverse. See also [covariance matrix](https://en.wikipedia.org/wiki/Covariance_matrix).
///
/// # See also
/// - [`cov_inertial_to_rtn`]: the inverse rotation for the same state.
/// - [`rtn_frame`]: the axes used by the rotation.
///
/// # References
///
/// Method: `docs/methods/approach.md#cov_rtn_to_inertial`.
/// No outside source is named for this method.
pub fn cov_rtn_to_inertial<T: Float>(s: State<T>, c: Cov3<T>) -> Result<Cov3<T>, Error> {
    rotate_rtn(s, c, true)
}

/// Turns an uncertainty table on the fixed inertial axes into the same table on the radial,
/// transverse and normal axes of an object. Use it to see which direction (along the track, for
/// example) is the most uncertain.
///
/// Rotate an inertial covariance into RTN axes: `F C F^T`, with [`rtn_frame`] rows in `F`.
///
/// # Usage
/// Supply a state and a position covariance in the same inertial axes.
/// The returned covariance uses the state's radial, transverse and normal axes.
///
/// # Errors
/// `InvalidInput` for nonfinite `s`, then nonfinite `c` or negative variances;
/// `NoValue` for an undefined RTN frame or a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_conjunction::{State, Cov3, approach::cov_inertial_to_rtn};
/// let s = State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
/// let c = Cov3 { xx: 1.0, xy: 0.0, xz: 0.0, yy: 2.0, yz: 0.0, zz: 3.0 };
/// assert_eq!(cov_inertial_to_rtn(s, c).unwrap(), c);
/// ```
///
/// # How it fits
///
/// This is the inverse of [`cov_rtn_to_inertial`]. It uses the axes of [`rtn_frame`]. The result is
/// still a [covariance matrix](https://en.wikipedia.org/wiki/Covariance_matrix); only the axes
/// change.
///
/// # See also
/// - [`cov_rtn_to_inertial`]: the inverse rotation for the same state.
/// - [`rtn_frame`]: the axes used by the rotation.
///
/// # References
///
/// Method: `docs/methods/approach.md#cov_inertial_to_rtn`.
/// No outside source is named for this method.
pub fn cov_inertial_to_rtn<T: Float>(s: State<T>, c: Cov3<T>) -> Result<Cov3<T>, Error> {
    rotate_rtn(s, c, false)
}

/// Validate inputs before computing the frame, then apply a symmetric congruence.
fn rotate_rtn<T: Float>(s: State<T>, c: Cov3<T>, transpose: bool) -> Result<Cov3<T>, Error> {
    check_state("s", &s)?;
    if [c.xx, c.xy, c.xz, c.yy, c.yz, c.zz]
        .into_iter()
        .any(|v| !v.is_finite())
        || [c.xx, c.yy, c.zz].into_iter().any(|v| v < T::ZERO)
    {
        return Err(invalid(
            "c",
            "finite entries and nonnegative variances required",
        ));
    }
    let f = rtn_frame(s)?;
    let (mut x, mut y, mut z) = (f.x, f.y, f.z);
    if transpose {
        let ([xx, xy, xz], [yx, yy, yz], [zx, zy, zz]) = (x, y, z);
        (x, y, z) = ([xx, yx, zx], [xy, yy, zy], [xz, yz, zz]);
    }
    let product = |a: [T; 3], b| {
        let [a0, a1, a2] = a;
        value(dot(
            [
                c.xx * a0 + c.xy * a1 + c.xz * a2,
                c.xy * a0 + c.yy * a1 + c.yz * a2,
                c.xz * a0 + c.yz * a1 + c.zz * a2,
            ],
            b,
        ))
    };
    Ok(Cov3 {
        xx: product(x, x)?,
        xy: product(x, y)?,
        xz: product(x, z)?,
        yy: product(y, y)?,
        yz: product(y, z)?,
        zz: product(z, z)?,
    })
}

/// Does the work of [`crate::encounter_plane`] when each uncertainty table is given on the radial,
/// transverse and normal axes of its own object. Use it when both covariances come on RTN axes.
///
/// The encounter plane from each object's position covariance on its own RTN axes.
///
/// # Usage
/// Supply inertial states at one epoch and independent RTN position covariances.
/// Positions use one length unit, velocities length per time, covariances length squared.
/// Each covariance is rotated using its own state's RTN frame before projection.
///
/// # Errors
/// Nonfinite states give `InvalidInput` named `"s1"`, then `"s2"`.
/// Errors from [`cov_rtn_to_inertial`] and [`crate::encounter::encounter_plane`]
/// pass through unchanged, including covariance names `"c"`, `"c1"` and `"c2"`.
/// Undefined frames, equal velocities and nonfinite results give `NoValue`.
///
/// # Examples
/// ```
/// use ricemath_conjunction::{State, Cov3, approach::encounter_plane_rtn};
/// let a = State { r: [7000.0_f64, 0.0, 0.0], v: [0.0, 7.5, 0.0] };
/// let b = State { r: [7001.0, 2.0, 0.0], v: [0.0, 7.0, 0.0] };
/// let c = Cov3 { xx: 1.0, xy: 0.0, xz: 0.0, yy: 1.0, yz: 0.0, zz: 1.0 };
/// assert!(encounter_plane_rtn(a, b, c, c).unwrap().xm > 0.0);
/// ```
///
/// # How it fits
///
/// It calls [`cov_rtn_to_inertial`] for each object, then [`crate::encounter_plane`]. Call a
/// probability function such as [`crate::pc_foster`] with the result.
///
/// # See also
/// - [`cov_rtn_to_inertial`]: covariance rotation used for each object.
///
/// # References
///
/// Method: `docs/methods/approach.md#encounter_plane_rtn`.
/// Source vallado (see-also): Vallado, D. A.. (unknown). Fundamentals of Astrodynamics and Applications. Locator: missing. Read: no text of this work was read.
pub fn encounter_plane_rtn<T: Float>(
    s1: State<T>,
    s2: State<T>,
    c1_rtn: Cov3<T>,
    c2_rtn: Cov3<T>,
) -> Result<Encounter<T>, Error> {
    check_state("s1", &s1)?;
    check_state("s2", &s2)?;
    let c1 = cov_rtn_to_inertial(s1, c1_rtn)?;
    let c2 = cov_rtn_to_inertial(s2, c2_rtn)?;
    crate::encounter::encounter_plane(s1, s2, c1, c2)
}

/// Gives the position and the velocity of object 2 relative to object 1, written on the radial,
/// transverse and normal axes of object 1. Use it to describe where the second object is, as seen
/// from the first.
///
/// Object 2 relative to object 1, projected onto object 1's RTN axes at the epoch.
///
/// # Usage
/// Supply inertial states at one epoch. Both position and velocity differences
/// are projected; velocity has no rotating-frame correction. Equal states are allowed.
///
/// # Errors
/// Nonfinite states give `InvalidInput` named `"s1"`, then `"s2"`.
/// Errors from [`rtn_frame`] pass through. An undefined frame or nonfinite result
/// gives `NoValue`.
///
/// # Examples
/// ```
/// use ricemath_conjunction::{State, approach::relative_state_rtn};
/// let a = State { r: [7000.0_f64, 0.0, 0.0], v: [0.0, 7.5, 0.0] };
/// let b = State { r: [7001.0, 2.0, 3.0], v: [1.0, 7.0, 0.0] };
/// assert_eq!(relative_state_rtn(a, b).unwrap().r, [1.0, 2.0, 3.0]);
/// ```
///
/// # How it fits
///
/// It uses [`rtn_frame`] of object 1. For the point of closest approach, use [`miss_vector_rtn`].
/// For the time and the distance, use [`crate::closest_approach`].
///
/// # See also
/// - [`miss_vector_rtn`]: relative position at closest approach on the same axes.
///
/// # References
///
/// Method: `docs/methods/approach.md#relative_state_rtn`.
/// No outside source is named for this method.
pub fn relative_state_rtn<T: Float>(s1: State<T>, s2: State<T>) -> Result<State<T>, Error> {
    check_state("s1", &s1)?;
    check_state("s2", &s2)?;
    let f = rtn_frame(s1)?;
    let [[rx, ry, rz], [vx, vy, vz]] =
        [sub(s2.r, s1.r), sub(s2.v, s1.v)].map(|v| [f.x, f.y, f.z].map(|axis| value(dot(v, axis))));
    Ok(State {
        r: [rx?, ry?, rz?],
        v: [vx?, vy?, vz?],
    })
}

/// Gives the vector from object 1 to object 2 at the closest approach, written on the radial,
/// transverse and normal axes of object 1. Use it to see on which side of object 1 the miss
/// happens.
///
/// The closest-approach miss vector on object 1's RTN axes at the epoch.
///
/// # Usage
/// Supply inertial states at one epoch. Linear relative motion gives `dr + t dv`;
/// project this vector on the epoch RTN frame, without propagating that frame.
///
/// # Errors
/// Nonfinite states give `InvalidInput` named `"s1"`, then `"s2"`.
/// Errors from [`rtn_frame`] and [`closest_approach`] pass through unchanged.
/// Undefined RTN axes, equal velocities and nonfinite results give `NoValue`.
///
/// # Examples
/// ```
/// use ricemath_conjunction::{State, approach::miss_vector_rtn};
/// let a = State { r: [7000.0_f64, 0.0, 0.0], v: [0.0, 7.5, 0.0] };
/// let b = State { r: [7001.0, 2.0, 3.0], v: [0.0, 7.0, 0.0] };
/// assert_eq!(miss_vector_rtn(a, b).unwrap(), [1.0, 0.0, 3.0]);
/// ```
///
/// # How it fits
///
/// It uses [`crate::closest_approach`] for the miss and [`rtn_frame`] for the axes. Its length is
/// the `miss` of [`crate::closest_approach`]. [`relative_state_rtn`] gives the relative state at
/// the epoch instead.
///
/// # See also
/// - [`closest_approach`]: closest time and scalar miss distance.
///
/// # References
///
/// Method: `docs/methods/approach.md#miss_vector_rtn`.
/// No outside source is named for this method.
pub fn miss_vector_rtn<T: Float>(s1: State<T>, s2: State<T>) -> Result<[T; 3], Error> {
    check_state("s1", &s1)?;
    check_state("s2", &s2)?;
    let f = rtn_frame(s1)?;
    let t = closest_approach(s1, s2)?.t;
    let [rx, ry, rz] = sub(s2.r, s1.r);
    let [vx, vy, vz] = scale(t, sub(s2.v, s1.v));
    let miss = [rx + vx, ry + vy, rz + vz];
    let [x, y, z] = [f.x, f.y, f.z].map(|axis| value(dot(miss, axis)));
    Ok([x?, y?, z?])
}

#[cfg(test)]
mod tests {
    use super::{closest_approach, encounter_frame, fallback_x};
    use crate::error::Error;
    use crate::types::State;

    #[test]
    fn fallback_uses_the_smallest_part() {
        let x = fallback_x([0.0_f64, 0.0, 1.0]);
        assert_eq!(x.map(f64::to_bits), [1.0_f64, 0.0, 0.0].map(f64::to_bits));
        let x = fallback_x([1.0_f64, 0.0, 0.0]);
        assert_eq!(x.map(f64::to_bits), [0.0_f64, 1.0, 0.0].map(f64::to_bits));
        let x = fallback_x([0.6_f32, 0.8, 0.0]);
        assert_eq!(x.map(f32::to_bits), [0.0_f32, 0.0, 1.0].map(f32::to_bits));
    }

    #[test]
    fn zero_relative_velocity_has_no_value() {
        let s = State {
            r: [1.0_f64, 2.0, 3.0],
            v: [4.0, 5.0, 6.0],
        };
        assert!(matches!(closest_approach(s, s), Err(Error::NoValue { .. })));
        assert!(matches!(encounter_frame(s, s), Err(Error::NoValue { .. })));
    }
}
