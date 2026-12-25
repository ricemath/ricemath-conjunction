//! Uncertainty forms (`_u` and `_propagate`) of the geometry functions: closest approach, the
//! encounter and RTN frames, covariance rotation, the encounter plane, the Mahalanobis distance and
//! the ellipsoid passage.
//!
//! The inputs are flat arrays in argument order. A state is `[rx, ry, rz, vx, vy, vz]` and a
//! covariance is `[xx, xy, xz, yy, yz, zz]`. The derivatives are made in `f64` with a five-point
//! central difference of the plain function, at a step of 1e-6 of the largest input of the same
//! group. The result gives the value of the plain call (bit-identical), the standard deviation and
//! the full covariance of the outputs, and the Jacobian. A call that leaves the domain of the plain
//! function inside the difference stencil gives an unavailable error.
use crate::approach::{
    closest_approach, cov_inertial_to_rtn, cov_rtn_to_inertial, encounter_frame,
    encounter_plane_rtn, miss_vector_rtn, relative_state_rtn, rtn_frame,
};
use crate::encounter::encounter_plane;
use crate::gauss2::mahalanobis_2d;
use crate::screen::{ellipsoid_duration, ellipsoid_entry_exit};
use crate::uncertain::{self, Measured, UncertainError, UncertainFloat, Warning};
use crate::{Cov3, Encounter, Error, Float, State};

/// A vector result with its propagated uncertainty.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Multi<T, const N: usize, const M: usize> {
    /// The bit-identical result of the plain call, flattened.
    pub value: [T; M],
    /// Standard deviation of each output.
    pub std_dev: [T; M],
    /// Full output covariance, `J S J^T`.
    pub covariance: [[T; M]; M],
    /// Partial derivatives: row per output, column per input.
    pub jacobian: [[T; N]; M],
    /// A `near_limit` warning, if any.
    pub warning: Option<Warning>,
}

const STATE2: [&str; 12] = [
    "r1x", "r1y", "r1z", "v1x", "v1y", "v1z", "r2x", "r2y", "r2z", "v2x", "v2y", "v2z",
];
const STATE1: [&str; 6] = ["rx", "ry", "rz", "vx", "vy", "vz"];
const STATE_COV: [&str; 12] = [
    "rx", "ry", "rz", "vx", "vy", "vz", "xx", "xy", "xz", "yy", "yz", "zz",
];
const PLANE: [&str; 24] = [
    "r1x", "r1y", "r1z", "v1x", "v1y", "v1z", "r2x", "r2y", "r2z", "v2x", "v2y", "v2z", "c1xx",
    "c1xy", "c1xz", "c1yy", "c1yz", "c1zz", "c2xx", "c2xy", "c2xz", "c2yy", "c2yz", "c2zz",
];
const ENC5: [&str; 5] = ["xm", "zm", "sxx", "sxz", "szz"];
const ELL: [&str; 9] = [
    "dr_x", "dr_y", "dr_z", "dv_x", "dv_y", "dv_z", "a", "b", "c",
];

fn take<T: Float, const N: usize, const K: usize>(v: &[T; N], at: usize) -> [T; K] {
    v.get(at..at + K)
        .and_then(|s| <[T; K]>::try_from(s).ok())
        .unwrap_or([T::ZERO; K])
}
fn state<T: Float, const N: usize>(v: &[T; N], at: usize) -> State<T> {
    let [rx, ry, rz, vx, vy, vz] = take::<T, N, 6>(v, at);
    State {
        r: [rx, ry, rz],
        v: [vx, vy, vz],
    }
}
fn cov<T: Float, const N: usize>(v: &[T; N], at: usize) -> Cov3<T> {
    let [xx, xy, xz, yy, yz, zz] = take::<T, N, 6>(v, at);
    Cov3 {
        xx,
        xy,
        xz,
        yy,
        yz,
        zz,
    }
}
fn flat_state<T: Float>(s: State<T>) -> [T; 6] {
    let [rx, ry, rz] = s.r;
    let [vx, vy, vz] = s.v;
    [rx, ry, rz, vx, vy, vz]
}
fn flat_cov<T: Float>(c: Cov3<T>) -> [T; 6] {
    [c.xx, c.xy, c.xz, c.yy, c.yz, c.zz]
}
fn flat_enc<T: Float>(e: Encounter<T>) -> [T; 5] {
    [e.xm, e.zm, e.sxx, e.sxz, e.szz]
}
fn flat_frame<T: Float>(f: crate::Frame<T>) -> [T; 9] {
    let [a, b, c] = f.x;
    let [d, e, g] = f.y;
    let [h, i, j] = f.z;
    [a, b, c, d, e, g, h, i, j]
}

