//! Proof that the replay helper rejects wrong results: a small relative error, a value for an
//! error row, a wrong input name, and the textbook forms that cancel (the smaller eigenvalue
//! of a thin ellipse, and the difference of two erf values in the tail).

mod common;

use ricemath_conjunction::approach::closest_approach;
use ricemath_conjunction::gauss2::principal_2d;
use ricemath_conjunction::normal::normal_interval;
use ricemath_conjunction::{Error, Float, State};

fn states(a: &[f64]) -> Result<(State<f64>, State<f64>), Error> {
    let &[a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11] = a else {
        return Err(Error::NoValue {
            reason: "12 arguments",
        });
    };
    Ok((
        State {
            r: [a0, a1, a2],
            v: [a3, a4, a5],
        },
        State {
            r: [a6, a7, a8],
            v: [a9, a10, a11],
        },
    ))
}

#[test]
fn a_relative_error_of_1e_12_fails() {
    let r = common::replay::<f64, _>("closest_approach", |_, f, a| {
        let (s1, s2) = states(a)?;
        closest_approach(s1, s2).map(|x| match f {
            "t" => x.t,
            "miss" => x.miss * (1.0 + 1e-12),
            _ => x.speed,
        })
    });
    assert!(r.is_err_and(|e| e.contains("failed rows")));
}

#[test]
fn a_value_for_an_error_row_fails() {
    let r = common::replay::<f64, _>("normal_interval", |_, _, a| {
        Ok(normal_interval(a[0], a[1]).unwrap_or(0.5))
    });
    assert!(r.is_err_and(|e| e.contains("expected")));
}

#[test]
fn a_wrong_input_name_fails() {
    let r = common::replay::<f32, _>("normal_interval", |_, _, a| {
        normal_interval(a[0], a[1]).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })
    });
    assert!(r.is_err_and(|e| e.contains("InvalidInput")));
}

/// The textbook smaller eigenvalue `(sxx + syy) / 2 - d` cancels for a thin ellipse: it fails.
#[test]
fn the_textbook_minor_eigenvalue_fails() {
    for_type::<f64>();
    for_type::<f32>();
}

fn for_type<T: Float + core::str::FromStr>() {
    let r = common::replay::<T, _>("principal_2d", |_, f, a| {
        let &[sxx, sxy, syy] = a else {
            return Err(Error::NoValue {
                reason: "three arguments",
            });
        };
        let p = principal_2d(sxx, sxy, syy)?;
        Ok(match f {
            "var_minor" => {
                sxx * T::HALF + syy * T::HALF - (sxx * T::HALF - syy * T::HALF).hypot(sxy)
            }
            "var_major" => p.var_major,
            _ => p.angle,
        })
    });
    assert!(r.is_err_and(|e| e.contains("route O")));
}

/// The textbook form `(erf(hi / sqrt 2) - erf(lo / sqrt 2)) / 2` cancels in the tail and for a
/// short interval: it fails.
#[test]
fn the_textbook_erf_difference_fails() {
    let r = common::replay::<f64, _>("normal_interval", |_, _, a| {
        let v = normal_interval(a[0], a[1])?;
        if a[0].is_finite() && a[1].is_finite() {
            let s = core::f64::consts::FRAC_1_SQRT_2;
            Ok((Float::erf(a[1] * s) - Float::erf(a[0] * s)) * 0.5)
        } else {
            Ok(v)
        }
    });
    assert!(r.is_err_and(|e| e.contains("route O")));
}

/// Given an eigenvalue above f32 range, when computed, then `NoValue` is returned consistently.
#[test]
fn principal_2d_f32_overflow_is_rejected() {
    let result = principal_2d(f32::MAX, f32::MAX / 2.0, f32::MAX);
    assert!(matches!(
        result,
        Err(Error::NoValue { reason }) if reason.starts_with("the result is not a finite value")
    ));
}

/// Given a finite eigenvalue near f32 range, when computed, then its finite value is retained.
#[test]
fn principal_2d_f32_near_limit_stays_finite() {
    let diagonal = f32::MAX * 0.98;
    let result = principal_2d(diagonal, 0.0, diagonal).unwrap();
    assert!(result.var_major.is_finite());
    assert!(result.var_major > f32::MAX * 0.97);
}
