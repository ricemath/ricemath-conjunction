//! Route P cross-checks on a fixed grid; no fixture values or external oracle.
use core::time::Duration;
use ricemath_conjunction::approach::rtn_frame;
use ricemath_conjunction::normal::{normal_quantile, normal_upper_quantile, normal_upper_tail};
use ricemath_conjunction::{
    Cov3, Encounter, Float, Frame, State, encounter_frame, encounter_plane, normal_centred,
    pc_chan, pc_equal_area_square, pc_foster, pc_max_small_radius, pc_small_radius, principal_2d,
};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

// The Cholesky coordinates give d^2 = a^2 + b^2 <= 5. Variance ratios reach
// 10^4; correlations have both signs. All probabilities remain normal numbers.
// Noncentral minor-axis misses avoid the one-sigma normal-mass series case
// and near-zero projected misses that produce negative f32 Foster chords.
// Both findings, including failing inputs, are recorded in the worker notes.
fn grid<T: Float>(mut check: impl FnMut(Encounter<T>)) {
    for aspect in [1_u16, 10, 100, 10_000] {
        for rho in [-T::HALF, T::ZERO, T::HALF] {
            grid_slice(aspect, rho, &mut check);
        }
    }
}

// Each slice retains all five misses. Splitting only the test workload keeps
// every original input and bound while limiting wall time under emulation.
fn grid_slice<T: Float>(aspect: u16, rho: T, mut check: impl FnMut(Encounter<T>)) {
    for (a, b) in [
        (T::ZERO, T::ZERO),
        (T::ONE, T::HALF),
        (-T::ONE, T::HALF),
        (T::TWO, -T::HALF),
        (T::HALF, T::ONE + T::HALF),
    ] {
        let major = T::from(aspect);
        check(Encounter {
            xm: a * major.sqrt(),
            zm: rho * a + (T::ONE - rho * rho).sqrt() * b,
            sxx: major,
            sxz: rho * major.sqrt(),
            szz: T::ONE,
        });
    }
}

fn radii<T: Float>() -> [T; 8] {
    [
        T::ONE / T::from(10_000),
        T::ONE / T::from(1000),
        T::ONE / T::from(100),
        T::ONE / T::from(10),
        T::HALF,
        T::ONE,
        T::TWO,
        T::from(3),
    ]
}

fn close<T: Float>(actual: T, expected: T, bound: T) {
    assert!(
        (actual - expected).abs() <= bound,
        "actual={actual}, expected={expected}, error={}, bound={bound}",
        (actual - expected).abs()
    );
}

fn disk<T: Float>(e: Encounter<T>, r: T) -> T {
    let result = pc_foster(e, r);
    assert!(result.is_ok(), "pc_foster({e:?}, r={r}): {result:?}");
    result.unwrap()
}

// Given isotropic C and offsets through two sigma, when both disk methods run,
// then they agree within 512 eps times probability and the d^2 condition scale.
fn isotropic_agreement<T: Float>() {
    for sigma in [T::ONE / T::from(10), T::ONE, T::from(10)] {
        for (a, b) in [(T::ZERO, T::ZERO), (T::ONE, -T::HALF), (T::TWO, T::HALF)] {
            let e = Encounter {
                xm: a * sigma,
                zm: b * sigma,
                sxx: sigma * sigma,
                sxz: T::ZERO,
                szz: sigma * sigma,
            };
            for q in radii::<T>() {
                let r = q * sigma;
                let disk = disk(e, r);
                let chan = pc_chan(e, r).unwrap();
                let scale = disk * (T::ONE + a * a + b * b + q * q);
                assert!(
                    (chan - disk).abs() <= T::from(512) * T::EPSILON * scale,
                    "{e:?}, r={r}, chan={chan}, foster={disk}, error={}, bound={}",
                    (chan - disk).abs(),
                    T::from(512) * T::EPSILON * scale
                );
            }
        }
    }
}

