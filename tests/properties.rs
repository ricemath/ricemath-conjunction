//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_conjunction::screen::{ellipsoid_duration, ellipsoid_entry_exit};
use ricemath_conjunction::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// An encounter with a positive definite covariance: `sxz` is below the geometric mean of the variances.
fn encounter(xm: f64, zm: f64, sxx: f64, szz: f64, rho: f64) -> Encounter<f64> {
    Encounter {
        xm,
        zm,
        sxx,
        sxz: rho * (sxx * szz).sqrt(),
        szz,
    }
}

/// The same encounter in units that are `k` times larger (lengths times `k`, variances times `k^2`).
fn scaled(e: Encounter<f64>, k: f64) -> Encounter<f64> {
    Encounter {
        xm: e.xm * k,
        zm: e.zm * k,
        sxx: e.sxx * k * k,
        sxz: e.sxz * k * k,
        szz: e.szz * k * k,
    }
}

const ENCOUNTER_LIMITS: [(f64, f64); 7] = [
    (-50.0, 50.0),
    (-50.0, 50.0),
    (1.0, 100.0),
    (1.0, 100.0),
    (-0.9, 0.9),
    (0.1, 3.0),
    (0.5, 20.0),
];

#[test]
fn the_normal_tail_and_its_quantile_are_inverse_functions() {
    law(11, [(1.0e-6, 0.999_999)], |[q]| {
        let x = normal::normal_upper_quantile(q).unwrap();
        close("tail", normal::normal_upper_tail(x).unwrap(), q, 1e-9);
    });
}

#[test]
fn the_normal_quantile_is_odd_around_one_half() {
    law(12, [(1.0e-6, 0.999_999)], |[p]| {
        let a = normal::normal_quantile(p).unwrap();
        let b = normal::normal_quantile(1.0 - p).unwrap();
        assert!((a + b).abs() <= 1e-9 * (1.0 + a.abs()), "{a:e} {b:e}");
    });
}

#[test]
fn the_normal_interval_is_symmetric_and_in_order() {
    law(14, [(0.01, 6.0), (-5.0, 5.0)], |[half, centre]| {
        let wide = normal_centred(centre, half).unwrap();
        let narrow = normal_centred(centre, half * 0.5).unwrap();
        assert!(narrow <= wide && (0.0..=1.0).contains(&wide));
        let zero = normal_centred(0.0, half).unwrap();
        close(
            "symmetric",
            normal_interval(-half, half).unwrap(),
            zero,
            1e-9,
        );
        close(
            "mirror",
            normal_interval(-half - 1.0, half).unwrap(),
            normal_interval(-half, half + 1.0).unwrap(),
            1e-9,
        );
    });
}

#[test]
fn the_closest_approach_does_not_depend_on_the_order_of_the_states() {
    law(
        15,
        [
            (-9.0e3, 9.0e3),
            (-9.0e3, 9.0e3),
            (-9.0e3, 9.0e3),
            (-9.0, 9.0),
            (1.0, 9.0),
            (-9.0, 9.0),
        ],
        |[x, y, z, u, v, w]| {
            let a = State {
                r: [x, y, z],
                v: [u, v, w],
            };
            let b = State {
                r: [0.0; 3],
                v: [0.0; 3],
            };
            let ab = closest_approach(a, b).unwrap();
            let ba = closest_approach(b, a).unwrap();
            close("speed", ab.speed, ba.speed, 1e-12);
            close("miss", ab.miss, ba.miss, 1e-9);
            assert!((ab.t - ba.t).abs() <= 1e-9 * (1.0 + ab.t.abs()));
            let f = encounter_frame(a, b).unwrap();
            let norm = |p: [f64; 3]| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
            for axis in [f.x, f.y, f.z] {
                close("unit axis", norm(axis), 1.0, 1e-9);
            }
        },
    );
}

#[test]
fn the_probability_does_not_change_with_the_unit_of_length() {
    law(16, ENCOUNTER_LIMITS, |[xm, zm, sxx, szz, rho, r, k]| {
        let e = encounter(xm, zm, sxx, szz, rho);
        let big = scaled(e, k);
        close(
            "small radius",
            pc_small_radius(big, r * k).unwrap(),
            pc_small_radius(e, r).unwrap(),
            1e-9,
        );
        close(
            "foster",
            pc_foster(big, r * k).unwrap(),
            pc_foster(e, r).unwrap(),
            1e-6,
        );
        close(
            "distance",
            mahalanobis_2d(big).unwrap(),
            mahalanobis_2d(e).unwrap(),
            1e-9,
        );
    });
}

