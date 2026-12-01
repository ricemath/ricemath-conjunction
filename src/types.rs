//! The input and result types of the functions.
//!
//! Design point C5 (`PLAN.md`). All types are plain `Copy` structs with public fields, in the
//! units of design point C2: one length unit `L` and one time unit `t`; a variance or a
//! covariance in `L^2`; angles in radians. They are in the seed so that every row and the tests
//! can name them now.

/// A position and a velocity of one object at the common epoch, in one inertial frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State<T> {
    /// The position `[x, y, z]` in `L`.
    pub r: [T; 3],
    /// The velocity `[vx, vy, vz]` in `L / t`.
    pub v: [T; 3],
}

/// The symmetric 3 x 3 covariance of the position of one object, in `L^2`, in the frame of its
/// [`State`]. Valid (checked by the functions that take it): each part finite, the diagonal at
/// least 0, and each 2 x 2 principal minor at least 0 (`xy^2 <= xx yy`, `xz^2 <= xx zz`,
/// `yz^2 <= yy zz`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cov3<T> {
    /// The variance of `x`.
    pub xx: T,
    /// The covariance of `x` and `y`.
    pub xy: T,
    /// The covariance of `x` and `z`.
    pub xz: T,
    /// The variance of `y`.
    pub yy: T,
    /// The covariance of `y` and `z`.
    pub yz: T,
    /// The variance of `z`.
    pub zz: T,
}

/// The closest approach of two objects on straight lines (the relative motion is linear).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Approach<T> {
    /// The time of closest approach after the epoch of the states, in `t` (less than 0 when
    /// the objects already move apart).
    pub t: T,
    /// The miss distance: the smallest distance between the two objects, in `L`.
    pub miss: T,
    /// The relative speed `|v2 - v1|`, in `L / t`.
    pub speed: T,
}

/// The encounter frame: three orthonormal unit vectors in the frame of the states.
///
/// `y` is along the relative velocity `v2 - v1`; `x` is along the miss vector (the position of
/// object 2 relative to object 1 at the closest approach); `z = x cross y`. The encounter plane
/// is the plane of `x` and `z`. When the miss vector is zero, `x` is set by design point C6.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame<T> {
    /// The unit vector `x` (along the miss vector).
    pub x: [T; 3],
    /// The unit vector `y` (along the relative velocity).
    pub y: [T; 3],
    /// The unit vector `z = x cross y`.
    pub z: [T; 3],
}

/// The two-dimensional encounter: the miss point and the combined position covariance in the
/// encounter plane (`x`, `z` of [`Frame`]).
///
/// The probability of collision is the probability that a Gaussian point with mean
/// `(xm, zm)` and covariance `[[sxx, sxz], [sxz, szz]]` falls in the disk of the hard-body
/// radius `r` about the origin. As an input it is valid when `xm`, `zm` and `sxz` are finite,
/// `sxx` and `szz` are finite and greater than 0, and `sxx szz - sxz^2 > 0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Encounter<T> {
    /// The `x` coordinate of the miss point, in `L`.
    pub xm: T,
    /// The `z` coordinate of the miss point, in `L`.
    pub zm: T,
    /// The variance along `x`, in `L^2`.
    pub sxx: T,
    /// The covariance of `x` and `z`, in `L^2`.
    pub sxz: T,
    /// The variance along `z`, in `L^2`.
    pub szz: T,
}

/// The principal axes of a symmetric positive semidefinite 2 x 2 matrix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Principal2<T> {
    /// The larger eigenvalue.
    pub var_major: T,
    /// The smaller eigenvalue (at least 0).
    pub var_minor: T,
    /// The angle of the major axis from the first axis toward the second, in `(-pi/2, pi/2]`.
    pub angle: T,
}

/// The largest probability of collision over a scale factor `k > 0` of the covariance
/// (the covariance `k^2 C`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PcMax<T> {
    /// The largest probability.
    pub pc: T,
    /// The scale factor `k` of the standard deviations where it occurs.
    pub k: T,
}

#[cfg(test)]
mod tests {
    use super::{Approach, Cov3, Encounter, Frame, PcMax, Principal2, State};

    #[test]
    fn types_are_plain_data() {
        let s = State {
            r: [1.0_f64, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
        };
        let t = s;
        assert_eq!(s, t);
        let c = Cov3 {
            xx: 1.0_f32,
            xy: 0.0,
            xz: 0.0,
            yy: 1.0,
            yz: 0.0,
            zz: 1.0,
        };
        let copy = c;
        assert_eq!(c, copy);
        let a = Approach {
            t: 1.0_f64,
            miss: 2.0,
            speed: 3.0,
        };
        let copy = a;
        assert_eq!(a, copy);
        let f = Frame {
            x: [1.0_f64, 0.0, 0.0],
            y: [0.0, 1.0, 0.0],
            z: [0.0, 0.0, 1.0],
        };
        let copy = f;
        assert_eq!(f, copy);
        let e = Encounter {
            xm: 1.0_f64,
            zm: 0.0,
            sxx: 1.0,
            sxz: 0.0,
            szz: 1.0,
        };
        let copy = e;
        assert_eq!(e, copy);
        let p = Principal2 {
            var_major: 2.0_f64,
            var_minor: 1.0,
            angle: 0.0,
        };
        let copy = p;
        assert_eq!(p, copy);
        let m = PcMax {
            pc: 0.1_f32,
            k: 2.0,
        };
        let copy = m;
        assert_eq!(m, copy);
    }
}
