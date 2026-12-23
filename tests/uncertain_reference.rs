//! Replay independent 50-digit derivative and standard-deviation references.
use ricemath_conjunction::{Measured, chan, gauss2, normal, screen, uncertain::Propagated};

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

macro_rules! replay {
    ($cells:expr, $propagate:path, $measured:path, $($i:literal),+) => {{
        const N: usize = [$(stringify!($i)),+].len();
        let cells = $cells;
        let numbers = |text: &str| text.split_whitespace().map(|s| s.parse::<f64>().unwrap()).collect::<Vec<_>>();
        let v = numbers(cells[2]);
        let u = numbers(cells[3]);
        let correlation = (cells[1] == "linked").then_some([[1.0; N]; N]);
        let p = $propagate([$(v[$i]),+], [$(u[$i]),+], correlation).unwrap();
        check(p, &numbers(cells[4]), cells[5].parse().unwrap(), cells[6].parse().unwrap());
        if cells[0].ends_with("_u") {
            let measured = $measured($(Measured::new(v[$i], u[$i]).unwrap()),+).unwrap();
            assert_eq!(measured, p.output);
        }
    }};
}

#[test]
fn replay_mpmath_reference_derivatives_and_deviations() {
    let mut rows = 0;
    for row in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let cells: Vec<_> = row.split('\t').collect();
        match cells[0]
            .trim_end_matches("_propagate")
            .trim_end_matches("_u")
        {
            "normal_interval" => replay!(
                &cells,
                normal::normal_interval_propagate,
                normal::normal_interval_u,
                0,
                1
            ),
            "pc_small_radius" => replay!(
                &cells,
                gauss2::pc_small_radius_propagate,
                gauss2::pc_small_radius_u,
                0,
                1,
                2,
                3,
                4,
                5
            ),
            "principal_2d" => {
                let numbers = |text: &str| {
                    text.split_whitespace()
                        .map(|s| s.parse::<f64>().unwrap())
                        .collect::<Vec<_>>()
                };
                let (v, u) = (numbers(cells[2]), numbers(cells[3]));
                let correlation = (cells[1] == "linked").then_some([[1.0; 3]; 3]);
                let p = gauss2::principal_2d_propagate(
                    [v[0], v[1], v[2]],
                    [u[0], u[1], u[2]],
                    correlation,
                )
                .unwrap()
                .var_major
                .unwrap();
                check(
                    p,
                    &numbers(cells[4]),
                    cells[5].parse().unwrap(),
                    cells[6].parse().unwrap(),
                );
                if cells[0].ends_with("_u") {
                    let m = |i: usize| Measured::new(v[i], u[i]).unwrap();
                    assert_eq!(
                        gauss2::principal_2d_u(m(0), m(1), m(2))
                            .unwrap()
                            .var_major
                            .unwrap(),
                        p.output
                    );
                }
            }
            "pc_chan" => replay!(
                &cells,
                chan::pc_chan_propagate,
                chan::pc_chan_u,
                0,
                1,
                2,
                3,
                4,
                5
            ),
            "normal_centred" => replay!(
                &cells,
                normal::normal_centred_propagate,
                normal::normal_centred_u,
                0,
                1
            ),
            "normal_upper_tail" => replay!(
                &cells,
                normal::normal_upper_tail_propagate,
                normal::normal_upper_tail_u,
                0
            ),
            "normal_upper_quantile" => replay!(
                &cells,
                normal::normal_upper_quantile_propagate,
                normal::normal_upper_quantile_u,
                0
            ),
            "normal_quantile" => replay!(
                &cells,
                normal::normal_quantile_propagate,
                normal::normal_quantile_u,
                0
            ),
            "apsis_gap" => replay!(
                &cells,
                screen::apsis_gap_propagate,
                screen::apsis_gap_u,
                0,
                1,
                2,
                3
            ),
            "encounter_duration" => replay!(
                &cells,
                screen::encounter_duration_propagate,
                screen::encounter_duration_u,
                0,
                1,
                2
            ),
            other => panic!("unknown reference {other}"),
        }
        rows += 1;
    }
    assert_eq!(rows, 36);
}
