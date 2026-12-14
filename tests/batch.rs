//! Given scalar fixtures, batch lanes preserve bits and errors at chunk boundaries.
mod common;

use ricemath_conjunction::{
    BatchError, Encounter, Error, Float, apsis_gap, apsis_gap_batch, batch_kernel,
    encounter_duration, encounter_duration_batch, mahalanobis_2d, mahalanobis_2d_batch,
};

fn same<T: Float>(a: Result<T, Error>, b: Result<T, Error>) {
    assert_eq!(
        a.map(|x| x.to_f64().to_bits()),
        b.map(|x| x.to_f64().to_bits())
    );
}

fn replay<T: Float + core::str::FromStr>() {
    for name in ["apsis_gap", "encounter_duration", "mahalanobis_2d"] {
        let report = common::replay::<T, _>(name, |_, _, args| {
            let mut result = Ok(T::ZERO);
            for n in [0, 1, 63, 64, 65, 200] {
                let mut out = vec![Ok(T::NAN); n];
                let scalar = match (name, args) {
                    ("apsis_gap", &[a, b, c, d]) => {
                        apsis_gap_batch(
                            &vec![a; n],
                            &vec![b; n],
                            &vec![c; n],
                            &vec![d; n],
                            &mut out,
                        )
                        .unwrap();
                        apsis_gap(a, b, c, d)
                    }
                    ("encounter_duration", &[a, b, c]) => {
                        encounter_duration_batch(&vec![a; n], &vec![b; n], &vec![c; n], &mut out)
                            .unwrap();
                        encounter_duration(a, b, c)
                    }
                    ("mahalanobis_2d", &[xm, zm, sxx, sxz, szz]) => {
                        let e = Encounter {
                            xm,
                            zm,
                            sxx,
                            sxz,
                            szz,
                        };
                        mahalanobis_2d_batch(&vec![e; n], &mut out).unwrap();
                        mahalanobis_2d(e)
                    }
                    _ => {
                        return Err(Error::NoValue {
                            reason: "fixture arguments",
                        });
                    }
                };
                for actual in out {
                    same(actual, scalar);
                    result = actual;
                }
            }
            result
        })
        .unwrap();
        assert!(report.rows > 0 && report.error_rows > 0 && report.x_rows > 0);
    }
}

#[test]
fn fixture_bits_f64_and_f32() {
    replay::<f64>();
    replay::<f32>();
    assert_eq!(batch_kernel(), "scalar");
}

fn isolated<T: Float>() {
    for bad in [T::NAN, T::ONE / T::ZERO, -T::ONE] {
        for lane in [0, 63, 64, 199] {
            let mut a = [T::ONE; 200];
            *a.get_mut(lane).unwrap() = bad;
            let b = [T::ZERO; 200];
            let c = [T::TWO; 200];
            let mut out = [Ok(T::NAN); 200];
            apsis_gap_batch(&a, &b, &c, &b, &mut out).unwrap();
            for (&x, &y) in a.iter().zip(&out) {
                same(y, apsis_gap(x, T::ZERO, T::TWO, T::ZERO));
            }
            encounter_duration_batch(&a, &c, &c, &mut out).unwrap();
            for (&x, &y) in a.iter().zip(&out) {
                same(y, encounter_duration(x, T::TWO, T::TWO));
            }
            let e = a.map(|sxx| Encounter {
                xm: T::ONE,
                zm: T::ZERO,
                sxx,
                sxz: T::ZERO,
                szz: T::ONE,
            });
            mahalanobis_2d_batch(&e, &mut out).unwrap();
            for (&x, &y) in e.iter().zip(&out) {
                same(y, mahalanobis_2d(x));
            }
        }
    }
}

#[test]
fn invalid_lane_does_not_affect_neighbors() {
    isolated::<f64>();
    isolated::<f32>();
}

fn lengths<T: Float>() {
    let sentinel = Err(Error::NoValue {
        reason: "untouched",
    });
    for n in [0, 1, 3] {
        let wrong = vec![T::ONE; n];
        let right = [T::ONE; 2];
        for position in 0..5 {
            let mut out = vec![sentinel; if position == 4 { n } else { 2 }];
            let inputs = core::array::from_fn::<_, 4, _>(|i| {
                if i == position {
                    wrong.as_slice()
                } else {
                    &right
                }
            });
            let [a, b, c, d] = inputs;
            let error = apsis_gap_batch(a, b, c, d, &mut out).unwrap_err();
            assert_eq!(
                error,
                BatchError {
                    argument: if position == 0 {
                        "e1"
                    } else if position == 4 {
                        "out"
                    } else {
                        ["a1", "e1", "a2", "e2"].get(position).unwrap()
                    },
                    expected: a.len(),
                    actual: if position == 0 { 2 } else { n }
                }
            );
            assert!(out.iter().all(|x| *x == sentinel));
        }
        for position in 0..4 {
            let mut out = vec![sentinel; if position == 3 { n } else { 2 }];
            let [a, b, c] = core::array::from_fn::<_, 3, _>(|i| {
                if i == position {
                    wrong.as_slice()
                } else {
                    &right
                }
            });
            assert_eq!(
                encounter_duration_batch(a, b, c, &mut out),
                Err(BatchError {
                    argument: if position == 0 {
                        "speed"
                    } else {
                        ["miss", "speed", "d", "out"].get(position).unwrap()
                    },
                    expected: a.len(),
                    actual: if position == 0 { 2 } else { n }
                })
            );
            assert!(out.iter().all(|x| *x == sentinel));
        }
        let e = Encounter {
            xm: T::ONE,
            zm: T::ZERO,
            sxx: T::ONE,
            sxz: T::ZERO,
            szz: T::ONE,
        };
        let mut out = vec![sentinel; n];
        assert_eq!(
            mahalanobis_2d_batch(&[e; 2], &mut out),
            Err(BatchError {
                argument: "out",
                expected: 2,
                actual: n
            })
        );
        assert!(out.iter().all(|x| *x == sentinel));
    }
}

#[test]
fn length_errors_write_nothing() {
    lengths::<f64>();
    lengths::<f32>();
}
