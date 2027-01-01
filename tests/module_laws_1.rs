//! Fixed-seed laws for Chan, encounter projection, caller-draw Monte Carlo and equal-area square.
#![cfg(test)]

use core::panic::AssertUnwindSafe;
use ricemath_conjunction::monte_carlo::pc_monte_carlo;
use ricemath_conjunction::{
    Cov3, Encounter, State, encounter_plane, pc_chan, pc_equal_area_square,
};
use std::panic::catch_unwind;

const MODULES: [&str; 4] = ["chan", "encounter", "monte_carlo", "square"];
const CASES: u32 = 2000;

/// Xorshift64, with a separate nonzero seed for each law.
struct Random(u64);

impl Random {
    fn word(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from(self.0 >> 32).unwrap()
    }

    fn number(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * f64::from(self.word()) / 4_294_967_296.0
    }
}

/// Include every generated input, seed and case even when the library returns an error.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for case in 0..CASES {
        let input = limits.map(|(low, high)| random.number(low, high));
        let result = catch_unwind(AssertUnwindSafe(|| check(input)));
        assert!(
            result.is_ok(),
            "seed={seed:#x}, case={case}, input={input:?}"
        );
    }
}

// Moderate, well-conditioned subset of spec/{chan,square}.yaml: finite misses,
// positive variances and |rho| <= .7 ensure positive definiteness; r > 0.
const PLANE_LIMITS: [(f64, f64); 6] = [
    (-3.0, 3.0),
    (-3.0, 3.0),
    (0.25, 16.0),
    (0.25, 16.0),
    (-0.7, 0.7),
    (0.001, 5.0),
];

fn plane([x, z, sxx, szz, rho, _]: [f64; 6]) -> Encounter<f64> {
    Encounter {
        xm: x * sxx.sqrt(),
        zm: z * szz.sqrt(),
        sxx,
        sxz: rho * (sxx * szz).sqrt(),
        szz,
    }
}

/// Bound the standardized squared miss and radius with `lambda_min >= det / trace`.
fn probability_scale(e: Encounter<f64>, r: f64) -> f64 {
    let det = e.sxx * e.szz - e.sxz * e.sxz;
    1.0 + (e.xm * e.xm + e.zm * e.zm + r * r) * (e.sxx + e.szz) / det
}

// Tolerance: src/chan.rs module documentation gives k=128, eps times condition scale.
// For p=1-exp(-q), q=r^2/(2 sqrt(det)), input rounding contributes at most
// 4 q exp(-q)/(1-rho^2); expm1 avoids cancellation as r tends to zero.
#[test]
fn chan_zero_miss_has_the_closed_exponential_form() {
    law(0x101, PLANE_LIMITS, |input| {
        let [_, _, _, _, rho, r] = input;
        let e = Encounter {
            xm: 0.0,
            zm: 0.0,
            ..plane(input)
        };
        let q = r * r / (2.0 * (e.sxx * e.szz - e.sxz * e.sxz).sqrt());
        let expected = -libm::expm1(-q);
        let scale = expected + 4.0 * q * libm::exp(-q) / (1.0 - rho * rho);
        let actual = pc_chan(e, r).unwrap();
        assert!(
            (actual - expected).abs() <= 128.0 * f64::EPSILON * scale,
            "actual={actual}, expected={expected}, scale={scale}"
        );
    });
}

// Tolerance: src/chan.rs module documentation, k=128. Add the rounding bounds of both
// probabilities; probability_scale includes squared standardized miss/radius
// sensitivity, using the conservative eigenvalue bound det / trace.
#[test]
fn chan_probability_grows_with_radius() {
    law(0x102, PLANE_LIMITS, |input| {
        let [_, _, _, _, _, r] = input;
        let e = plane(input);
        let narrow = pc_chan(e, r * 0.5).unwrap();
        let wide = pc_chan(e, r).unwrap();
        let slack = 128.0 * f64::EPSILON * (narrow + wide) * probability_scale(e, r);
        assert!((0.0..=1.0).contains(&narrow) && (0.0..=1.0).contains(&wide));
        assert!(
            narrow <= wide + slack,
            "narrow={narrow}, wide={wide}, slack={slack}"
        );
    });
}

/// Finite random states, including zero miss; relative z velocity stays nonzero.
fn states(a: [f64; 12]) -> (State<f64>, State<f64>) {
    let [x, y, z, u, v, w, dx, dy, dz, du, dv, dw] = a;
    (
        State {
            r: [x, y, z],
            v: [u, v, w],
        },
        State {
            r: [x + dx, y + dy, z + dz],
            v: [u + du, v + dv, w + 1.0 + dw.abs()],
        },
    )
}

