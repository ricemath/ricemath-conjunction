//! Caller-supplied samples: exact counts, repeatability, limits and reference replay.
use ricemath_conjunction::{Error, Float, State, monte_carlo::pc_monte_carlo};

fn state<T: Float>() -> State<T> {
    State {
        r: [T::ZERO; 3],
        v: [T::ZERO, T::ONE, T::ZERO],
    }
}
fn covariance<T: Float>() -> [[T; 6]; 6] {
    let mut c = [[T::ZERO; 6]; 6];
    for (i, row) in c.iter_mut().enumerate() {
        if i < 3 {
            *row.get_mut(i).unwrap() = T::ONE;
        }
    }
    c
}
fn properties<T: Float>() {
    let z = [
        T::ZERO,
        T::ZERO,
        T::ZERO,
        T::ZERO,
        T::ZERO,
        T::ZERO,
        T::TWO,
        T::ZERO,
        T::ZERO,
        T::ZERO,
        T::ZERO,
        T::ZERO,
        T::ONE,
        T::ZERO,
        T::ZERO,
        T::ZERO,
        T::ZERO,
        T::ZERO,
    ];
    let first = pc_monte_carlo(state(), covariance(), T::ONE, &z, T::ONE / T::from(20)).unwrap();
    let second = pc_monte_carlo(state(), covariance(), T::ONE, &z, T::ONE / T::from(20)).unwrap();
    assert_eq!(first.hits, 1); // Strictly closer: the tangent sample is not a hit.
    assert_eq!(first.samples, 3);
    assert_eq!(first.pc.to_f64().to_bits(), second.pc.to_f64().to_bits());
    assert_eq!(
        first.interval.map(|v| v.to_f64().to_bits()),
        second.interval.map(|v| v.to_f64().to_bits())
    );
    assert!((first.pc - T::ONE / T::from(3)).abs() <= T::EPSILON);
    let stationary = State {
        v: [T::ZERO; 3],
        ..state()
    };
    assert_eq!(
        pc_monte_carlo(stationary, covariance(), T::ONE, &z, T::HALF)
            .unwrap()
            .hits,
        1
    );
    invalid_inputs::<T>(&z);
}

fn invalid_inputs<T: Float>(z: &[T]) {
    for bad in [T::ZERO, -T::ONE, T::NAN, T::MAX * T::TWO] {
        assert!(matches!(
            pc_monte_carlo(state(), covariance(), bad, z, T::HALF),
            Err(Error::InvalidInput { name: "r", .. })
        ));
    }
    for bad in [T::ZERO, T::ONE, -T::ONE, T::NAN, T::MAX * T::TWO] {
        assert!(matches!(
            pc_monte_carlo(state(), covariance(), T::ONE, z, bad),
            Err(Error::InvalidInput { name: "alpha", .. })
        ));
    }
    for bad in [&[][..], &[T::ZERO][..], &[T::NAN; 6][..]] {
        assert!(matches!(
            pc_monte_carlo(state(), covariance(), T::ONE, bad, T::HALF),
            Err(Error::InvalidInput {
                name: "normals",
                ..
            })
        ));
    }
    for i in 0..6 {
        let mut bad = state();
        if i < 3 {
            *bad.r.get_mut(i).unwrap() = T::NAN;
        } else {
            *bad.v.get_mut(i - 3).unwrap() = T::NAN;
        }
        assert!(matches!(
            pc_monte_carlo(bad, covariance(), T::ONE, z, T::HALF),
            Err(Error::InvalidInput {
                name: "relative",
                ..
            })
        ));
    }
    for (i, j, v) in [
        (0, 0, -T::ONE),
        (0, 1, T::ONE),
        (2, 2, T::NAN),
        (3, 3, -T::ONE),
        (3, 4, T::ONE),
    ] {
        let mut bad = covariance();
        *bad.get_mut(i).unwrap().get_mut(j).unwrap() = v;
        assert!(matches!(
            pc_monte_carlo(state(), bad, T::ONE, z, T::HALF),
            Err(Error::InvalidInput {
                name: "covariance",
                ..
            })
        ));
    }
}
#[test]
fn count_reproducibility_and_errors_f64() {
    properties::<f64>();
}
#[test]
fn count_reproducibility_and_errors_f32() {
    properties::<f32>();
}

