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
use crate::types::{Approach, Cov3, Frame, State};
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

/// The closest approach of two objects whose relative motion is linear: the time after the
/// epoch, the miss distance and the relative speed.
///
/// `s1` and `s2` are the states of the two objects at the same epoch in one frame. Method in
/// the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"s1"` or `"s2"` when a part of that state is not finite;
/// [`Error::NoValue`] when the relative velocity is zero (no single time of closest approach)
/// or a result is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_conjunction::State;
/// use ricemath_conjunction::approach::closest_approach;
/// let s1 = State { r: [0.0_f64, 0.0, 0.0], v: [0.0, 0.0, 0.0] };
/// let s2 = State { r: [10.0, 3.0, 0.0], v: [-2.0, 0.0, 0.0] };
/// let a = closest_approach(s1, s2).unwrap();
/// assert_eq!((a.t, a.miss, a.speed), (5.0, 3.0, 2.0));
/// ```
pub fn closest_approach<T: Float>(s1: State<T>, s2: State<T>) -> Result<Approach<T>, Error> {
    let (dr, dv, speed) = relative(&s1, &s2)?;
    let u = div(dv, speed);
    let t = value(-dot(dr, u) / speed)?;
    let miss = value(norm(cross(dr, u)))?;
    Ok(Approach { t, miss, speed })
}

/// The encounter frame of two objects: `y` along the relative velocity, `x` along the miss
/// vector, `z = x x y`.
///
/// `s1` and `s2` are the states of the two objects at the same epoch in one frame. Method and
/// the rule for a zero miss vector in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"s1"` or `"s2"` when a part of that state is not finite;
/// [`Error::NoValue`] when the relative velocity is zero or an intermediate value is not finite.
///
/// # Example
///
/// ```
/// use ricemath_conjunction::State;
/// use ricemath_conjunction::approach::encounter_frame;
/// let s1 = State { r: [0.0_f64, 0.0, 0.0], v: [0.0, 0.0, 0.0] };
/// let s2 = State { r: [10.0, 3.0, 0.0], v: [-2.0, 0.0, 0.0] };
/// let f = encounter_frame(s1, s2).unwrap();
/// assert_eq!((f.x, f.y, f.z), ([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]));
/// ```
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

/// The radial, transverse and normal axes, returned as `x`, `y` and `z`.
/// Rows form the inertial-to-RTN matrix: `x = r/|r|`, `z = (r cross v)/|r cross v|`,
/// `y = z cross x`. Inputs are scaled before the cross product.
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
    let checked = |a: [T; 3]| {
        let [a0, a1, a2] = a;
        Ok([value(a0)?, value(a1)?, value(a2)?])
    };
    Ok(Frame {
        x: checked(x)?,
        y: checked(cross(z, x))?,
        z: checked(z)?,
    })
}

/// Rotate an RTN position covariance into inertial axes: `F^T C F`.
/// `F` has the axes returned by [`rtn_frame`] as its rows.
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
pub fn cov_rtn_to_inertial<T: Float>(s: State<T>, c: Cov3<T>) -> Result<Cov3<T>, Error> {
    rotate_rtn(s, c, true)
}

/// Rotate an inertial position covariance into RTN axes: `F C F^T`.
/// `F` has the axes returned by [`rtn_frame`] as its rows.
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
pub fn cov_inertial_to_rtn<T: Float>(s: State<T>, c: Cov3<T>) -> Result<Cov3<T>, Error> {
    rotate_rtn(s, c, false)
}

/// Validate inputs before computing the frame, then apply a symmetric congruence.
fn rotate_rtn<T: Float>(s: State<T>, c: Cov3<T>, transpose: bool) -> Result<Cov3<T>, Error> {
    check_state("s", &s)?;
    for (v, diagonal) in [
        (c.xx, true),
        (c.xy, false),
        (c.xz, false),
        (c.yy, true),
        (c.yz, false),
        (c.zz, true),
    ] {
        if !v.is_finite() || (diagonal && v < T::ZERO) {
            return Err(invalid(
                "c",
                "finite entries and nonnegative variances required",
            ));
        }
    }
    let Frame {
        mut x,
        mut y,
        mut z,
    } = rtn_frame(s)?;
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