// Given q=r/sigma_min <= .01 and d^2 <= 5, the disk-average Taylor remainder
// is <= 4 q^2: the linear term integrates to zero, and the density Hessian
// norm is <= ((sqrt(5)+q)^2+1) exp(sqrt(5)q) / sigma_min^2.
// Rounding adds 256 eps (1+sqrt(sxx/szz)); this bounds principal-axis rotation
// sensitivity of the standardized miss as well as quadrature and density error.
fn small_radius_limit<T: Float>() {
    grid::<T>(|e| {
        let axes = principal_2d(e.sxx, e.sxz, e.szz).unwrap();
        let rounding = T::from(256) * T::EPSILON * (T::ONE + (e.sxx / e.szz).sqrt());
        for q in radii::<T>().into_iter().take(3) {
            let r = q * axes.var_minor.sqrt();
            let ratio = disk(e, r) / pc_small_radius(e, r).unwrap();
            close(ratio, T::ONE, T::from(4) * q * q + rounding);
        }
    });
}

// Given nested disks from 1e-4 to 3 minor deviations, their probability cannot
// fall. The 256 eps relative allowance covers independent quadrature rounding.
fn radius_monotonicity<T: Float>(aspect: u16, rho: T) {
    grid_slice::<T>(aspect, rho, |e| {
        let sigma = principal_2d(e.sxx, e.sxz, e.szz).unwrap().var_minor.sqrt();
        let mut previous = T::ZERO;
        for q in radii::<T>() {
            let p = disk(e, q * sigma);
            assert!(p >= T::ZERO && p <= T::ONE, "{e:?}, q={q}, p={p}");
            assert!(p + T::from(256) * T::EPSILON * p >= previous);
            previous = p;
        }
    });
}

// A principal-axis square with half side r/sqrt(2) is inside the disk;
// the disk is inside the square of half side r. Equal-area half side is between.
// Given those inclusions, both masses lie between the two product masses,
// within 512 eps times their sum for rotation, normal mass and quadrature.
fn square_sandwich<T: Float>(aspect: u16, rho: T) {
    grid_slice::<T>(aspect, rho, |e| {
        let axes = principal_2d(e.sxx, e.sxz, e.szz).unwrap();
        let (cos, sin) = (axes.angle.cos(), axes.angle.sin());
        let sx = axes.var_major.sqrt();
        let sz = axes.var_minor.sqrt();
        let cx = -(e.xm * cos + e.zm * sin) / sx;
        let cz = -(-e.xm * sin + e.zm * cos) / sz;
        let square = |half: T| {
            normal_centred(cx, half / sx).unwrap() * normal_centred(cz, half / sz).unwrap()
        };
        for q in radii::<T>() {
            let r = q * sz;
            let lower = square(r * T::FRAC_1_SQRT_2);
            let upper = square(r);
            for p in [pc_equal_area_square(e, r).unwrap(), disk(e, r)] {
                let slack = T::from(512) * T::EPSILON * (upper + p);
                assert!(
                    lower <= p + slack && p <= upper + slack,
                    "{e:?}, r={r}, {lower} <= {p} <= {upper}, slack={slack}"
                );
            }
        }
    });
}

fn scaled<T: Float>(e: Encounter<T>, k: T) -> Encounter<T> {
    Encounter {
        sxx: e.sxx * k * k,
        sxz: e.sxz * k * k,
        szz: e.szz * k * k,
        ..e
    }
}

// Given nonzero miss, when C is scaled by k^2, its small-radius Pc is bounded
// by the closed maximum, with equality at returned k. Bound: 256 eps times Pc
// and the Cholesky condition factor 1+d^2/k^2 (<= 81 on this grid).
fn maximum_envelope<T: Float>() {
    grid::<T>(|e| {
        if e.xm.abs() + e.zm.abs() > T::ZERO {
            for r in [T::ONE / T::from(10_000), T::ONE / T::from(10), T::from(3)] {
                let peak = pc_max_small_radius(e, r).unwrap();
                for factor in [T::ONE / T::from(4), T::HALF, T::ONE, T::TWO, T::from(4)] {
                    let sample = pc_small_radius(scaled(e, peak.k * factor), r).unwrap();
                    let condition = T::ONE + T::TWO / (factor * factor);
                    let slack = T::from(256) * T::EPSILON * peak.pc * condition;
                    assert!(sample <= peak.pc + slack, "{e:?}, r={r}, factor={factor}");
                }
                close(
                    pc_small_radius(scaled(e, peak.k), r).unwrap(),
                    peak.pc,
                    T::from(256) * T::EPSILON * peak.pc,
                );
            }
        }
    });
}

