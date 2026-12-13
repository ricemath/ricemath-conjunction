//! Pins for the facts behind the mutants of `docs/mutants/10-foster-normal.md`. Each mutant of
//! that list gives the same result as the real code; these tests check the facts that make it so.
use ricemath_conjunction::normal::normal_upper_quantile;
use ricemath_conjunction::{Encounter, Float, pc_equal_area_square, pc_foster, principal_2d};

/// Given a matrix whose major variance underflows to zero (both diagonal terms are the
/// smallest subnormal), when the principal axes are computed, then the minor variance is `+0`
/// (the `0 / 0` of a `>=` test is mapped to zero by `max`).
#[test]
fn subnormal_diagonal_gives_zero_minor_variance() {
    let tiny = f64::from_bits(1);
    let p = principal_2d(tiny, 0.0, tiny).unwrap();
    assert_eq!(p.var_major.to_bits(), 0);
    assert_eq!(p.var_minor.to_bits(), 0);
    let tiny = f32::from_bits(1);
    let p = principal_2d(tiny, 0.0, tiny).unwrap();
    assert_eq!((p.var_major.to_bits(), p.var_minor.to_bits()), (0, 0));
}

/// Given a miss mirrored through the origin and radii from the series branch to the erf
/// branches (inside, straddling and outside the square), when the equal-area square is
/// computed, then the bits are equal: the centred mass is exactly even in its centre.
#[test]
fn square_mass_is_bit_even_in_the_miss() {
    fn check<T: Float>() {
        for r in [
            T::ONE / T::from(8),
            T::HALF,
            T::TWO,
            T::from(6),
            T::from(40),
        ] {
            for (xm, zm) in [
                (T::HALF, T::ONE),
                (T::from(3), T::from(5)),
                (T::ZERO, T::TWO),
            ] {
                let e = Encounter {
                    xm,
                    zm,
                    sxx: T::from(3),
                    sxz: T::ONE,
                    szz: T::TWO,
                };
                let m = Encounter {
                    xm: -xm,
                    zm: -zm,
                    ..e
                };
                let a = pc_equal_area_square(e, r).unwrap();
                let b = pc_equal_area_square(m, r).unwrap();
                assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
            }
        }
    }
    check::<f64>();
    check::<f32>();
}

/// Given a miss mirrored in `z` only, when `pc_foster` runs, then the result is stable to a
/// few ulps: the sign of the chord centre does not change the mass.
#[test]
fn foster_is_even_in_the_chord_centre() {
    fn check<T: Float>() {
        for r in [T::ONE / T::from(16), T::HALF, T::TWO] {
            let e = Encounter {
                xm: T::ONE,
                zm: T::HALF,
                sxx: T::from(4),
                sxz: T::ZERO,
                szz: T::ONE,
            };
            let m = Encounter { zm: -e.zm, ..e };
            let a = pc_foster(e, r).unwrap().to_f64();
            let b = pc_foster(m, r).unwrap().to_f64();
            assert!((a - b).abs() <= 64.0 * T::EPSILON.to_f64() * a.abs());
        }
    }
    check::<f64>();
    check::<f32>();
}

/// Given the quantile at `q` and `1 - q` for `q = 1/4`, when both are computed, then they are
/// equal in magnitude and opposite in sign (so `q == 1/2` is the only tie in the sign test).
#[test]
fn quantile_quarter_is_odd_in_bits() {
    let lo = normal_upper_quantile(0.25_f64).unwrap();
    let hi = normal_upper_quantile(0.75_f64).unwrap();
    assert_eq!(lo.to_bits(), (-hi).to_bits());
    assert_eq!(normal_upper_quantile(0.5_f64).unwrap().to_bits(), 0);
}
