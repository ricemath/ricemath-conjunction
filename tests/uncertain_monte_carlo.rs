//! Fixed-seed Monte Carlo checks through plain functions, independent of derivatives.
use ricemath_conjunction::{normal, screen};

fn normal_draw(seed: &mut u64) -> [f64; 2] {
    let mut uniform = || {
        *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (f64::from(u32::try_from(*seed >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    };
    let radius = (-2.0 * uniform().ln()).sqrt();
    let angle = core::f64::consts::TAU * uniform();
    [radius * angle.cos(), radius * angle.sin()]
}
fn sample_std(mut draw: impl FnMut([f64; 2]) -> f64) -> f64 {
    let (mut mean, mut sum) = (0.0, 0.0);
    let mut seed = 0x04d2_f00d_8123_u64;
    for n in 1..=12_000 {
        let x = draw(normal_draw(&mut seed));
        let delta = x - mean;
        mean += delta / f64::from(n);
        sum += delta * (x - mean);
    }
    (sum / 11_999.0).sqrt()
}
#[test]
fn five_functions_agree_with_plain_monte_carlo_including_correlation() {
    let interval = normal::normal_interval_propagate(
        [-1.0_f64, 2.0],
        [0.001, 0.002],
        Some([[1.0, 0.4], [0.4, 1.0]]),
    )
    .unwrap();
    let cases = [
        (
            interval.output.std_dev,
            sample_std(|[a, b]| {
                normal::normal_interval(
                    -1.0 + 0.001 * a,
                    2.0 + 0.002 * (0.4 * a + 0.84_f64.sqrt() * b),
                )
                .unwrap()
            }),
        ),
        (
            normal::normal_centred_propagate([0.6_f64, 0.1], [0.0002, 0.0001], None)
                .unwrap()
                .output
                .std_dev,
            sample_std(|[a, b]| {
                normal::normal_centred(0.6 + 0.0002 * a, 0.1 + 0.0001 * b).unwrap()
            }),
        ),
        (
            normal::normal_upper_tail_propagate([2.0_f64], [0.001], None)
                .unwrap()
                .output
                .std_dev,
            sample_std(|[a, _]| normal::normal_upper_tail(2.0 + 0.001 * a).unwrap()),
        ),
        (
            normal::normal_quantile_propagate([0.73_f64], [0.0001], None)
                .unwrap()
                .output
                .std_dev,
            sample_std(|[a, _]| normal::normal_quantile(0.73 + 0.0001 * a).unwrap()),
        ),
        (
            screen::encounter_duration_propagate([0.5_f64, 2.0, 1.0], [0.0001, 0.0002, 0.0], None)
                .unwrap()
                .output
                .std_dev,
            sample_std(|[a, b]| {
                screen::encounter_duration(0.5 + 0.0001 * a, 2.0 + 0.0002 * b, 1.0).unwrap()
            }),
        ),
    ];
    for (linear, monte_carlo) in cases {
        assert!(
            (linear / monte_carlo - 1.0).abs() < 0.04,
            "linear={linear}, Monte Carlo={monte_carlo}"
        );
    }
}
#[test]
fn apsis_corner_envelope_bounds_linked_monte_carlo() {
    for a2 in [0.999_f64, 1.0, 1.001] {
        let p = screen::apsis_gap_propagate(
            [1.0, 0.1, a2, 0.1],
            [0.001, 0.0, 0.001, 0.0],
            Some([
                [1.0, 0.0, 0.8, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.8, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ]),
        )
        .unwrap();
        let mc = sample_std(|[a, b]| {
            screen::apsis_gap(1.0 + 0.001 * a, 0.1, a2 + 0.001 * (0.8 * a + 0.6 * b), 0.1).unwrap()
        });
        assert!(p.output.std_dev >= 0.99 * mc);
    }
}
