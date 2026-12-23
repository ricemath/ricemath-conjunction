//! Replay independent 50-digit derivative and standard-deviation references.
use ricemath_conjunction::{
    Measured, chan, foster, gauss2, normal, screen, square, uncertain::Propagated,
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

/// Replay the rows of the gauss2 functions; return false when the row is not one of them.
fn replay_gauss2(name: &str, cells: &[&str]) -> bool {
    match name {
        "pc_small_radius" => replay!(
            cells,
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
            let p =
                gauss2::principal_2d_propagate([v[0], v[1], v[2]], [u[0], u[1], u[2]], correlation)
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
        _ => return false,
    }
    true
}

fn replay_other(name: &str, cells: &[&str]) {
    match name {
        "pc_equal_area_square" => replay!(
            cells,
            square::pc_equal_area_square_propagate,
            square::pc_equal_area_square_u,
            0,
            1,
            2,
            3,
            4,
            5
        ),
        "normal_interval" => replay!(
            cells,
            normal::normal_interval_propagate,
            normal::normal_interval_u,
            0,
            1
        ),
        "pc_chan" => replay!(
            cells,
            chan::pc_chan_propagate,
            chan::pc_chan_u,
            0,
            1,
            2,
            3,
            4,
            5
        ),
        "pc_foster" => replay!(
            cells,
            foster::pc_foster_propagate,
            foster::pc_foster_u,
            0,
            1,
            2,
            3,
            4,
            5
        ),
        other => replay_rest(other, cells),
    }
}

fn replay_rest(name: &str, cells: &[&str]) {
    match name {
        "normal_centred" => replay!(
            cells,
            normal::normal_centred_propagate,
            normal::normal_centred_u,
            0,
            1
        ),
        "normal_upper_tail" => replay!(
            cells,
            normal::normal_upper_tail_propagate,
            normal::normal_upper_tail_u,
            0
        ),
        "normal_upper_quantile" => replay!(
            cells,
            normal::normal_upper_quantile_propagate,
            normal::normal_upper_quantile_u,
            0
        ),
        "normal_quantile" => replay!(
            cells,
            normal::normal_quantile_propagate,
            normal::normal_quantile_u,
            0
        ),
        "apsis_gap" => replay!(
            cells,
            screen::apsis_gap_propagate,
            screen::apsis_gap_u,
            0,
            1,
            2,
            3
        ),
        "encounter_duration" => replay!(
            cells,
            screen::encounter_duration_propagate,
            screen::encounter_duration_u,
            0,
            1,
            2
        ),
        other => panic!("unknown reference {other}"),
    }
}

#[test]
fn replay_mpmath_reference_derivatives_and_deviations() {
    let mut rows = 0;
    for row in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let cells: Vec<_> = row.split('\t').collect();
        let name = cells[0]
            .trim_end_matches("_propagate")
            .trim_end_matches("_u");
        if !replay_gauss2(name, &cells) && !replay_alfano(name, &cells) {
            replay_other(name, &cells);
        }
        rows += 1;
    }
    assert_eq!(rows, 75);
}

/// Replay the rows of the alfano functions; return false when the row is not one of them.
fn replay_alfano(name: &str, cells: &[&str]) -> bool {
    use ricemath_conjunction::alfano as a;
    let numbers = |text: &str| {
        text.split_whitespace()
            .map(|s| s.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
    };
    let (v, u) = (numbers(cells[2]), numbers(cells[3]));
    let g = numbers(cells[4]);
    let (sigma, value): (f64, f64) = (cells[5].parse().unwrap(), cells[6].parse().unwrap());
    let (variant, field) = cells[1].split_once('/').unwrap_or((cells[1], ""));
    let linked = variant == "linked";
    let m = |i: usize| Measured::new(v[i], u[i]).unwrap();
    let vv: [f64; 6] = core::array::from_fn(|i| v.get(i).copied().unwrap_or(0.0));
    let uu: [f64; 6] = core::array::from_fn(|i| u.get(i).copied().unwrap_or(0.0));
    let c6 = linked.then_some([[1.0; 6]; 6]);
    let is_u = cells[0].ends_with("_u");
    macro_rules! pc_max {
        ($prop:path, $meas:path) => {{
            let p = $prop(vv, uu, c6).unwrap();
            let p = if field == "pc" { p.pc } else { p.k }.unwrap();
            check(p, &g, sigma, value);
            if is_u {
                let q = $meas(m(0), m(1), m(2), m(3), m(4), m(5)).unwrap();
                assert_eq!(if field == "pc" { q.pc } else { q.k }.unwrap(), p.output);
            }
        }};
    }
    match name {
        "pc_max_small_radius" => {
            pc_max!(a::pc_max_small_radius_propagate, a::pc_max_small_radius_u);
        }
        "pc_max_major_axis" => pc_max!(a::pc_max_major_axis_propagate, a::pc_max_major_axis_u),
        "pc_max_orientation_scale" => pc_max!(
            a::pc_max_orientation_scale_propagate,
            a::pc_max_orientation_scale_u
        ),
        _ => return replay_alfano_rest(name, cells),
    }
    true
}

/// The orientation and scale rows of the alfano functions.
fn replay_alfano_rest(name: &str, cells: &[&str]) -> bool {
    use ricemath_conjunction::alfano as a;
    let numbers = |text: &str| {
        text.split_whitespace()
            .map(|s| s.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
    };
    let (v, u) = (numbers(cells[2]), numbers(cells[3]));
    let g = numbers(cells[4]);
    let (sigma, value): (f64, f64) = (cells[5].parse().unwrap(), cells[6].parse().unwrap());
    let (variant, field) = cells[1].split_once('/').unwrap_or((cells[1], ""));
    let linked = variant == "linked";
    let m = |i: usize| Measured::new(v[i], u[i]).unwrap();
    let vv: [f64; 6] = core::array::from_fn(|i| v.get(i).copied().unwrap_or(0.0));
    let uu: [f64; 6] = core::array::from_fn(|i| u.get(i).copied().unwrap_or(0.0));
    let c6 = linked.then_some([[1.0; 6]; 6]);
    let is_u = cells[0].ends_with("_u");
    let v7: [f64; 7] = core::array::from_fn(|i| v.get(i).copied().unwrap_or(0.0));
    let u7: [f64; 7] = core::array::from_fn(|i| u.get(i).copied().unwrap_or(0.0));
    let c7 = linked.then_some([[1.0; 7]; 7]);
    match name {
        "pc_orientation_bounds" => {
            let p = a::pc_orientation_bounds_propagate(vv, uu, c6).unwrap();
            let p = if field == "lo" { p.lo } else { p.hi }.unwrap();
            check(p, &g, sigma, value);
            if is_u {
                let q = a::pc_orientation_bounds_u(m(0), m(1), m(2), m(3), m(4), m(5)).unwrap();
                assert_eq!(if field == "lo" { q.lo } else { q.hi }.unwrap(), p.output);
            }
        }
        "pc_small_radius_scaled" => {
            let p = a::pc_small_radius_scaled_propagate(v7, u7, c7).unwrap();
            check(p, &g, sigma, value);
            if is_u {
                let q =
                    a::pc_small_radius_scaled_u(m(0), m(1), m(2), m(3), m(4), m(5), m(6)).unwrap();
                assert_eq!(q, p.output);
            }
        }
        "pc_dilution_scales" => {
            let p = a::pc_dilution_scales_propagate(v7, u7, c7).unwrap();
            let p = if field == "lo" { p.lo } else { p.hi }.unwrap();
            check(p, &g, sigma, value);
            if is_u {
                let q = a::pc_dilution_scales_u(m(0), m(1), m(2), m(3), m(4), m(5), m(6)).unwrap();
                assert_eq!(if field == "lo" { q.lo } else { q.hi }.unwrap(), p.output);
            }
        }
        _ => return false,
    }
    true
}
