//! Tests that kill the mutants of `src/screen.rs` and `src/normal.rs` that the other
//! tests did not catch. The equivalent mutants are listed in `docs/mutants/5-foster-normal.md`.

use ricemath_conjunction::normal::{normal_upper_quantile, normal_upper_tail};
use ricemath_conjunction::screen::ellipsoid_entry_exit;

/// Given a path tangent to the unit sphere at `(0, 0, 1)` with a diagonal velocity,
/// when the entry and exit times are computed, then both are exactly 1.
///
/// The point `(-1, -1, 1) + t (1, 1, 0)` touches the sphere only at `t = 1`. The
/// velocity is diagonal, so `A = |q|^2 = 2` is not 1 and the tangent division by `A`
/// is visible (`-b / A = 2 / 2`).
#[test]
fn tangent_path_with_diagonal_velocity_has_double_root_one() {
    let times = ellipsoid_entry_exit([-1.0_f64, -1.0, 1.0], [1.0, 1.0, 0.0], [1.0; 3]).unwrap();
    assert_eq!(times.map(f64::to_bits), [1.0_f64.to_bits(); 2]);
    let times = ellipsoid_entry_exit([-1.0_f32, -1.0, 1.0], [1.0, 1.0, 0.0], [1.0; 3]).unwrap();
    assert_eq!(times.map(f32::to_bits), [1.0_f32.to_bits(); 2]);
}

/// Given a scaled tangent path (axes 2, speed 2 per axis), when the times are computed,
/// then both times are exactly 1 and coincide.
#[test]
fn scaled_tangent_path_has_double_root_one() {
    let times = ellipsoid_entry_exit([-2.0_f64, -2.0, 2.0], [2.0, 2.0, 0.0], [2.0; 3]).unwrap();
    assert_eq!(times.map(f64::to_bits), [1.0_f64.to_bits(); 2]);
}

/// Given the upper-tail probabilities `1/4` and `3/4` (the start-point switch is at a
/// tail of exactly `1/4`), when the quantiles are computed, then they are opposite and
/// the tail of the result returns `1/4` to within a few ulps.
#[test]
fn quantile_at_the_start_point_switch() {
    let x = normal_upper_quantile(0.25_f64).unwrap();
    let y = normal_upper_quantile(0.75_f64).unwrap();
    assert_eq!(x.to_bits(), (-y).to_bits());
    let q = normal_upper_tail(x).unwrap();
    assert!((q - 0.25).abs() <= 4.0 * f64::EPSILON, "{q}");
}