/// Strict diagonal dominance gives a full positive definite covariance.
fn covariance([a, b, c, d, e, f]: [f64; 6]) -> Cov3<f64> {
    Cov3 {
        xx: 1.0 + a.abs() + b.abs() + c.abs(),
        xy: b,
        xz: c,
        yy: 1.0 + d.abs() + b.abs() + e.abs(),
        yz: e,
        zz: 1.0 + f.abs() + c.abs() + e.abs(),
    }
}

// Tolerance: src/encounter.rs module documentation specifies k=128 times eps
// times condition scale. Isotropic C projects to (variance, 0, variance);
// variance is also the cancellation scale for the off-diagonal entry.
#[test]
fn encounter_isotropic_covariances_have_an_isotropic_projection() {
    law(0x201, [(-8.0, 8.0); 14], |input| {
        let [a, b, c, d, e, f, g, h, i, j, k, l, p, q] = input;
        let (s1, mut s2) = states([a, b, c, d, e, f, g, h, i, j, k, l]);
        // A deterministic subcase in each random scene exercises the frame fallback.
        if p < 0.0 {
            s2.r = s1.r;
        }
        let eye = |v| Cov3 {
            xx: v,
            xy: 0.0,
            xz: 0.0,
            yy: v,
            yz: 0.0,
            zz: v,
        };
        let v1 = p.abs();
        let v2 = q.abs();
        let expected = v1 + v2;
        let got = encounter_plane(s1, s2, eye(v1), eye(v2)).unwrap();
        let bound = 128.0 * f64::EPSILON * expected;
        assert!(
            (got.sxx - expected).abs() <= bound,
            "{got:?}, variance={expected}"
        );
        assert!(
            (got.szz - expected).abs() <= bound,
            "{got:?}, variance={expected}"
        );
        assert!(got.sxz.abs() <= bound, "{got:?}, variance={expected}");
        assert_eq!(got.zm.to_bits(), 0.0_f64.to_bits());
    });
}

// Tolerance: src/encounter.rs k=128 condition-scaled eps, summed for the three
// projections. For each entry |a^T C b| <= trace(C), so the combined trace
// bounds cancellation in both signs of the cross covariance without relative division.
#[test]
fn encounter_projection_is_additive_in_independent_covariances() {
    law(0x202, [(-4.0, 4.0); 24], |input| {
        let [
            a,
            b,
            c,
            d,
            e,
            f,
            g,
            h,
            i,
            j,
            k,
            l,
            m,
            n,
            o,
            p,
            q,
            r,
            s,
            t,
            u,
            v,
            w,
            x,
        ] = input;
        let (s1, s2) = states([a, b, c, d, e, f, g, h, i, j, k, l]);
        let c1 = covariance([m, n, o, p, q, r]);
        let c2 = covariance([s, t, u, v, w, x]);
        let zero = Cov3 {
            xx: 0.0,
            xy: 0.0,
            xz: 0.0,
            yy: 0.0,
            yz: 0.0,
            zz: 0.0,
        };
        let both = encounter_plane(s1, s2, c1, c2).unwrap();
        let first = encounter_plane(s1, s2, c1, zero).unwrap();
        let second = encounter_plane(s1, s2, zero, c2).unwrap();
        let bound = 3.0 * 128.0 * f64::EPSILON * (c1.xx + c1.yy + c1.zz + c2.xx + c2.yy + c2.zz);
        for (actual, expected) in [
            (both.sxx, first.sxx + second.sxx),
            (both.sxz, first.sxz + second.sxz),
            (both.szz, first.szz + second.szz),
        ] {
            assert!(
                (actual - expected).abs() <= bound,
                "actual={actual}, expected={expected}"
            );
        }
    });
}

