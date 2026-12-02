//! RTN encounter reference replay (O and X), errors and properties (P).
use ricemath_conjunction::approach::{
    closest_approach, cov_rtn_to_inertial, encounter_plane_rtn, miss_vector_rtn,
    relative_state_rtn,
};
use ricemath_conjunction::{Cov3, Error, Float, State, encounter_plane};

fn properties<T: Float>() {
    let s1 = State { r: [T::from(7000), T::from(12), T::from(3)],
        v: [T::ONE, T::from(7), T::ONE] };
    let c = Cov3 { xx: T::from(4), xy: T::HALF, xz: T::ZERO,
        yy: T::TWO, yz: T::HALF, zz: T::ONE };
    for i in 1..=40_u16 {
        let s2 = State { r: [T::from(7001), T::from(i), T::from(5)],
            v: [-T::ONE, T::from(6), T::HALF] };
        let actual = encounter_plane_rtn(s1, s2, c, c).unwrap();
        let expected = encounter_plane(s1, s2, cov_rtn_to_inertial(s1, c).unwrap(),
            cov_rtn_to_inertial(s2, c).unwrap()).unwrap();
        for (a, b) in [actual.xm, actual.zm, actual.sxx, actual.sxz, actual.szz]
            .into_iter().zip([expected.xm, expected.zm, expected.sxx, expected.sxz, expected.szz]) {
            assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        }
        let m = miss_vector_rtn(s1, s2).unwrap();
        let length = m.into_iter().map(|v| v.to_f64().powi(2)).sum::<f64>().sqrt();
        let miss = closest_approach(s1, s2).unwrap().miss.to_f64();
        assert!((length - miss).abs() <= 64.0 * T::EPSILON.to_f64() * (1.0 + miss));
    }
    let zero = relative_state_rtn(s1, s1).unwrap();
    for v in zero.r.into_iter().chain(zero.v) {
        assert!(v.abs() <= T::ZERO);
    }
}

#[test]
fn properties_f64() { properties::<f64>(); }
#[test]
fn properties_f32() { properties::<f32>(); }