fn replay<T: Float + core::str::FromStr>() {
    let mut checked = 0;
    for line in include_str!("data/monte_carlo.tsv")
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let columns: Vec<_> = line.split('\t').collect();
        let &[_, variant, args, _, o, _, _, x] = columns.as_slice() else {
            panic!("eight columns");
        };
        let a: Vec<T> = args
            .split_whitespace()
            .map(|s| s.parse().ok().unwrap())
            .collect();
        let (mean, rest) = a.split_at(6);
        let &[rx, ry, rz, vx, vy, vz] = mean else {
            panic!("six components");
        };
        let (cov, rest) = rest.split_at(36);
        let mut covariance = [[T::ZERO; 6]; 6];
        for (row, values) in covariance.iter_mut().zip(cov.chunks_exact(6)) {
            row.copy_from_slice(values);
        }
        let (&r, rest) = rest.split_first().unwrap();
        let (&alpha, normals) = rest.split_first().unwrap();
        let result = pc_monte_carlo(
            State {
                r: [rx, ry, rz],
                v: [vx, vy, vz],
            },
            covariance,
            r,
            normals,
            alpha,
        )
        .unwrap();
        let [low, high] = result.interval;
        if variant == "hits" {
            assert_eq!(
                result.hits,
                o.parse::<f64>()
                    .unwrap()
                    .round()
                    .to_string()
                    .parse::<usize>()
                    .unwrap()
            );
        } else {
            let y = match variant {
                "pc" => result.pc,
                "low" => low,
                "high" => high,
                _ => panic!("variant"),
            }
            .to_f64();
            for reference in [o, x] {
                let reference = reference.parse::<f64>().unwrap();
                assert!(
                    (y - reference).abs() <= 64.0 * T::EPSILON.to_f64(),
                    "{variant}: {y} vs {reference}"
                );
            }
        }
        checked += 1;
    }
    assert_eq!(checked, 48);
}
#[test]
fn independent_references_f64() {
    replay::<f64>();
}
#[test]
fn independent_references_f32() {
    replay::<f32>();
}

#[test]
fn short_encounter_interval_contains_disk_probability() {
    // A stratified normal grid makes this check deterministic; coverage still requires IID draws.
    use ricemath_conjunction::{Encounter, normal::normal_quantile, pc_foster};
    let mut draws = Vec::new();
    for i in 0..32 {
        for j in 0..32 {
            let x = normal_quantile((f64::from(i) + 0.5) / 32.0).unwrap();
            let z = normal_quantile((f64::from(j) + 0.5) / 32.0).unwrap();
            draws.extend_from_slice(&[x, 0.0, z, 0.0, 0.0, 0.0]);
        }
    }
    let mut c = [[0.0; 6]; 6];
    c[0][0] = 1.0;
    c[2][2] = 1.0;
    let mean = State {
        r: [0.5, 0.0, 0.0],
        v: [0.0, 10.0, 0.0],
    };
    let result = pc_monte_carlo(mean, c, 1.0, &draws, 0.05).unwrap();
    let disk = pc_foster(
        Encounter {
            xm: 0.5,
            zm: 0.0,
            sxx: 1.0,
            sxz: 0.0,
            szz: 1.0,
        },
        1.0,
    )
    .unwrap();
    let [low, high] = result.interval;
    assert!(low <= disk && disk <= high, "{low} <= {disk} <= {high}");
    let swapped = State {
        r: mean.r.map(|x| -x),
        v: mean.v.map(|x| -x),
    };
    let reversed: Vec<_> = draws.iter().map(|x| -x).collect();
    assert_eq!(
        pc_monte_carlo(swapped, c, 1.0, &reversed, 0.05)
            .unwrap()
            .hits,
        result.hits
    );
}

#[test]
fn zero_all_hits_velocity_uncertainty_and_extremes() {
    let zero = [[0.0_f64; 6]; 6];
    let draws = [0.0; 12];
    let hit = pc_monte_carlo(state(), zero, 1.0, &draws, 0.05).unwrap();
    assert_eq!(hit.hits, 2);
    assert_eq!(hit.interval[1].to_bits(), 1.0_f64.to_bits());
    let miss = State {
        r: [2.0, 0.0, 0.0],
        ..state()
    };
    let result = pc_monte_carlo(miss, zero, 1.0, &draws, 0.05).unwrap();
    assert_eq!(result.hits, 0);
    assert_eq!(result.interval[0].to_bits(), 0.0_f64.to_bits());
    // An uncertain velocity turns a miss into a hit; position-velocity correlation is retained.
    let mut c = zero;
    c[0][0] = 1.0;
    c[0][4] = 1.0;
    c[4][0] = 1.0;
    c[4][4] = 1.0;
    let z = [-1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    assert_eq!(pc_monte_carlo(miss, c, 1.5, &z, 0.05).unwrap().hits, 1);
    c[4][4] = 0.5; // symmetric but indefinite
    assert!(matches!(
        pc_monte_carlo(miss, c, 1.0, &z, 0.05),
        Err(Error::InvalidInput {
            name: "covariance",
            ..
        })
    ));
    c = zero;
    c[0][1] = 1.0;
    c[1][0] = 1.0; // nonzero off-diagonal with zero pivot
    assert!(pc_monte_carlo(miss, c, 1.0, &z, 0.05).is_err());
    let distant = State {
        r: [f64::MAX, f64::MAX, f64::MAX],
        v: [0.0; 3],
    };
    assert!(matches!(
        pc_monte_carlo(distant, zero, 1.0, &draws, 0.05),
        Err(Error::NoValue { .. })
    ));
    let tiny_alpha = pc_monte_carlo(state(), zero, 1.0, &draws, f64::from_bits(1)).unwrap();
    assert!(tiny_alpha.interval.iter().all(|x| x.is_finite()));
    for velocity in [1e-300, 1e300, -1e300] {
        let s = State {
            r: [0.5, 2.0, 0.0],
            v: [0.0, velocity, 0.0],
        };
        assert_eq!(pc_monte_carlo(s, zero, 1.0, &draws, 0.05).unwrap().hits, 2);
    }
}
