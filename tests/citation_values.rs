//! Checks of the starting equations of the derivations in docs/methods (register rows of
//! the group CONJ-CITATIONS-FROM-PLACES-1). Each expected value is worked out in the test
//! from the equation named in the comment; no fixture file is used.
use ricemath_conjunction::alfano::{
    pc_max_major_axis, pc_max_orientation_scale, pc_small_radius_scaled,
};
use ricemath_conjunction::normal::{normal_upper_quantile, normal_upper_tail};
use ricemath_conjunction::{
    Cov3, Encounter, State, encounter_plane, pc_chan, pc_foster, pc_max_small_radius,
};

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs().max(1.0), "{a} vs {b}");
}

/// C2 = P C P^T: a position error along v drops out; the miss is normal to v.
#[test]
fn encounter_plane_projects_on_the_normal_plane() {
    let s1 = State {
        r: [0.0, 0.0, 0.0],
        v: [0.0, 0.0, 0.0],
    };
    let s2 = State {
        r: [3.0, 4.0, 100.0],
        v: [0.0, 0.0, -10.0],
    };
    let c1 = Cov3 {
        xx: 1.0,
        xy: 0.0,
        xz: 0.0,
        yy: 2.0,
        yz: 0.0,
        zz: 300.0,
    };
    let c0 = Cov3 {
        xx: 0.0,
        xy: 0.0,
        xz: 0.0,
        yy: 0.0,
        yz: 0.0,
        zz: 0.0,
    };
    let e = encounter_plane(s1, s2, c1, c0).unwrap();
    // axes x = (0.6, 0.8, 0), z = (-0.8, 0.6, 0)
    close(e.xm, 5.0, 1e-13);
    close(e.zm, 0.0, 1e-13);
    close(e.sxx, 0.36 + 0.64 * 2.0, 1e-13);
    close(e.sxz, -0.48 + 0.96, 1e-13);
    close(e.szz, 0.64 + 0.36 * 2.0, 1e-13);
}

fn round(s: f64) -> Encounter<f64> {
    Encounter {
        xm: 0.0,
        zm: 0.0,
        sxx: s * s,
        sxz: 0.0,
        szz: s * s,
    }
}

/// Zero miss and a round covariance: P = 1 - exp(-r^2 / (2 s^2)) (Foster) and the Chan
/// series has only its m = 0 term, the same value.
#[test]
fn foster_and_chan_match_the_round_closed_form() {
    let (s, r) = (2.0_f64, 3.0_f64);
    let want = 1.0 - (-r * r / (2.0 * s * s)).exp();
    close(pc_foster(round(s), r).unwrap(), want, 1e-12);
    close(pc_chan(round(s), r).unwrap(), want, 1e-12);
}

/// P(k) = r^2 exp(-d^2/(2k^2)) / (2 k^2 sqrt(det C)); dP/dk = 0 at k = d/sqrt 2.
#[test]
fn small_radius_maximum_is_a_stationary_point() {
    let e = Encounter {
        xm: 2.0,
        zm: 1.0,
        sxx: 4.0,
        sxz: 0.5,
        szz: 2.0,
    };
    let r = 0.1;
    let m = pc_max_small_radius(e, r).unwrap();
    let h = 1e-5_f64;
    let up = pc_small_radius_scaled(e, r, m.k + h).unwrap();
    let dn = pc_small_radius_scaled(e, r, m.k - h).unwrap();
    let at = pc_small_radius_scaled(e, r, m.k).unwrap();
    assert!((up - dn).abs() / (2.0 * h) <= 1e-8 * at);
    close(at, m.pc, 1e-12);
}

/// Major axis along the miss: the two maxima are r^2 e^(-1/2) / (2 rho s2) and
/// (r/rho)^2 (s1/s2) / e.
#[test]
fn orientation_maxima_match_the_closed_forms() {
    let e = Encounter {
        xm: 2.0,
        zm: 0.0,
        sxx: 9.0,
        sxz: 0.0,
        szz: 1.0,
    };
    let r = 0.2;
    let (rho, s1, s2) = (2.0_f64, 3.0_f64, 1.0_f64);
    let a = pc_max_major_axis(e, r).unwrap();
    close(a.pc, r * r * (-0.5_f64).exp() / (2.0 * rho * s2), 1e-12);
    close(a.k, rho / s1, 1e-12);
    let b = pc_max_orientation_scale(e, r).unwrap();
    close(
        b.pc,
        (r / rho).powi(2) * (s1 / s2) / core::f64::consts::E,
        1e-12,
    );
}

/// Q(x) - q = 0 at the result (Halley's equation).
#[test]
fn upper_quantile_solves_the_tail_equation() {
    for q in [1e-9, 0.01, 0.3, 0.5, 0.9] {
        let x = normal_upper_quantile(q).unwrap();
        close(normal_upper_tail(x).unwrap(), q, 1e-13);
    }
}
