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

/// The radial gap of the shells of two elliptic orbits: `max(q1, q2) - min(Q1, Q2)`, with
/// `q = a (1 - e)` and `Q = a (1 + e)`. When one shell lies inside the other, that difference
/// is `-2 a e` of the inner orbit.
///
/// A positive gap means the radial shells do not overlap. `a1` and `a2` are the semi-major
/// axes; `e1` and `e2` are the eccentricities. Each `a` must be finite and greater than 0.
/// Each `e` must be finite, at least 0 and less than 1. The checks run in the order `a1`,
/// `e1`, `a2`, `e2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"a1"` or `"a2"` when it is not finite or not greater than 0,
/// `"e1"` or `"e2"` when it is not finite, less than 0, or at least 1;
/// [`Error::NoValue`] when the gap is not a finite value of the type.
///
/// # Example
///
/// ```
/// assert_eq!(
///     ricemath_conjunction::screen::apsis_gap(1.0_f64, 0.0, 4.0, 0.0).unwrap(),
///     3.0
/// );
/// ```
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

/// The time a straight relative path stays inside a screening sphere of radius `d`.
///
/// The path has miss distance `miss` and relative speed `speed`. The duration is `0` when
/// `miss >= d`, and `2 sqrt((d - miss) (d + miss)) / speed` otherwise. `miss` must be finite
/// and at least 0. `speed` and `d` must be finite and greater than 0. The checks run in that
/// order.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"miss"` when it is not finite or less than 0, `"speed"` or `"d"`
/// when it is not finite or not greater than 0; [`Error::NoValue`] when the duration is not a
/// finite value of the type.
///
/// # Example
///
/// ```
/// assert_eq!(
///     ricemath_conjunction::screen::encounter_duration(0.0_f64, 1.0, 1.0).unwrap(),
///     2.0
/// );
/// ```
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

/// Validates inputs and returns normalized position, velocity, and its time scale.
fn ellipsoid_path<T: Float>(
    dr: [T; 3],
    dv: [T; 3],
    axes: [T; 3],
) -> Result<([T; 3], [T; 3], T), Error> {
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
    Ok((p, [qx / speed, qy / speed, qz / speed], speed))
}

/// The factored discriminant square root, or None for a path outside the ellipsoid.
fn ellipsoid_chord<T: Float>(p: [T; 3], q: [T; 3], a: T) -> Result<Option<T>, Error> {
    let length = value(norm(cross(p, q)))?;
    let speed = a.sqrt();
    if length > speed {
        return Ok(None);
    }
    Ok(Some(value(((speed - length) * (speed + length)).sqrt())?))
}

/// Entry and exit times of `dr + t dv` in an axis-aligned screening ellipsoid.
///
/// `axes` contains its three positive semi-axes. Times are ordered, may be negative,
/// and coincide for tangency. Inputs are checked in order: `dr`, `dv`, `axes`.
/// The discriminant uses `(sqrt(A) - |p x q|)(sqrt(A) + |p x q|)`;
/// the roots use the stable quadratic form and their product `C / A`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"dr"` or `"dv"` for nonfinite components,
/// or `"axes"` for nonfinite or nonpositive semi-axes. Returns [`Error::NoValue`]
/// for a miss, zero relative velocity, or an unrepresentable intermediate or result.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::screen::ellipsoid_entry_exit;
/// assert_eq!(ellipsoid_entry_exit([-2.0_f64, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0; 3])?, [1.0, 3.0]);
/// # Ok::<(), ricemath_conjunction::Error>(())
/// ```
pub fn ellipsoid_entry_exit<T: Float>(
    dr: [T; 3],
    dv: [T; 3],
    axes: [T; 3],
) -> Result<[T; 2], Error> {
    let (p, q, speed) = ellipsoid_path(dr, dv, axes)?;
    let a = dot(q, q);
    let b = value(dot(p, q))?;
    let root =
        ellipsoid_chord(p, q, a)?.ok_or_else(|| no_value("the path misses the ellipsoid"))?;
    let stable = -b - root.copysign(b);
    let (r1, r2) = if stable == T::ZERO {
        (T::ZERO, T::ZERO)
    } else {
        let length = norm(p);
        let c = (length - T::ONE) * (length + T::ONE);
        (stable / a, c / stable)
    };
    Ok([value(r1.min(r2) / speed)?, value(r1.max(r2) / speed)?])
}

/// Duration of a straight relative path inside an axis-aligned screening ellipsoid.
///
/// Uses `2 sqrt(discriminant) / A` without subtracting the roots. Returns zero
/// for a miss or tangency; `axes` contains the three positive semi-axes.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite `"dr"` or `"dv"`, or nonfinite
/// or nonpositive `"axes"`, checked in that order. Returns [`Error::NoValue`]
/// for zero relative velocity or an unrepresentable intermediate or result.
///
/// # Examples
///
/// ```
/// use ricemath_conjunction::screen::ellipsoid_duration;
/// assert_eq!(ellipsoid_duration([0.0_f64; 3], [1.0, 0.0, 0.0], [2.0; 3])?, 4.0);
/// # Ok::<(), ricemath_conjunction::Error>(())
/// ```
pub fn ellipsoid_duration<T: Float>(dr: [T; 3], dv: [T; 3], axes: [T; 3]) -> Result<T, Error> {
    let (p, q, speed) = ellipsoid_path(dr, dv, axes)?;
    let a = dot(q, q);
    match ellipsoid_chord(p, q, a)? {
        Some(root) => value((T::TWO * root / a) / speed),
        None => Ok(T::ZERO),
    }
}