#[test]
fn the_probability_is_in_range_and_grows_with_the_radius() {
    law(17, ENCOUNTER_LIMITS, |[xm, zm, sxx, szz, rho, r, _]| {
        let e = encounter(xm, zm, sxx, szz, rho);
        let small = pc_foster(e, r * 0.5).unwrap();
        let large = pc_foster(e, r).unwrap();
        assert!((0.0..=1.0).contains(&small) && small <= large * (1.0 + 1e-9) && large <= 1.0);
    });
}

#[test]
fn the_maximum_probability_is_not_below_the_probability() {
    law(18, ENCOUNTER_LIMITS, |[xm, zm, sxx, szz, rho, r, _]| {
        let e = encounter(xm, zm, sxx, szz, rho);
        let Ok(pc) = pc_small_radius(e, r * 0.1) else {
            return;
        };
        let Ok(max) = pc_max_small_radius(e, r * 0.1) else {
            return;
        };
        assert!(pc <= max.pc * (1.0 + 1e-9), "{pc:e} above {:e}", max.pc);
    });
}

#[test]
fn the_principal_variances_keep_the_trace_and_the_order() {
    law(
        19,
        [(0.5, 100.0), (-9.0, 9.0), (0.5, 100.0)],
        |[sxx, sxy, syy]| {
            let det = sxx * syy - sxy * sxy;
            if det <= 1e-6 {
                return;
            }
            let p = principal_2d(sxx, sxy, syy).unwrap();
            assert!(p.var_major >= p.var_minor);
            close("trace", p.var_major + p.var_minor, sxx + syy, 1e-12);
            close("determinant", p.var_major * p.var_minor, det, 1e-9);
        },
    );
}

#[test]
fn the_apsis_gap_is_symmetric() {
    law(
        20,
        [(7.0e3, 9.0e3), (0.0, 0.1), (7.0e3, 9.0e3), (0.0, 0.1)],
        |[a1, e1, a2, e2]| {
            let ab = apsis_gap(a1, e1, a2, e2).unwrap();
            let ba = apsis_gap(a2, e2, a1, e1).unwrap();
            assert!((ab - ba).abs() <= 1e-9 * (1.0 + ab.abs()), "{ab:e} {ba:e}");
        },
    );
}

#[test]
fn the_ellipsoid_duration_is_the_exit_minus_the_entry() {
    law(
        21,
        [
            (-5.0, 5.0),
            (-5.0, 5.0),
            (-5.0, 5.0),
            (0.5, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (10.0, 20.0),
        ],
        |[x, y, z, u, v, w, axis]| {
            let (dr, dv, axes) = ([x, y, z], [u, v, w], [axis, axis * 1.5, axis * 2.0]);
            let Ok([t0, t1]) = ellipsoid_entry_exit(dr, dv, axes) else {
                return;
            };
            assert!(t0 <= t1);
            close(
                "duration",
                ellipsoid_duration(dr, dv, axes).unwrap(),
                t1 - t0,
                1e-9,
            );
        },
    );
}

#[test]
fn the_distance_scales_with_the_covariance() {
    law(
        22,
        [
            (1.0, 9.0),
            (1.0, 9.0),
            (1.0, 9.0),
            (0.5, 4.0),
            (0.5, 4.0),
            (0.5, 4.0),
            (0.5, 8.0),
        ],
        |[x, y, z, a, b, c, k]| {
            let cov = |s: f64| Cov3 {
                xx: a * s,
                xy: 0.0,
                xz: 0.0,
                yy: b * s,
                yz: 0.0,
                zz: c * s,
            };
            let d = mahalanobis_3d_combined([x, y, z], cov(1.0)).unwrap();
            let e = mahalanobis_3d_combined([x, y, z], cov(k * k)).unwrap();
            close("scale", e * k, d, 1e-9);
        },
    );
}

#[test]
fn the_distance_tail_does_not_grow() {
    law(23, [(0.0, 8.0), (0.0, 2.0)], |[d, step]| {
        let near = mahalanobis_3d_tail(d).unwrap();
        let far = mahalanobis_3d_tail(d + step).unwrap();
        assert!(far <= near * (1.0 + 1e-12) && (0.0..=1.0).contains(&near));
    });
}