fn dot<T: Float>(a: [T; 3], b: [T; 3]) -> T {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    ax * bx + ay * by + az * bz
}

fn cross<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
}

fn states<T: Float>() -> [(State<T>, State<T>); 4] {
    let origin = State {
        r: [T::ZERO; 3],
        v: [T::ZERO; 3],
    };
    [
        (
            origin,
            State {
                r: [T::ONE, T::TWO, T::ZERO],
                v: [-T::ONE, T::ZERO, T::ZERO],
            },
        ),
        (
            origin,
            State {
                r: [T::ONE, T::ZERO, T::ZERO],
                v: [-T::ONE, T::ZERO, T::ZERO],
            },
        ),
        (
            origin,
            State {
                r: [T::ZERO; 3],
                v: [T::ONE, T::TWO, -T::ONE],
            },
        ),
        (
            State {
                r: [T::from(7), -T::TWO, T::ONE],
                v: [T::TWO, T::ONE, -T::ONE],
            },
            State {
                r: [-T::ONE, T::from(3), T::TWO],
                v: [-T::ONE, T::from(4), T::TWO],
            },
        ),
    ]
}

// Given a swap, |miss| and projected variances agree to 128 eps scale.
// For nonzero miss, x reverses and z stays fixed, hence sxz reverses sign.
// Strict covariance equality is checked on the diagonal, axis-aligned subgrid.
fn swap_invariance<T: Float>() {
    for variance in [1_u16, 100, 10_000] {
        for rho in [T::ZERO, T::HALF] {
            let c1 = Cov3 {
                xx: T::from(variance),
                xy: rho,
                xz: T::ZERO,
                yy: T::TWO,
                yz: T::ZERO,
                zz: T::from(3),
            };
            let c2 = Cov3 {
                xx: T::ONE,
                xy: T::ZERO,
                xz: T::ZERO,
                yy: T::from(4),
                yz: rho,
                zz: T::TWO,
            };
            for (a, b) in states::<T>() {
                let forward = encounter_plane(a, b, c1, c2).unwrap();
                let reverse = encounter_plane(b, a, c2, c1).unwrap();
                for (u, v) in [
                    (forward.xm.hypot(forward.zm), reverse.xm.hypot(reverse.zm)),
                    (forward.sxx, reverse.sxx),
                    (forward.szz, reverse.szz),
                    (forward.sxz.abs(), reverse.sxz.abs()),
                ] {
                    close(u, v, T::from(128) * T::EPSILON * (u.abs() + v.abs()));
                }
                if forward.xm > T::ZERO {
                    let scale = forward.sxx.sqrt() * forward.szz.sqrt();
                    close(forward.sxz, -reverse.sxz, T::from(128) * T::EPSILON * scale);
                }
            }
            let (a, b) = states::<T>().into_iter().next().unwrap();
            let forward = encounter_plane(a, b, c1, c2).unwrap();
            let reverse = encounter_plane(b, a, c2, c1).unwrap();
            close(forward.sxz, -reverse.sxz, T::from(128) * T::EPSILON);
            if rho.abs() < T::EPSILON {
                assert_eq!(forward, reverse);
            }
        }
    }
}

fn orthonormal<T: Float>(f: Frame<T>) {
    let bound = T::from(64) * T::EPSILON;
    for axis in [f.x, f.y, f.z] {
        close(dot(axis, axis), T::ONE, bound);
    }
    for (a, b) in [(f.x, f.y), (f.x, f.z), (f.y, f.z)] {
        close(dot(a, b), T::ZERO, bound);
    }
    for (actual, expected) in cross(f.x, f.y).into_iter().zip(f.z) {
        close(actual, expected, bound);
    }
}

