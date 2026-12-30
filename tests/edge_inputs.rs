//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_conjunction::monte_carlo::pc_monte_carlo;
use ricemath_conjunction::*;
use ricemath_conjunction::{alfano, approach, normal, screen};
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

fn enc(xm: f64, zm: f64, sxx: f64, sxz: f64, szz: f64) -> Encounter<f64> {
    Encounter {
        xm,
        zm,
        sxx,
        sxz,
        szz,
    }
}

fn st(r0: f64, r1: f64, r2: f64, v0: f64, v1: f64, v2: f64) -> State<f64> {
    State {
        r: [r0, r1, r2],
        v: [v0, v1, v2],
    }
}

fn cov(xx: f64, xy: f64, xz: f64, yy: f64, yz: f64, zz: f64) -> Cov3<f64> {
    Cov3 {
        xx,
        xy,
        xz,
        yy,
        yz,
        zz,
    }
}

#[test]
fn encounter_plane_functions() {
    sweeps! {
        // name(argument = good value, ...) => call;
        pc_max_small_radius(a = 1.0, b = 2.0, c = 4.0, d = 1.0, e = 3.0, r = 1.0) => pc_max_small_radius(enc(a, b, c, d, e), r);
        pc_orientation_bounds(a = 1.0, b = 2.0, c = 4.0, d = 1.0, e = 3.0, r = 1.0) => alfano::pc_orientation_bounds(enc(a, b, c, d, e), r);
        pc_max_major_axis(a = 1.0, b = 2.0, c = 4.0, d = 1.0, e = 3.0, r = 1.0) => alfano::pc_max_major_axis(enc(a, b, c, d, e), r);
        pc_max_orientation_scale(a = 1.0, b = 2.0, c = 4.0, d = 1.0, e = 3.0, r = 1.0) => alfano::pc_max_orientation_scale(enc(a, b, c, d, e), r);
        pc_small_radius_scaled(a = 1.0, b = 2.0, c = 4.0, d = 1.0, e = 3.0, r = 1.0, k = 1.5) => alfano::pc_small_radius_scaled(enc(a, b, c, d, e), r, k);
        pc_dilution_scales(a = 1.0, b = 2.0, c = 4.0, d = 1.0, e = 3.0, r = 1.0, t = 0.001) => alfano::pc_dilution_scales(enc(a, b, c, d, e), r, t);
        pc_chan(a = 1.0, b = 2.0, c = 4.0, d = 1.0, e = 3.0, r = 1.0) => pc_chan(enc(a, b, c, d, e), r);
        pc_foster(a = 1.0, b = 2.0, c = 4.0, d = 1.0, e = 3.0, r = 1.0) => pc_foster(enc(a, b, c, d, e), r);
        pc_small_radius(a = 1.0, b = 2.0, c = 4.0, d = 1.0, e = 3.0, r = 1.0) => pc_small_radius(enc(a, b, c, d, e), r);
        pc_equal_area_square(a = 1.0, b = 2.0, c = 4.0, d = 1.0, e = 3.0, r = 1.0) => pc_equal_area_square(enc(a, b, c, d, e), r);
        mahalanobis_2d(a = 1.0, b = 2.0, c = 4.0, d = 1.0, e = 3.0) => mahalanobis_2d(enc(a, b, c, d, e));
        principal_2d(a = 4.0, b = 1.0, c = 3.0) => principal_2d(a, b, c);
    }
}

#[test]
fn state_functions() {
    sweeps! {
        closest_approach(a = 7000.0, b = 1.0, c = 0.5, d = 0.1, e = -7.5, f = 0.2, g = 7000.0, h = 0.0, i = 0.0, j = 0.0, k = 7.5, l = 0.0)
            => closest_approach(st(a, b, c, d, e, f), st(g, h, i, j, k, l));
        encounter_frame(a = 7000.0, b = 1.0, c = 0.5, d = 0.1, e = -7.5, f = 0.2, g = 7000.0, h = 0.0, i = 0.0, j = 0.0, k = 7.5, l = 0.0)
            => encounter_frame(st(a, b, c, d, e, f), st(g, h, i, j, k, l));
        relative_state_rtn(a = 7000.0, b = 1.0, c = 0.5, d = 0.1, e = -7.5, f = 0.2, g = 7000.0, h = 0.0, i = 0.0, j = 0.0, k = 7.5, l = 0.0)
            => approach::relative_state_rtn(st(a, b, c, d, e, f), st(g, h, i, j, k, l));
        miss_vector_rtn(a = 7000.0, b = 1.0, c = 0.5, d = 0.1, e = -7.5, f = 0.2, g = 7000.0, h = 0.0, i = 0.0, j = 0.0, k = 7.5, l = 0.0)
            => approach::miss_vector_rtn(st(a, b, c, d, e, f), st(g, h, i, j, k, l));
        rtn_frame(a = 7000.0, b = 1.0, c = 0.5, d = 0.1, e = -7.5, f = 0.2)
            => approach::rtn_frame(st(a, b, c, d, e, f));
        cov_rtn_to_inertial(a = 7000.0, b = 1.0, c = 0.5, d = 0.1, e = -7.5, f = 0.2, p = 4.0, q = 0.0, r = 0.0, s = 3.0, t = 0.0, u = 2.0)
            => approach::cov_rtn_to_inertial(st(a, b, c, d, e, f), cov(p, q, r, s, t, u));
        cov_inertial_to_rtn(a = 7000.0, b = 1.0, c = 0.5, d = 0.1, e = -7.5, f = 0.2, p = 4.0, q = 0.0, r = 0.0, s = 3.0, t = 0.0, u = 2.0)
            => approach::cov_inertial_to_rtn(st(a, b, c, d, e, f), cov(p, q, r, s, t, u));
    }
}

