//! Screening filters: the radial gap of two orbits (the apsis filter) and the time that a
//! straight relative path stays inside a screening sphere.
//!
//! Row: `SCREENING-FILTERS`. Spec: `spec/screen.yaml`. Fixture rows: `tests/fixtures/values.tsv`
//! and `values_f32.tsv`, functions `apsis_gap` and `encounter_duration` (variant `-`).
//!
//! Inputs, checked first in the order of the arguments: `apsis_gap`: `a1` finite and greater
//! than 0 (`crate::error::check_positive`), `e1` finite, at least 0 and less than 1
//! (`crate::error::invalid("e1", ..)`), then `a2`, `e2` in the same way.
//! `encounter_duration`: `miss` finite and at least 0 (`crate::error::check_non_negative`),
//! `speed` and `d` finite and greater than 0 (`crate::error::check_positive`).
//!
//! Method (design point C14 of `PLAN.md`):
//!
//! ```text
//! apsis_gap:           q_i = a_i (1 - e_i),  Q_i = a_i (1 + e_i)
//!                      gap = max(q1, q2) - min(Q1, Q2)
//!                      one shell inside the other: gap = -2 a e of the inner orbit
//!                      (q - Q of that orbit cancels when e is small)
//!                      (gap > 0: the radial shells of the two orbits do not overlap; a pair
//!                       with gap greater than the screening distance cannot meet)
//! encounter_duration:  miss >= d: 0
//!                      else 2 sqrt((d - miss) (d + miss)) / speed
//! ```
//!
//! Each result through `crate::error::value`. The tolerance of the rows is `k = 32` times
//! `eps` times the condition scale of the row.

use crate::error::{
    Error, check_finite, check_non_negative, check_positive, invalid, no_value, value,
};
use crate::float::Float;
use crate::vector::{cross, dot, norm};

/// `e` finite, at least 0 and less than 1 (an elliptic eccentricity).
fn check_eccentricity<T: Float>(name: &'static str, e: T) -> Result<(), Error> {
    if e.is_finite() && e >= T::ZERO && e < T::ONE {
        Ok(())
    } else {
        Err(invalid(name, "must be finite, at least 0 and less than 1"))
    }
}

/// Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs
/// that can never meet, before you do more work.
///
/// The radial gap of the shells of two elliptic orbits: `max(q1, q2) - min(Q1, Q2)`, with
/// `q = a (1 - e)` and `Q = a (1 + e)`. When one shell lies inside the other, that difference
/// is `-2 a e` of the inner orbit.
///
/// # Usage
///
/// Use this as a radial-shell screening filter; use [`crate::closest_approach`] for
/// separation of two states on straight relative paths.
/// `a1`, `a2` are finite positive semi-major axes in one length unit `L`;
/// `e1`, `e2` are dimensionless eccentricities in `[0, 1)`. The gap is in `L`.
/// A positive gap means disjoint radial shells; a nonpositive gap does not prove collision.
/// Do not mix length units or pass parabolic or hyperbolic eccentricities.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"a1"` or `"a2"` when it is not finite or not greater than 0,
/// `"e1"` or `"e2"` when it is not finite, less than 0, or at least 1;
/// [`Error::NoValue`] when the gap is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::apsis_gap;
/// assert_eq!(
///     apsis_gap(1.0_f64, 0.0, 4.0, 0.0).unwrap(),
///     3.0
/// );
/// ```
///
/// # How it fits
///
/// Use it first in a screening chain: it needs only the shape of the two orbits. Pairs that pass
/// this filter go on to [`crate::closest_approach`] and [`crate::encounter_duration`].
/// [`crate::apsis_gap_batch`] does many pairs in one call. See
/// [apsis](https://en.wikipedia.org/wiki/Apsis) and [orbital
/// eccentricity](https://en.wikipedia.org/wiki/Orbital_eccentricity).
///
/// # See also
///
/// - [`crate::closest_approach`]: geometric closest approach from states.
/// - [`crate::encounter_duration`]: duration within a screening sphere.
pub fn apsis_gap<T: Float>(a1: T, e1: T, a2: T, e2: T) -> Result<T, Error> {
    check_positive("a1", a1)?;
    check_eccentricity("e1", e1)?;
    check_positive("a2", a2)?;
    check_eccentricity("e2", e2)?;
    let q1 = a1 * (T::ONE - e1);
    let apo1 = a1 * (T::ONE + e1);
    let q2 = a2 * (T::ONE - e2);
    let apo2 = a2 * (T::ONE + e2);
    // q - Q of one orbit is -2 a e. The subtraction of the two radii cancels when e is small.
    let gap = if q1 >= q2 && apo1 <= apo2 {
        -(a1 * e1) * T::TWO
    } else if q2 >= q1 && apo2 <= apo1 {
        -(a2 * e2) * T::TWO
    } else {
        q1.max(q2) - apo1.min(apo2)
    };
    value(gap)
}