// Tolerance: spec/monte_carlo.yaml requires exact counts. Reversing both mean
// and draws negates each sampled path (src/monte_carlo.rs derivation), leaving
// distance, counts, probability and confidence bounds identical: zero tolerance.
#[test]
fn monte_carlo_negating_paths_preserves_counts_and_bounds() {
    let seed = 0x301;
    let mut random = Random(seed);
    for case in 0..CASES {
        let relative = State {
            r: core::array::from_fn(|_| random.number(-3.0, 3.0)),
            v: core::array::from_fn(|_| random.number(-2.0, 2.0)),
        };
        let mut covariance = [[0.0; 6]; 6];
        for (i, row) in covariance.iter_mut().enumerate() {
            row[i] = random.number(0.25, 4.0);
            if i > 0 {
                row[0] = 0.125;
            }
        }
        for i in 1..6 {
            covariance[0][i] = covariance[i][0];
        }
        // Integer sample counts 1..=16; finite normal quantiles supply varied slice lengths.
        let samples = usize::try_from(random.word() % 16 + 1).unwrap();
        let normals: Vec<_> = (0..6 * samples)
            .map(|_| {
                ricemath_conjunction::normal::normal_quantile(random.number(0.001, 0.999)).unwrap()
            })
            .collect();
        let reversed: Vec<_> = normals.iter().map(|z| -z).collect();
        let radius = random.number(0.1, 4.0);
        let alpha = random.number(0.01, 0.9);
        let forward = pc_monte_carlo(relative, covariance, radius, &normals, alpha);
        let backward = pc_monte_carlo(
            State {
                r: relative.r.map(|x| -x),
                v: relative.v.map(|x| -x),
            },
            covariance,
            radius,
            &reversed,
            alpha,
        );
        assert!(
            forward.is_ok(),
            "seed={seed:#x}, case={case}, state={relative:?}, C={covariance:?}, r={radius}, normals={normals:?}, alpha={alpha}: {forward:?}"
        );
        assert_eq!(
            forward, backward,
            "seed={seed:#x}, case={case}, state={relative:?}, C={covariance:?}, r={radius}, normals={normals:?}, alpha={alpha}"
        );
        assert_eq!(
            forward.unwrap().samples,
            samples,
            "seed={seed:#x}, case={case}, state={relative:?}, C={covariance:?}, r={radius}, normals={normals:?}, alpha={alpha}"
        );
    }
}

// Tolerance: spec/monte_carlo.yaml exact counts, no sampling-error allowance.
// With zero covariance the count is determined by the strict geometric hit rule,
// including stationary states and tangencies (src/monte_carlo.rs documentation).
#[test]
fn monte_carlo_deterministic_paths_obey_the_strict_radius_rule() {
    law(
        0x302,
        [(0.1, 4.0), (-4.0, 4.0), (0.01, 5.0)],
        |[r, along, speed]| {
            for distance in [0.0, r * 0.5, r, r * 2.0] {
                for moving in [false, true] {
                    let relative = State {
                        r: [distance, if moving { along } else { 0.0 }, 0.0],
                        v: [0.0, if moving { speed } else { 0.0 }, 0.0],
                    };
                    let result =
                        pc_monte_carlo(relative, [[0.0; 6]; 6], r, &[0.0; 18], 0.05).unwrap();
                    let hits = if distance < r { 3 } else { 0 };
                    assert_eq!(result.hits, hits, "state={relative:?}, r={r}");
                    let expected: f64 = if hits == 3 { 1.0 } else { 0.0 };
                    assert_eq!(result.pc.to_bits(), expected.to_bits());
                }
            }
        },
    );
}

// Tolerance: src/square.rs module documentation gives k=128. A half turn preserves every
// standardized magnitude and the principal covariance exactly (spec/square.yaml),
// so symmetry is checked within the sum of the two condition-scaled bounds.
#[test]
fn square_half_turn_preserves_probability() {
    law(0x401, PLANE_LIMITS, |input| {
        let [_, _, _, _, _, r] = input;
        let e = plane(input);
        let reflected = Encounter {
            xm: -e.xm,
            zm: -e.zm,
            ..e
        };
        let first = pc_equal_area_square(e, r).unwrap();
        let second = pc_equal_area_square(reflected, r).unwrap();
        let bound = 128.0 * f64::EPSILON * (first + second) * probability_scale(e, r);
        assert!(
            (first - second).abs() <= bound,
            "first={first}, second={second}"
        );
    });
}

// Tolerance: src/square.rs module documentation, k=128, summed for two evaluations with
// probability_scale bounding standardized miss/radius sensitivity as above.
#[test]
fn square_probability_grows_with_radius() {
    law(0x402, PLANE_LIMITS, |input| {
        let [_, _, _, _, _, r] = input;
        let e = plane(input);
        let narrow = pc_equal_area_square(e, r * 0.5).unwrap();
        let wide = pc_equal_area_square(e, r).unwrap();
        let slack = 128.0 * f64::EPSILON * (narrow + wide) * probability_scale(e, r);
        assert!((0.0..=1.0).contains(&narrow) && (0.0..=1.0).contains(&wide));
        assert!(
            narrow <= wide + slack,
            "narrow={narrow}, wide={wide}, slack={slack}"
        );
    });
}

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_1.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}