#[test]
fn covariance_functions() {
    sweeps! {
        encounter_plane(a = 7000.0, b = 1.0, c = 0.5, d = 0.1, e = -7.5, f = 0.2, g = 7000.0, h = 0.0, i = 0.0, j = 0.0, k = 7.5, l = 0.0,
            p = 4.0, q = 0.0, r = 0.0, s = 3.0, t = 0.0, u = 2.0)
            => encounter_plane(st(a, b, c, d, e, f), st(g, h, i, j, k, l), cov(p, q, r, s, t, u), cov(p, q, r, s, t, u));
        encounter_plane_rtn(a = 7000.0, b = 1.0, c = 0.5, d = 0.1, e = -7.5, f = 0.2, g = 7000.0, h = 0.0, i = 0.0, j = 0.0, k = 7.5, l = 0.0,
            p = 4.0, q = 0.0, r = 0.0, s = 3.0, t = 0.0, u = 2.0)
            => approach::encounter_plane_rtn(st(a, b, c, d, e, f), st(g, h, i, j, k, l), cov(p, q, r, s, t, u), cov(p, q, r, s, t, u));
        mahalanobis_3d(a = 1.0, b = 2.0, c = 3.0, d = 0.0, e = 0.0, f = 0.0, p = 4.0, q = 0.0, r = 0.0, s = 3.0, t = 0.0, u = 2.0)
            => mahalanobis_3d([a, b, c], [d, e, f], cov(p, q, r, s, t, u), cov(u, t, s, r, q, p));
        mahalanobis_3d_combined(a = 1.0, b = 2.0, c = 3.0, p = 4.0, q = 0.0, r = 0.0, s = 3.0, t = 0.0, u = 2.0)
            => mahalanobis_3d_combined([a, b, c], cov(p, q, r, s, t, u));
        mahalanobis_3d_tail(a = 2.0) => mahalanobis_3d_tail(a);
    }
}

#[test]
fn scalar_functions() {
    sweeps! {
        normal_interval(a = -1.0, b = 2.0) => normal_interval(a, b);
        normal_centred(a = 0.5, b = 2.0) => normal_centred(a, b);
        normal_upper_tail(a = 1.5) => normal::normal_upper_tail(a);
        normal_upper_quantile(a = 0.3) => normal::normal_upper_quantile(a);
        normal_quantile(a = 0.3) => normal::normal_quantile(a);
        apsis_gap(a = 7000.0, b = 0.01, c = 7100.0, d = 0.02) => apsis_gap(a, b, c, d);
        encounter_duration(a = 1.0, b = 7.5, c = 10.0) => encounter_duration(a, b, c);
        ellipsoid_entry_exit(a = 1.0, b = 2.0, c = 3.0, d = 0.5, e = 0.1, f = 0.2, g = 10.0, h = 20.0, i = 30.0)
            => screen::ellipsoid_entry_exit([a, b, c], [d, e, f], [g, h, i]);
        ellipsoid_duration(a = 1.0, b = 2.0, c = 3.0, d = 0.5, e = 0.1, f = 0.2, g = 10.0, h = 20.0, i = 30.0)
            => screen::ellipsoid_duration([a, b, c], [d, e, f], [g, h, i]);
        gauss2_pc_small_radius_alias(a = 1.0, b = 2.0, c = 4.0, d = 1.0, e = 3.0, r = 1.0) => pc_small_radius(enc(a, b, c, d, e), r);
    }
}

#[test]
fn monte_carlo_function() {
    sweeps! {
        pc_monte_carlo(a = 0.0, b = 0.0, c = 0.0, d = 0.0, e = 1.0, f = 0.0, r = 1.0, al = 0.05,
            p = 1.0, q = 2.0, s = 3.0, t = 1.0, u = 2.0, w = 3.0, z = 0.5)
            => pc_monte_carlo(
                st(a, b, c, d, e, f),
                diagonal([p, q, s, t, u, w]),
                r,
                &[z, -z, 0.1, 0.2, 0.3, 0.4, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                al,
            );
    }
}

fn diagonal(d: [f64; 6]) -> [[f64; 6]; 6] {
    let mut m = [[0.0; 6]; 6];
    for (i, x) in d.into_iter().enumerate() {
        m[i][i] = x;
    }
    m
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let s = st(0.0, 0.0, 0.0, 0.0, 1.0, 0.0);
    let m = diagonal([1.0; 6]);
    for normals in [
        &[][..],
        &[0.5][..],
        &[0.5; 5][..],
        &[0.5; 7][..],
        &[0.5; 13][..],
    ] {
        run("pc_monte_carlo", &[], || {
            pc_monte_carlo(s, m, 1.0, normals, 0.05)
        });
    }
    // A list of 6 good draws is one sample and must work.
    assert!(pc_monte_carlo(s, m, 1.0, &[0.5; 6], 0.05).is_ok());
}

// not here: batch_kernel: takes no argument and gives a text
// not here: batch_force_scalar: takes a bool and gives nothing
// not here: error_kind: takes an error value, not a number, and gives a code
// not here: error_kind_name: gives a text
// not here: note_text: gives a text
// not here: version: gives a text