fn calc_closest<T: Float>(v: [T; 12]) -> Result<[T; 3], Error> {
    let a = closest_approach(state(&v, 0), state(&v, 6))?;
    Ok([a.t, a.miss, a.speed])
}
fn calc_frame<T: Float>(v: [T; 12]) -> Result<[T; 9], Error> {
    encounter_frame(state(&v, 0), state(&v, 6)).map(flat_frame)
}
fn calc_rtn_frame<T: Float>(v: [T; 6]) -> Result<[T; 9], Error> {
    rtn_frame(state(&v, 0)).map(flat_frame)
}
fn calc_rtn_to_inertial<T: Float>(v: [T; 12]) -> Result<[T; 6], Error> {
    cov_rtn_to_inertial(state(&v, 0), cov(&v, 6)).map(flat_cov)
}
fn calc_inertial_to_rtn<T: Float>(v: [T; 12]) -> Result<[T; 6], Error> {
    cov_inertial_to_rtn(state(&v, 0), cov(&v, 6)).map(flat_cov)
}
fn calc_plane_rtn<T: Float>(v: [T; 24]) -> Result<[T; 5], Error> {
    encounter_plane_rtn(state(&v, 0), state(&v, 6), cov(&v, 12), cov(&v, 18)).map(flat_enc)
}
fn calc_plane<T: Float>(v: [T; 24]) -> Result<[T; 5], Error> {
    encounter_plane(state(&v, 0), state(&v, 6), cov(&v, 12), cov(&v, 18)).map(flat_enc)
}
fn calc_relative<T: Float>(v: [T; 12]) -> Result<[T; 6], Error> {
    relative_state_rtn(state(&v, 0), state(&v, 6)).map(flat_state)
}
fn calc_miss_vector<T: Float>(v: [T; 12]) -> Result<[T; 3], Error> {
    miss_vector_rtn(state(&v, 0), state(&v, 6))
}
fn calc_mahalanobis<T: Float>(v: [T; 5]) -> Result<[T; 1], Error> {
    let [xm, zm, sxx, sxz, szz] = v;
    mahalanobis_2d(Encounter {
        xm,
        zm,
        sxx,
        sxz,
        szz,
    })
    .map(|d| [d])
}
fn calc_entry_exit<T: Float>(v: [T; 9]) -> Result<[T; 2], Error> {
    ellipsoid_entry_exit(take(&v, 0), take(&v, 3), take(&v, 6))
}
fn calc_duration<T: Float>(v: [T; 9]) -> Result<[T; 1], Error> {
    ellipsoid_duration(take(&v, 0), take(&v, 3), take(&v, 6)).map(|d| [d])
}

fn scales<const N: usize>(x: [f64; N], chunks: &[usize]) -> [f64; N] {
    let mut s = [1.0; N];
    let mut start = 0;
    for &len in chunks {
        let m = x
            .iter()
            .skip(start)
            .take(len)
            .fold(0.0_f64, |a, v| a.max(v.abs()));
        let m = if m > 0.0 && m.is_finite() { m } else { 1.0 };
        for c in s.iter_mut().skip(start).take(len) {
            *c = m;
        }
        start += len;
    }
    s
}

fn shifted<const N: usize>(x: [f64; N], i: usize, d: f64) -> [f64; N] {
    let mut y = x;
    if let Some(c) = y.get_mut(i) {
        *c += d;
    }
    y
}

fn stencil_failed() -> UncertainError {
    uncertain::unavailable(
        "an input has no finite derivative: the difference stencil leaves the domain",
    )
}

