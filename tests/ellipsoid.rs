//! Ellipsoid oracle replay and geometric properties (routes O, X, and P).

use ricemath_conjunction::screen::{ellipsoid_duration, ellipsoid_entry_exit, encounter_duration};

#[test]
fn sphere_and_root_difference() {
    let dr = [-3.0_f64, 0.5, 0.0];
    let dv = [2.0, 0.0, 0.0];
    let axes = [1.0; 3];
    let [entry, exit] = ellipsoid_entry_exit(dr, dv, axes).unwrap();
    let duration = ellipsoid_duration(dr, dv, axes).unwrap();
    let sphere = encounter_duration(0.5, 2.0, 1.0).unwrap();
    assert!((duration - sphere).abs() <= 32.0 * f64::EPSILON * sphere);
    assert!((duration - (exit - entry)).abs() <= 32.0 * f64::EPSILON * exit.abs());
}
