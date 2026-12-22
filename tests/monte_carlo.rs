//! Caller-supplied samples: exact counts, repeatability, limits and reference replay.
use ricemath_conjunction::{Error, Float, State, monte_carlo::pc_monte_carlo};

fn state<T: Float>() -> State<T> {
    State { r: [T::ZERO; 3], v: [T::ZERO, T::ONE, T::ZERO] }
}
fn covariance<T: Float>() -> [[T; 6]; 6] {
    let mut c = [[T::ZERO; 6]; 6];
    for (i, row) in c.iter_mut().enumerate() {
        if i < 3 { *row.get_mut(i).unwrap() = T::ONE; }
    }
    c
}
fn properties<T: Float>() {
    let z = [T::ZERO, T::ZERO, T::ZERO, T::ZERO, T::ZERO, T::ZERO,
        T::TWO, T::ZERO, T::ZERO, T::ZERO, T::ZERO, T::ZERO,
        T::ONE, T::ZERO, T::ZERO, T::ZERO, T::ZERO, T::ZERO];
    let first = pc_monte_carlo(state(), covariance(), T::ONE, &z, T::ONE / T::from(20)).unwrap();
    let second = pc_monte_carlo(state(), covariance(), T::ONE, &z, T::ONE / T::from(20)).unwrap();
    assert_eq!(first.hits, 1); // Strictly closer: the tangent sample is not a hit.
    assert_eq!(first.samples, 3);
    assert_eq!(first.pc.to_f64().to_bits(), second.pc.to_f64().to_bits());
    assert_eq!(first.interval.map(|v| v.to_f64().to_bits()), second.interval.map(|v| v.to_f64().to_bits()));
    assert!((first.pc - T::ONE / T::from(3)).abs() <= T::EPSILON);
    let stationary = State { v: [T::ZERO; 3], ..state() };
    assert_eq!(pc_monte_carlo(stationary, covariance(), T::ONE, &z, T::HALF).unwrap().hits, 1);
    for bad in [T::ZERO, -T::ONE, T::NAN, T::MAX * T::TWO] {
        assert!(matches!(pc_monte_carlo(state(), covariance(), bad, &z, T::HALF), Err(Error::InvalidInput { name: "r", .. })));
    }
    for bad in [T::ZERO, T::ONE, -T::ONE, T::NAN, T::MAX * T::TWO] {
        assert!(matches!(pc_monte_carlo(state(), covariance(), T::ONE, &z, bad), Err(Error::InvalidInput { name: "alpha", .. })));
    }
    for bad in [&[][..], &[T::ZERO][..], &[T::NAN; 6][..]] {
        assert!(matches!(pc_monte_carlo(state(), covariance(), T::ONE, bad, T::HALF), Err(Error::InvalidInput { name: "normals", .. })));
    }
    for i in 0..6 {
        let mut bad = state();
        if i < 3 { *bad.r.get_mut(i).unwrap() = T::NAN; }
        else { *bad.v.get_mut(i - 3).unwrap() = T::NAN; }
        assert!(matches!(pc_monte_carlo(bad, covariance(), T::ONE, &z, T::HALF), Err(Error::InvalidInput { name: "relative", .. })));
    }
    for (i, j, v) in [(0, 0, -T::ONE), (0, 1, T::ONE), (2, 2, T::NAN), (3, 3, -T::ONE), (3, 4, T::ONE)] {
        let mut bad = covariance();
        *bad.get_mut(i).unwrap().get_mut(j).unwrap() = v;
        assert!(matches!(pc_monte_carlo(state(), bad, T::ONE, &z, T::HALF), Err(Error::InvalidInput { name: "covariance", .. })));
    }
}
#[test]
fn count_reproducibility_and_errors_f64() { properties::<f64>(); }
#[test]
fn count_reproducibility_and_errors_f32() { properties::<f32>(); }