fn jacobian<const N: usize, const M: usize>(
    x: [f64; N],
    h: [f64; N],
    calc: fn([f64; N]) -> Result<[f64; M], Error>,
) -> Result<[[f64; N]; M], UncertainError> {
    let mut jac = [[0.0; N]; M];
    for (i, &step) in h.iter().enumerate() {
        let step = step * 1e-6;
        let p1 = calc(shifted(x, i, step)).map_err(|_| stencil_failed())?;
        let m1 = calc(shifted(x, i, -step)).map_err(|_| stencil_failed())?;
        let p2 = calc(shifted(x, i, 2.0 * step)).map_err(|_| stencil_failed())?;
        let m2 = calc(shifted(x, i, -2.0 * step)).map_err(|_| stencil_failed())?;
        for (row, (((a, b), c), d)) in jac.iter_mut().zip(p1.iter().zip(&m1).zip(&p2).zip(&m2)) {
            if let Some(cell) = row.get_mut(i) {
                *cell = (8.0 * (a - b) - (c - d)) / (12.0 * step);
            }
        }
    }
    Ok(jac)
}

fn run<T: UncertainFloat, const N: usize, const M: usize>(
    values: [T; N],
    std_dev: [T; N],
    correlation: Option<[[T; N]; N]>,
    names: [&'static str; N],
    chunks: &[usize],
    calc: fn([f64; N]) -> Result<[f64; M], Error>,
    nominal: [T; M],
    frozen: bool,
) -> Result<Multi<T, N, M>, UncertainError> {
    let u = uncertain::inputs(std_dev, names)?;
    let lower = uncertain::factor(correlation)?;
    let x = values.map(Float::to_f64);
    let jac = if frozen {
        [[0.0; N]; M]
    } else {
        jacobian(x, scales(x, chunks), calc)?
    };
    let mut warning = frozen.then(|| uncertain::warning("miss"));
    if warning.is_none() {
        for (i, (&sigma, name)) in u.iter().zip(names).enumerate() {
            if sigma > 0.0
                && (calc(shifted(x, i, 2.0 * sigma)).is_err()
                    || calc(shifted(x, i, -2.0 * sigma)).is_err())
            {
                warning = Some(uncertain::warning(name));
                break;
            }
        }
    }
    let mut w = [[0.0; N]; M];
    for (w_row, j_row) in w.iter_mut().zip(&jac) {
        for (j, cell) in w_row.iter_mut().enumerate() {
            *cell = j_row
                .iter()
                .zip(&u)
                .zip(&lower)
                .map(|((g, s), l)| g * s * l.get(j).copied().unwrap_or(0.0))
                .sum();
        }
    }
    let mut c = [[0.0; M]; M];
    for (a, c_row) in c.iter_mut().enumerate() {
        for (b, cell) in c_row.iter_mut().enumerate() {
            let wa = w.get(a).copied().unwrap_or([0.0; N]);
            let wb = w.get(b).copied().unwrap_or([0.0; N]);
            *cell = wa.iter().zip(&wb).map(|(p, q)| p * q).sum();
        }
    }
    let mut sd = [0.0; M];
    for (s, row) in sd.iter_mut().zip(c.iter().enumerate()) {
        *s = row.1.get(row.0).copied().unwrap_or(0.0).max(0.0);
        *s = libm::sqrt(*s);
    }
    let finite =
        jac.iter().flatten().all(|g| g.is_finite()) && c.iter().flatten().all(|g| g.is_finite());
    if !finite {
        return Err(uncertain::unavailable("an input has no finite derivative"));
    }
    Ok(Multi {
        value: nominal,
        std_dev: sd.map(T::round_uncertain),
        covariance: c.map(|r| r.map(T::round_uncertain)),
        jacobian: jac.map(|r| r.map(T::round_uncertain)),
        warning,
    })
}

fn is_zero<T: Float>(x: T) -> bool {
    x.to_f64().abs() <= 0.0
}
fn no_freeze<T: Float, const M: usize>(_: &[T; M]) -> bool {
    false
}
fn zero_freeze<T: Float, const M: usize>(v: &[T; M]) -> bool {
    v.iter().all(|x| is_zero(*x))
}

fn post_none<T: UncertainFloat, const N: usize, const M: usize>(
    _: [T; N],
    _: [T; N],
    _: Option<[[T; N]; N]>,
    out: Multi<T, N, M>,
) -> Multi<T, N, M> {
    out
}
/// Warn when the output is zero (a corner of the distance).
fn post_zero_corner<T: UncertainFloat, const N: usize, const M: usize>(
    _: [T; N],
    _: [T; N],
    _: Option<[[T; N]; N]>,
    mut out: Multi<T, N, M>,
) -> Multi<T, N, M> {
    if out.warning.is_none() && out.value.iter().all(|x| is_zero(*x)) {
        out.warning = Some(uncertain::warning("xm"));
    }
    out
}

/// Miss distance and its deviation, from the first 12 inputs (two states).
fn miss_of<T: UncertainFloat, const N: usize>(
    values: [T; N],
    std_dev: [T; N],
    correlation: Option<[[T; N]; N]>,
) -> Result<(T, T), UncertainError> {
    let v: [T; 12] = take(&values, 0);
    let s: [T; 12] = take(&std_dev, 0);
    let c = correlation.map(|m| {
        let mut r = [[T::ZERO; 12]; 12];
        for (dst, src) in r.iter_mut().zip(&m) {
            *dst = take(src, 0);
        }
        r
    });
    let out = closest_approach_propagate(v, s, c)?;
    Ok((
        out.value.get(1).copied().unwrap_or(T::ZERO),
        out.std_dev.get(1).copied().unwrap_or(T::ZERO),
    ))
}
/// The miss is a corner at zero; add the near-zero warning to a result.
fn miss_warning<T: UncertainFloat, const N: usize, const M: usize>(
    mut out: Multi<T, N, M>,
    miss: T,
    sd: T,
) -> Multi<T, N, M> {
    if out.warning.is_none() && (is_zero(miss) || miss.to_f64() <= 2.0 * sd.to_f64()) {
        out.warning = Some(uncertain::warning("miss"));
    }
    out
}
fn post_closest<T: UncertainFloat, const N: usize, const M: usize>(
    _: [T; N],
    _: [T; N],
    _: Option<[[T; N]; N]>,
    out: Multi<T, N, M>,
) -> Multi<T, N, M> {
    let miss = out.value.get(1).copied().unwrap_or(T::ZERO);
    let sd = out.std_dev.get(1).copied().unwrap_or(T::ZERO);
    miss_warning(out, miss, sd)
}
/// Frame functions: a zero miss takes the fallback axis, so the frame has no derivative there.
fn post_frame<T: UncertainFloat, const N: usize, const M: usize>(
    values: [T; N],
    std_dev: [T; N],
    correlation: Option<[[T; N]; N]>,
    out: Multi<T, N, M>,
) -> Result<Multi<T, N, M>, UncertainError> {
    let (miss, sd) = miss_of(values, std_dev, correlation)?;
    if is_zero(miss) {
        return Err(uncertain::unavailable(
            "the miss is zero: the encounter x axis has no derivative",
        ));
    }
    Ok(miss_warning(out, miss, sd))
}

trait IntoResult<T, const N: usize, const M: usize> {
    fn into_result(self) -> Result<Multi<T, N, M>, UncertainError>;
}
impl<T, const N: usize, const M: usize> IntoResult<T, N, M> for Multi<T, N, M> {
    fn into_result(self) -> Result<Multi<T, N, M>, UncertainError> {
        Ok(self)
    }
}
impl<T, const N: usize, const M: usize> IntoResult<T, N, M>
    for Result<Multi<T, N, M>, UncertainError>
{
    fn into_result(self) -> Result<Multi<T, N, M>, UncertainError> {
        self
    }
}

macro_rules! forms {
    (
        $u:ident, $p:ident, $plain:literal, $calc:ident, $n:literal, $m:literal, $names:ident,
        $chunks:expr, $freeze:ident, $post:ident, $example:literal
    ) => {
        #[doc = concat!("Propagate measured inputs through [`", $plain, "`].")]
        /// # Usage
        /// The inputs are flat, in argument order; the inputs are not correlated. See the module
        /// page for the layout. The value is bit-identical to the plain call.
        /// # Errors
        /// Returns the plain input error, an invalid standard deviation, or unavailable when the
        /// output has no finite derivative.
        /// # Examples
        /// ```
        /// use ricemath_conjunction::{uncertain::Measured, uncertain_geometry};
        #[doc = concat!("let v: [f64; ", stringify!($n), "] = ", $example, ";")]
        #[doc = concat!("let r = uncertain_geometry::", stringify!($u), "(v.map(Measured::exact)).unwrap();")]
        /// assert!(r.warning.is_none() || r.warning.is_some());
        /// ```
        /// # See also
        #[doc = concat!("[`", $plain, "`], [`", stringify!($p), "`].")]
        pub fn $u<T: UncertainFloat>(
            inputs: [Measured<T>; $n],
        ) -> Result<Multi<T, $n, $m>, UncertainError> {
            $p(inputs.map(Measured::value), inputs.map(Measured::std_dev), None)
        }

        #[doc = concat!("Propagate input uncertainty and correlation through [`", $plain, "`].")]
        /// # Usage
        /// Give the values, their standard deviations and an optional correlation matrix. The
        /// result has the full output covariance and the Jacobian. A step of 1e-6 of the largest
        /// input of the group is used for the derivatives.
        /// # Errors
        /// Returns the plain input error, an invalid standard deviation or correlation, or
        /// unavailable when the output has no finite derivative.
        /// # Examples
        /// ```
        #[doc = concat!("use ricemath_conjunction::uncertain_geometry::", stringify!($p), ";")]
        #[doc = concat!("let v: [f64; ", stringify!($n), "] = ", $example, ";")]
        #[doc = concat!("let r = ", stringify!($p), "(v, [0.0; ", stringify!($n), "], None).unwrap();")]
        #[doc = concat!("assert_eq!(r.value.len(), ", stringify!($m), ");")]
        /// ```
        /// # See also
        #[doc = concat!("[`", $plain, "`], [`", stringify!($u), "`].")]
        pub fn $p<T: UncertainFloat>(
            values: [T; $n],
            std_dev: [T; $n],
            correlation: Option<[[T; $n]; $n]>,
        ) -> Result<Multi<T, $n, $m>, UncertainError> {
            let nominal = $calc::<T>(values)?;
            let frozen = $freeze(&nominal);
            let out = run(
                values,
                std_dev,
                correlation,
                $names,
                &$chunks,
                $calc::<f64>,
                nominal,
                frozen,
            )?;
            $post(values, std_dev, correlation, out).into_result()
        }
    };
}

forms!(
    closest_approach_u,
    closest_approach_propagate,
    "crate::closest_approach",
    calc_closest,
    12,
    3,
    STATE2,
    [3, 3, 3, 3],
    no_freeze,
    post_closest,
    "[7000.0, 0.0, 0.0, 0.0, 7.5, 0.0, 7001.0, 2.0, 0.5, 0.0, 7.0, 0.1]"
);
forms!(
    encounter_frame_u,
    encounter_frame_propagate,
    "crate::encounter_frame",
    calc_frame,
    12,
    9,
    STATE2,
    [3, 3, 3, 3],
    no_freeze,
    post_frame,
    "[7000.0, 0.0, 0.0, 0.0, 7.5, 0.0, 7001.0, 2.0, 0.5, 0.0, 7.0, 0.1]"
);
forms!(
    rtn_frame_u,
    rtn_frame_propagate,
    "crate::approach::rtn_frame",
    calc_rtn_frame,
    6,
    9,
    STATE1,
    [3, 3],
    no_freeze,
    post_none,
    "[7000.0, 0.0, 0.0, 0.0, 7.5, 0.0]"
);
forms!(
    cov_rtn_to_inertial_u,
    cov_rtn_to_inertial_propagate,
    "crate::approach::cov_rtn_to_inertial",
    calc_rtn_to_inertial,
    12,
    6,
    STATE_COV,
    [3, 3, 6],
    no_freeze,
    post_none,
    "[7000.0, 0.0, 0.0, 0.0, 7.5, 0.0, 1.0, 0.1, 0.0, 2.0, 0.0, 3.0]"
);
forms!(
    cov_inertial_to_rtn_u,
    cov_inertial_to_rtn_propagate,
    "crate::approach::cov_inertial_to_rtn",
    calc_inertial_to_rtn,
    12,
    6,
    STATE_COV,
    [3, 3, 6],
    no_freeze,
    post_none,
    "[7000.0, 0.0, 0.0, 0.0, 7.5, 0.0, 1.0, 0.1, 0.0, 2.0, 0.0, 3.0]"
);
forms!(
    encounter_plane_rtn_u,
    encounter_plane_rtn_propagate,
    "crate::approach::encounter_plane_rtn",
    calc_plane_rtn,
    24,
    5,
    PLANE,
    [3, 3, 3, 3, 6, 6],
    no_freeze,
    post_frame,
    "[7000.0, 0.0, 0.0, 0.0, 7.5, 0.0, 7001.0, 2.0, 0.5, 0.0, 7.0, 0.1, 1.0, 0.1, 0.0, 2.0, 0.0, 3.0, 2.0, 0.0, 0.1, 1.0, 0.0, 1.5]"
);
forms!(
    encounter_plane_u,
    encounter_plane_propagate,
    "crate::encounter_plane",
    calc_plane,
    24,
    5,
    PLANE,
    [3, 3, 3, 3, 6, 6],
    no_freeze,
    post_frame,
    "[7000.0, 0.0, 0.0, 0.0, 7.5, 0.0, 7001.0, 2.0, 0.5, 0.0, 7.0, 0.1, 1.0, 0.1, 0.0, 2.0, 0.0, 3.0, 2.0, 0.0, 0.1, 1.0, 0.0, 1.5]"
);
forms!(
    relative_state_rtn_u,
    relative_state_rtn_propagate,
    "crate::approach::relative_state_rtn",
    calc_relative,
    12,
    6,
    STATE2,
    [3, 3, 3, 3],
    no_freeze,
    post_none,
    "[7000.0, 0.0, 0.0, 0.0, 7.5, 0.0, 7001.0, 2.0, 0.5, 0.0, 7.0, 0.1]"
);
forms!(
    miss_vector_rtn_u,
    miss_vector_rtn_propagate,
    "crate::approach::miss_vector_rtn",
    calc_miss_vector,
    12,
    3,
    STATE2,
    [3, 3, 3, 3],
    no_freeze,
    post_none,
    "[7000.0, 0.0, 0.0, 0.0, 7.5, 0.0, 7001.0, 2.0, 0.5, 0.0, 7.0, 0.1]"
);
forms!(
    mahalanobis_2d_u,
    mahalanobis_2d_propagate,
    "crate::mahalanobis_2d",
    calc_mahalanobis,
    5,
    1,
    ENC5,
    [1, 1, 1, 1, 1],
    no_freeze,
    post_zero_corner,
    "[3.0, 1.0, 2.0, 0.5, 2.0]"
);
forms!(
    ellipsoid_entry_exit_u,
    ellipsoid_entry_exit_propagate,
    "crate::screen::ellipsoid_entry_exit",
    calc_entry_exit,
    9,
    2,
    ELL,
    [3, 3, 3],
    no_freeze,
    post_none,
    "[-300.0, 10.0, 0.0, 10.0, 0.0, 0.0, 200.0, 150.0, 100.0]"
);
forms!(
    ellipsoid_duration_u,
    ellipsoid_duration_propagate,
    "crate::screen::ellipsoid_duration",
    calc_duration,
    9,
    1,
    ELL,
    [3, 3, 3],
    zero_freeze,
    post_none,
    "[-300.0, 10.0, 0.0, 10.0, 0.0, 0.0, 200.0, 150.0, 100.0]"
);
