//! Given scalar fixtures, batch lanes preserve bits and errors at chunk boundaries.
mod common;

use ricemath_conjunction::{
    Error, Float, apsis_gap, apsis_gap_batch, batch_kernel, encounter_duration,
    encounter_duration_batch,
};

#[cfg(feature = "simd")]
static KERNEL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Run `body` once with the scalar kernel forced (with the feature) and once with the run-time kernel.
fn both_kernels(body: impl Fn()) {
    #[cfg(feature = "simd")]
    {
        let _guard = KERNEL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ricemath_conjunction::batch::batch_force_scalar(true);
        assert_eq!(batch_kernel(), "scalar");
        body();
        ricemath_conjunction::batch::batch_force_scalar(false);
        body();
    }
    #[cfg(not(feature = "simd"))]
    body();
}

fn same<T: Float>(a: Result<T, Error>, b: Result<T, Error>) {
    assert_eq!(
        a.map(|x| x.to_f64().to_bits()),
        b.map(|x| x.to_f64().to_bits())
    );
}

fn replay<T: Float + core::str::FromStr>() {
    for name in ["apsis_gap", "encounter_duration"] {
        let report = common::replay::<T, _>(name, |_, _, args| {
            let mut result = Ok(T::ZERO);
            for n in [0, 1, 63, 64, 65, 200] {
                let mut out = vec![Ok(T::NAN); n];
                let v = |x: T| vec![x; n];
                let scalar = match (name, args) {
                    ("apsis_gap", &[a, b, c, d]) => {
                        apsis_gap_batch(&v(a), &v(b), &v(c), &v(d), &mut out).unwrap();
                        apsis_gap(a, b, c, d)
                    }
                    ("encounter_duration", &[a, b, c]) => {
                        encounter_duration_batch(&v(a), &v(b), &v(c), &mut out).unwrap();
                        encounter_duration(a, b, c)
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
    both_kernels(|| {
        replay::<f64>();
        replay::<f32>();
    });
    #[cfg(target_arch = "x86_64")]
    let avx2 = std::arch::is_x86_feature_detected!("avx2");
    #[cfg(not(target_arch = "x86_64"))]
    let avx2 = false;
    let expected = if cfg!(all(feature = "simd", target_arch = "x86_64")) && avx2 {
        "avx2"
    } else if cfg!(all(feature = "simd", target_arch = "aarch64")) {
        "neon"
    } else {
        "scalar"
    };
    #[cfg(feature = "simd")]
    let _guard = KERNEL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    assert_eq!(batch_kernel(), expected);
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
            let mut out2 = out;
            encounter_duration_batch(&a, &c, &c, &mut out2).unwrap();
            for ((&x, &y), &z) in a.iter().zip(&out).zip(&out2) {
                same(y, apsis_gap(x, T::ZERO, T::TWO, T::ZERO));
                same(z, encounter_duration(x, T::TWO, T::TWO));
            }
        }
    }
}

#[test]
fn invalid_lane_does_not_affect_neighbors() {
    both_kernels(|| {
        isolated::<f64>();
        isolated::<f32>();
    });
}

fn lengths<T: Float>() {
    let sentinel = Err(Error::NoValue {
        reason: "untouched",
    });
    let right = [T::ONE; 2];
    for n in [0, 1, 3] {
        let wrong = vec![T::ONE; n];
        let pick = |bad: usize, i: usize| if i == bad { &wrong[..] } else { &right[..] };
        for bad in 0..5 {
            let mut out = vec![sentinel; if bad == 4 { n } else { 2 }];
            let got = apsis_gap_batch(
                pick(bad, 0),
                pick(bad, 1),
                pick(bad, 2),
                pick(bad, 3),
                &mut out,
            );
            assert_eq!(
                got.unwrap_err().argument,
                ["e1", "e1", "a2", "e2", "out"][bad]
            );
            assert!(out.iter().all(|x| *x == sentinel));
        }
        for bad in 0..4 {
            let mut out = vec![sentinel; if bad == 3 { n } else { 2 }];
            let got = encounter_duration_batch(pick(bad, 0), pick(bad, 1), pick(bad, 2), &mut out);
            assert_eq!(
                got.unwrap_err().argument,
                ["speed", "speed", "d", "out"][bad]
            );
            assert!(out.iter().all(|x| *x == sentinel));
        }
    }
}

#[test]
fn length_errors_write_nothing() {
    both_kernels(|| {
        lengths::<f64>();
        lengths::<f32>();
    });
}