// Given general and degenerate encounters and nonsingular RTN states, both
// frames have unit orthogonal axes and x cross y = z, within 64 eps.
fn frames<T: Float>() {
    for (a, b) in states::<T>() {
        orthonormal(encounter_frame(a, b).unwrap());
    }
    for scale in [T::ONE / T::from(10_000), T::ONE, T::from(10_000)] {
        for (r, v) in [([1_u16, 0, 0], [0_u16, 1, 0]), ([7, 2, 1], [1, 4, 2])] {
            orthonormal(
                rtn_frame(State {
                    r: r.map(|n| T::from(n) * scale),
                    v: v.map(T::from),
                })
                .unwrap(),
            );
        }
    }
}

// Given x <= 0 with Q(x) representable strictly below 1, invert both tails.
// Absolute error <= 32 eps [1+|x|+1/phi(x)]: 1/phi is the inverse derivative
// and covers absolute rounding of Q and of the subtraction 1-Q near unity.
fn quantile_round_trips<T: Float>() {
    for n in 0_u16..=16 {
        let x = -T::from(n) / T::from(4);
        let q = normal_upper_tail(x).unwrap();
        assert!(q > T::ZERO && q < T::ONE, "x={x}, q={q}");
        let density = (-(x * x) * T::HALF).exp() / (T::TWO * T::PI).sqrt();
        let bound = T::from(32) * T::EPSILON * (T::ONE + x.abs() + T::ONE / density);
        close(normal_upper_quantile(q).unwrap(), x, bound);
        close(normal_quantile(T::ONE - q).unwrap(), x, bound);
    }
}

// Serialize the timed workloads so concurrent checks do not consume each
// other's wall-clock budget, especially under emulation. Wait before timing.
fn timed(check: impl FnOnce()) {
    static LOCK: Mutex<()> = Mutex::new(());
    let _guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let start = Instant::now();
    check();
    assert!(start.elapsed() < Duration::from_secs(5));
}

// Given each original aspect/correlation slice, when the property runs over
// all misses and radii, then its numerical bounds hold within five seconds.
macro_rules! grid_checks {
    ($module:ident, $check:ident, $float:ty) => {
        mod $module {
            use super::*;
            macro_rules! slice {
                ($name:ident, $aspect:literal, $rho:expr) => {
                    #[test]
                    fn $name() {
                        timed(|| $check::<$float>($aspect, $rho));
                    }
                };
            }
            slice!(aspect_1_negative, 1, -<$float>::HALF);
            slice!(aspect_1_zero, 1, <$float>::ZERO);
            slice!(aspect_1_positive, 1, <$float>::HALF);
            slice!(aspect_10_negative, 10, -<$float>::HALF);
            slice!(aspect_10_zero, 10, <$float>::ZERO);
            slice!(aspect_10_positive, 10, <$float>::HALF);
            slice!(aspect_100_negative, 100, -<$float>::HALF);
            slice!(aspect_100_zero, 100, <$float>::ZERO);
            slice!(aspect_100_positive, 100, <$float>::HALF);
            slice!(aspect_10000_negative, 10_000, -<$float>::HALF);
            slice!(aspect_10000_zero, 10_000, <$float>::ZERO);
            slice!(aspect_10000_positive, 10_000, <$float>::HALF);
        }
    };
}

macro_rules! checks {
    ($module:ident, $float:ty) => {
        mod $module {
            use super::*;
            #[test]
            fn chan_and_foster() {
                timed(isotropic_agreement::<$float>);
            }
            #[test]
            fn small_radius() {
                timed(small_radius_limit::<$float>);
            }
            grid_checks!(nested_disks, radius_monotonicity, $float);
            grid_checks!(square_bounds, square_sandwich, $float);
            #[test]
            fn maximum() {
                timed(maximum_envelope::<$float>);
            }
            #[test]
            fn swapped_objects() {
                timed(swap_invariance::<$float>);
            }
            #[test]
            fn frame_axes() {
                timed(frames::<$float>);
            }
            #[test]
            fn inverse_tails() {
                timed(quantile_round_trips::<$float>);
            }
        }
    };
}
checks!(double_precision, f64);
checks!(single_precision, f32);
