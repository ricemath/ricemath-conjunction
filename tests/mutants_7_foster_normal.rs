//! Tests that pin the code facts which make the mutants of `docs/mutants/7-foster-normal.md`
//! equivalent and that were not yet pinned by `tests/mutants_6_foster_normal.rs`: `asin(1)`
//! has the bits of `pi / 2`, `Float::max` drops a NaN receiver, the upper quantile is odd about
//! `q = 1/2`, and a disk edge exactly on a break-point limit gives mirrored bits.
use ricemath_conjunction::normal::normal_upper_quantile;
use ricemath_conjunction::{Encounter, Float, pc_foster};

fn bits<T: Float>(x: T) -> u64 {
    x.to_f64().to_bits()
}

/// `src/foster.rs` `Disk::break_points`, `x < 1` to `x <= 1`: the extra point `asin(1)` must
/// have the bits of the `pi / 2` padding that it replaces.
#[test]
fn asin_of_one_has_the_bits_of_the_padding() {
    fn check<T: Float>() {
        assert_eq!(bits(T::ONE.asin()), bits(T::PI * T::HALF));
        assert_eq!(bits((-T::ONE).asin()), bits(-(T::PI * T::HALF)));
    }
    check::<f64>();
    check::<f32>();
}

/// `src/gauss2.rs` `principal_2d`, `>` to `>=`: at `var_major = 0` the mutant forms `0 / 0`,
/// and `Float::max` must give 0 for that NaN.
#[test]
fn max_of_nan_and_zero_is_zero() {
    fn check<T: Float>() {
        let nan = T::ZERO / T::ZERO;
        assert!(nan.is_nan());
        assert_eq!(bits(nan.max(T::ZERO)), bits(T::ZERO));
    }
    check::<f64>();
    check::<f32>();
}

/// `src/normal.rs` `normal_upper_quantile`: `q = 1/2` returns 0 before the loop, and the result
/// for `q` and `1 - q` differs only in its sign, also at the start-point switch `tail = 1/4`.
#[test]
fn upper_quantile_is_odd_about_one_half() {
    fn check<T: Float>() {
        assert_eq!(bits(normal_upper_quantile(T::HALF).unwrap()), bits(T::ZERO));
        let quarter = T::ONE / T::from(4);
        for q in [quarter, T::ONE / T::from(8), T::ONE / T::from(3)] {
            let low = normal_upper_quantile(q).unwrap();
            let high = normal_upper_quantile(T::ONE - q).unwrap();
            assert!(low > T::ZERO);
            assert_eq!(bits(high), bits(-low));
        }
    }
    check::<f64>();
    check::<f32>();
}

/// `src/foster.rs` `Disk::break_points`: with a unit covariance and the miss at `+r` or `-r`,
/// the break-point abscissa `x` is exactly `+1` or `-1`; the probability must not change when
/// the miss is mirrored, which holds only if the point at `x = +-1` adds nothing.
#[test]
fn miss_on_the_disk_edge_gives_mirrored_bits() {
    fn check<T: Float>() {
        for r in [T::ONE, T::HALF, T::ONE / T::from(16)] {
            let at = |xm: T, zm: T| {
                let e = Encounter {
                    xm,
                    zm,
                    sxx: T::ONE,
                    sxz: T::ZERO,
                    szz: T::ONE,
                };
                pc_foster(e, r).unwrap()
            };
            let plus = at(r, T::ZERO);
            assert!(plus > T::ZERO && plus < T::ONE);
            assert_eq!(bits(at(-r, T::ZERO)), bits(plus));
            let up = at(T::ZERO, r);
            assert_eq!(bits(at(T::ZERO, -r)), bits(up));
        }
    }
    check::<f64>();
    check::<f32>();
}
