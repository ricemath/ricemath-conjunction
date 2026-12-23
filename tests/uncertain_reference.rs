//! Replay independent 50-digit derivative and standard-deviation references.
use ricemath_conjunction::{
    normal, screen,
    uncertain::{Measured, Propagated},
};

fn check<const N: usize>(p: Propagated<f64, N>, gradients: &[f64], sigma: f64, value: f64) {
    for (got, expected) in p.gradient.into_iter().zip(gradients) {
        assert!(
            (got - expected).abs() <= 1e-9 * expected.abs(),
            "gradient {got} != {expected}"
        );
    }
    assert!(
        (p.output.std_dev - sigma).abs() <= 1e-9 * sigma.abs(),
        "std_dev {} != {sigma}",
        p.output.std_dev
    );
    assert!((p.output.value - value).abs() <= 1e-9 * value.abs());
}

#[test]
fn replay_mpmath_reference_derivatives_and_deviations() {
    let data = include_str!("data/uncertain_reference.tsv");
    let mut rows = 0;
    for row in data.lines().filter(|l| !l.starts_with('#')) {
        let cells: Vec<_> = row.split('\t').collect();
        let parse = |text: &str| {
            text.split_whitespace()
                .map(|s| s.parse::<f64>().unwrap())
                .collect::<Vec<_>>()
        };
        let v = parse(cells[2]);
        let u = parse(cells[3]);
        let gradient = parse(cells[4]);
        let sigma = cells[5].parse().unwrap();
        let value = cells[6].parse().unwrap();
        let corr = |n: usize| {
            if cells[1] == "linked" {
                vec![vec![1.0; n]; n]
            } else {
                vec![]
            }
        };
        let c1 = if corr(1).is_empty() {
            None
        } else {
            Some([[1.0]])
        };
        let c2 = if corr(2).is_empty() {
            None
        } else {
            Some([[1.0; 2]; 2])
        };
        let c3 = if corr(3).is_empty() {
            None
        } else {
            Some([[1.0; 3]; 3])
        };
        let c4 = if corr(4).is_empty() {
            None
        } else {
            Some([[1.0; 4]; 4])
        };
        let name = cells[0];
        match name.trim_end_matches("_propagate").trim_end_matches("_u") {
            "normal_interval" => {
                let p = normal::normal_interval_propagate([v[0], v[1]], [u[0], u[1]], c2).unwrap();
                check(p, &gradient, sigma, value);
                if name.ends_with("_u") {
                    assert_eq!(
                        normal::normal_interval_u(
                            Measured::new(v[0], u[0]).unwrap(),
                            Measured::new(v[1], u[1]).unwrap()
                        )
                        .unwrap(),
                        p.output
                    );
                }
            }
            "normal_centred" => {
                let p = normal::normal_centred_propagate([v[0], v[1]], [u[0], u[1]], c2).unwrap();
                check(p, &gradient, sigma, value);
                if name.ends_with("_u") {
                    assert_eq!(
                        normal::normal_centred_u(
                            Measured::new(v[0], u[0]).unwrap(),
                            Measured::new(v[1], u[1]).unwrap()
                        )
                        .unwrap(),
                        p.output
                    );
                }
            }
            "normal_upper_tail" => {
                let p = normal::normal_upper_tail_propagate([v[0]], [u[0]], c1).unwrap();
                check(p, &gradient, sigma, value);
                if name.ends_with("_u") {
                    assert_eq!(
                        normal::normal_upper_tail_u(Measured::new(v[0], u[0]).unwrap()).unwrap(),
                        p.output
                    );
                }
            }
            "normal_upper_quantile" => {
                let p = normal::normal_upper_quantile_propagate([v[0]], [u[0]], c1).unwrap();
                check(p, &gradient, sigma, value);
                if name.ends_with("_u") {
                    assert_eq!(
                        normal::normal_upper_quantile_u(Measured::new(v[0], u[0]).unwrap())
                            .unwrap(),
                        p.output
                    );
                }
            }
            "normal_quantile" => {
                let p = normal::normal_quantile_propagate([v[0]], [u[0]], c1).unwrap();
                check(p, &gradient, sigma, value);
                if name.ends_with("_u") {
                    assert_eq!(
                        normal::normal_quantile_u(Measured::new(v[0], u[0]).unwrap()).unwrap(),
                        p.output
                    );
                }
            }
            "apsis_gap" => {
                let p = screen::apsis_gap_propagate(
                    [v[0], v[1], v[2], v[3]],
                    [u[0], u[1], u[2], u[3]],
                    c4,
                )
                .unwrap();
                check(p, &gradient, sigma, value);
                if name.ends_with("_u") {
                    assert_eq!(
                        screen::apsis_gap_u(
                            Measured::new(v[0], u[0]).unwrap(),
                            Measured::new(v[1], u[1]).unwrap(),
                            Measured::new(v[2], u[2]).unwrap(),
                            Measured::new(v[3], u[3]).unwrap()
                        )
                        .unwrap(),
                        p.output
                    );
                }
            }
            "encounter_duration" => {
                let p = screen::encounter_duration_propagate(
                    [v[0], v[1], v[2]],
                    [u[0], u[1], u[2]],
                    c3,
                )
                .unwrap();
                check(p, &gradient, sigma, value);
                if name.ends_with("_u") {
                    assert_eq!(
                        screen::encounter_duration_u(
                            Measured::new(v[0], u[0]).unwrap(),
                            Measured::new(v[1], u[1]).unwrap(),
                            Measured::new(v[2], u[2]).unwrap()
                        )
                        .unwrap(),
                        p.output
                    );
                }
            }
            other => panic!("unknown reference {other}"),
        }
        rows += 1;
    }
    assert_eq!(rows, 27);
}
