//! Uncertain forms of `pc_equal_area_square`: fixed-seed Monte Carlo, the degenerate axes
//! (no slope, unavailable), `near_limit` warnings, and bit equality of the nominal value.
use ricemath_conjunction::{
    Encounter,
    square::{pc_equal_area_square, pc_equal_area_square_propagate, pc_equal_area_square_u},
    uncertain::{Measured, UncertainError, WarningKind},
};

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

fn encounter(xm: f64, zm: f64, sxx: f64, sxz: f64, szz: f64) -> Encounter<f64> {
    Encounter {
        xm,
        zm,
        sxx,
        sxz,
        szz,
    }
}

/// Given miss components with `std_dev` 0.001 and a fixed seed, the Monte Carlo `std_dev` of the
/// plain function agrees with the linear uncertain form within 5 percent.
#[test]
fn monte_carlo_std_dev_agrees_with_the_uncertain_form() {
    let sampled = sample_std(|z| {
        pc_equal_area_square(
            encounter(0.01 + 0.001 * z[0], 0.005 + 0.001 * z[1], 4e-4, 2e-5, 2e-4),
            0.01,
        )
        .unwrap()
    });
    let measured = pc_equal_area_square_u(
        Measured::new(0.01, 0.001).unwrap(),
        Measured::new(0.005, 0.001).unwrap(),
        Measured::exact(4e-4),
        Measured::exact(2e-5),
        Measured::exact(2e-4),
        Measured::exact(0.01),
    )
    .unwrap();
    assert!(
        (measured.std_dev - sampled).abs() <= 0.05 * sampled,
        "{} vs Monte Carlo {sampled}",
        measured.std_dev
    );
}

/// The nominal value of the uncertain form has the bits of the plain call.
#[test]
fn nominal_value_has_the_bits_of_the_plain_call() {
    let plain = pc_equal_area_square(encounter(0.01, 0.005, 4e-4, 2e-5, 2e-4), 0.01).unwrap();
    let measured = pc_equal_area_square_u(
        Measured::exact(0.01_f64),
        Measured::exact(0.005),
        Measured::exact(4e-4),
        Measured::exact(2e-5),
        Measured::exact(2e-4),
        Measured::exact(0.01),
    )
    .unwrap();
    assert_eq!(measured.value.to_bits(), plain.to_bits());
    assert_eq!(measured.std_dev, 0.0);
}

/// Equal principal axes (sxx = szz, sxz = 0) with an uncertain covariance: the slope depends
/// on the direction, so the uncertain form is unavailable (a jump, not a wrong +/-).
#[test]
fn equal_axes_with_uncertain_covariance_are_unavailable() {
    let result = pc_equal_area_square_u(
        Measured::exact(0.01),
        Measured::exact(0.005),
        Measured::new(1e-4, 1e-6).unwrap(),
        Measured::exact(0.0),
        Measured::exact(1e-4),
        Measured::exact(0.01),
    );
    assert!(matches!(result, Err(UncertainError::Unavailable(_))));
}

/// All inputs exact at equal axes: the derivative of exact inputs is not used, so the value
/// and `std_dev` 0 come out; the full gradient form promises the slope and is unavailable.
#[test]
fn exact_equal_axes_give_zero_in_u_and_unavailable_in_propagate() {
    let u = pc_equal_area_square_u(
        Measured::exact(0.01),
        Measured::exact(0.005),
        Measured::exact(1e-4),
        Measured::exact(0.0),
        Measured::exact(1e-4),
        Measured::exact(0.01),
    )
    .unwrap();
    assert_eq!(u.std_dev, 0.0);
    let all = pc_equal_area_square_propagate([0.01, 0.005, 1e-4, 0.0, 1e-4, 0.01], [0.0; 6], None);
    assert!(matches!(all, Err(UncertainError::Unavailable(_))));
}

/// A radius with nominal minus two standard deviations at or below zero gives a `near_limit`
/// warning that names `r`; the result is still returned.
#[test]
fn near_limit_names_the_radius() {
    let result = pc_equal_area_square_u(
        Measured::exact(0.01),
        Measured::exact(0.005),
        Measured::exact(4e-4),
        Measured::exact(2e-5),
        Measured::exact(2e-4),
        Measured::new(0.01, 0.005).unwrap(),
    )
    .unwrap();
    let warning = result.warning.expect("near_limit warning");
    assert!(matches!(warning.kind, WarningKind::NearLimit));
    assert_eq!(warning.input, "r");
}

/// The covariance entry sxx with nominal minus two standard deviations at or below zero gives
/// a `near_limit` warning that names `sxx`, with the axes well apart.
#[test]
fn near_limit_names_sxx_when_axes_are_apart() {
    let result = pc_equal_area_square_u(
        Measured::exact(0.01),
        Measured::exact(0.005),
        Measured::new(1e-4, 5e-5).unwrap(),
        Measured::exact(0.0),
        Measured::exact(1e-2),
        Measured::exact(0.01),
    )
    .unwrap();
    let warning = result.warning.expect("near_limit warning");
    assert_eq!(warning.input, "sxx");
}

/// A negative standard deviation is an error that names it.
#[test]
fn negative_std_dev_is_rejected() {
    assert!(Measured::new(0.01, -1.0).is_err());
    let all = pc_equal_area_square_propagate(
        [0.01, 0.005, 4e-4, 2e-5, 2e-4, 0.01],
        [-1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        None,
    );
    assert!(matches!(
        all,
        Err(UncertainError::BadStdDev { input: "xm" })
    ));
}
