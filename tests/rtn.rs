//! RTN reference replay and geometric invariants for both floating-point types.
use ricemath_conjunction::approach::{cov_inertial_to_rtn, cov_rtn_to_inertial, rtn_frame};
use ricemath_conjunction::{Cov3, Error, Float, State};

#[test]
fn radial_frame_exists() {
    let s = State { r: [7000.0_f64, 0.0, 0.0], v: [0.0, 7.5, 0.0] };
    let f = rtn_frame(s).unwrap();
    assert_eq!(f.x.map(f64::to_bits), [1.0_f64, 0.0, 0.0].map(f64::to_bits));
}