/// Tells you how long two objects stay inside a screening sphere around one of them. Use it to see
/// how long a close pass lasts.
///
/// The time a straight relative path stays inside a screening sphere of radius `d`.
///
/// # Usage
///
/// Use this for time spent inside a screening sphere on a straight relative path;
/// use [`crate::closest_approach`] to obtain its miss distance and relative speed.
/// `miss` is finite and nonnegative; `d` is a finite positive screening radius, both in `L`.
/// `speed` must be finite and positive in `L / t`; the returned duration is in `t`.
/// A tangent or outside path (`miss >= d`) returns zero, not an error.
/// Do not pass a sphere diameter for `d` or an individual object's speed for relative speed.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"miss"` when it is not finite or less than 0, `"speed"` or `"d"`
/// when it is not finite or not greater than 0; [`Error::NoValue`] when the duration is not a
/// finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::encounter_duration;
/// assert_eq!(
///     encounter_duration(0.0_f64, 1.0, 1.0).unwrap(),
///     2.0
/// );
/// ```
///
/// # How it fits
///
/// Get `miss` and `speed` from [`crate::closest_approach`]. For a sphere that is not round, use
/// [`ellipsoid_duration`]. [`crate::encounter_duration_batch`] does many passes in one call.
///
/// # See also
///
/// - [`crate::closest_approach`]: miss distance and relative speed from states.
/// - [`crate::apsis_gap`]: radial-shell screening for elliptic orbits.
pub fn encounter_duration<T: Float>(miss: T, speed: T, d: T) -> Result<T, Error> {
    check_non_negative("miss", miss)?;
    check_positive("speed", speed)?;
    check_positive("d", d)?;
    if miss >= d {
        value(T::ZERO)
    } else {
        value(T::TWO * ((d - miss) * (d + miss)).sqrt() / speed)
    }
}

struct EllipsoidPath<T> {
    p: [T; 3],
    q: [T; 3],
    speed: T,
    root: Option<T>,
}

fn ellipsoid_path<T: Float>(
    dr: [T; 3],
    dv: [T; 3],
    axes: [T; 3],
) -> Result<EllipsoidPath<T>, Error> {
    for x in dr {
        check_finite("dr", x)?;
    }
    for x in dv {
        check_finite("dv", x)?;
    }
    for x in axes {
        check_positive("axes", x)?;
    }
    let ([x, y, z], [vx, vy, vz], [a, b, c]) = (dr, dv, axes);
    let p = [x / a, y / b, z / c];
    let q = [vx / a, vy / b, vz / c];
    let [qx, qy, qz] = q;
    let speed = value(qx.abs().max(qy.abs()).max(qz.abs()))?;
    if speed == T::ZERO {
        return Err(no_value("the relative velocity is zero"));
    }
    // Rescale time before forming A: slow and fast paths do not square their speed.
    let q = [qx / speed, qy / speed, qz / speed];
    let length = value(norm(cross(p, q)))?;
    let magnitude = dot(q, q).sqrt();
    let root = if length > magnitude {
        None
    } else {
        Some(value(((magnitude - length) * (magnitude + length)).sqrt())?)
    };
    Ok(EllipsoidPath { p, q, speed, root })
}

/// Gives the times at which a straight relative path enters and leaves a screening ellipsoid. Use
/// it when the screening region is longer in one direction than in another.
///
/// Entry and exit times of `dr + t dv` in an axis-aligned screening ellipsoid.
/// `axes` contains its three positive semi-axes. Times are ordered, may be negative,
/// and coincide for tangency. Inputs are checked in order: `dr`, `dv`, `axes`.
/// Factored cross-product discriminant and stable quadratic roots with product `C / A`.
///
/// # Usage
/// Supply relative position, relative velocity and ellipsoid semi-axes in the
/// same axes and consistent units. Times are relative to the supplied position epoch.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `"dr"` or `"dv"` for nonfinite components,
/// or `"axes"` for nonfinite or nonpositive semi-axes. Returns [`Error::NoValue`]
/// for a miss, zero relative velocity, or an unrepresentable intermediate or result.
/// # Examples
/// ```
/// use ricemath_conjunction::screen::ellipsoid_entry_exit;
/// assert_eq!(ellipsoid_entry_exit([-2.0_f64, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0; 3]).unwrap(), [1.0, 3.0]);
/// ```
///
/// # How it fits
///
/// It is the ellipsoid form of the sphere in [`crate::encounter_duration`]. [`ellipsoid_duration`]
/// gives the time between the two results. See
/// [ellipsoid](https://en.wikipedia.org/wiki/Ellipsoid).
///
/// # See also
/// - [`ellipsoid_duration`]: time inside the ellipsoid, including zero for a miss.
/// - [`encounter_duration`]: duration for a spherical screening region.
pub fn ellipsoid_entry_exit<T: Float>(
    dr: [T; 3],
    dv: [T; 3],
    axes: [T; 3],
) -> Result<[T; 2], Error> {
    let EllipsoidPath { p, q, speed, root } = ellipsoid_path(dr, dv, axes)?;
    let a = dot(q, q);
    let b = value(dot(p, q))?;
    let root = root.ok_or_else(|| no_value("the path misses the ellipsoid"))?;
    let stable = -b - root.copysign(b);
    let (r1, r2) = if stable == T::ZERO {
        (T::ZERO, T::ZERO)
    } else if root == T::ZERO {
        // Tangent: the double root is -b / a, so both times share the same bits.
        (stable / a, stable / a)
    } else {
        let length = norm(p);
        let c = (length - T::ONE) * (length + T::ONE);
        (stable / a, c / stable)
    };
    Ok([value(r1.min(r2) / speed)?, value(r1.max(r2) / speed)?])
}

/// Gives how long a straight relative path stays inside a screening ellipsoid. Use it when the
/// screening region is longer in one direction than in another.
///
/// Duration of a straight relative path inside an axis-aligned screening ellipsoid.
/// Uses `2 sqrt(discriminant) / A`; zero for a miss or tangency.
///
/// # Usage
/// Supply relative position, velocity and positive semi-axes in the same axes.
/// The duration covers the entire straight path, including times before the epoch.
///
/// # Errors
/// Input errors as in [`ellipsoid_entry_exit`]; [`Error::NoValue`] for zero velocity
/// or an unrepresentable intermediate or result.
/// # Examples
/// ```
/// use ricemath_conjunction::screen::ellipsoid_duration;
/// assert_eq!(ellipsoid_duration([0.0_f64; 3], [1.0, 0.0, 0.0], [2.0; 3]).unwrap(), 4.0);
/// ```
///
/// # How it fits
///
/// It is the ellipsoid form of [`crate::encounter_duration`]. [`ellipsoid_entry_exit`] gives the
/// entry time and the exit time themselves.
///
/// # See also
/// - [`ellipsoid_entry_exit`]: the two boundary times for an intersecting path.
/// - [`encounter_duration`]: duration for a spherical screening region.
pub fn ellipsoid_duration<T: Float>(dr: [T; 3], dv: [T; 3], axes: [T; 3]) -> Result<T, Error> {
    let EllipsoidPath { q, speed, root, .. } = ellipsoid_path(dr, dv, axes)?;
    let a = dot(q, q);
    match root {
        Some(root) => value((T::TWO * root / a) / speed),
        None => Ok(T::ZERO),
    }
}
