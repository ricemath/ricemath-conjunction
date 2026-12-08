//! Tests that pin the code facts which make the mutants of `docs/mutants/6-foster-normal.md`
//! equivalent: the centred normal mass is even in its centre, the Foster and square
//! probabilities do not change when the miss is mirrored, the quantile at a tail of exactly
//! `1/4` is the fixture value, and the principal axes of the zero matrix are zero.
use ricemath_conjunction::normal::normal_upper_quantile;
use ricemath_conjunction::{
    Encounter, Error, Float, normal_centred, pc_equal_area_square, pc_foster, principal_2d,
};

/// Half widths and centres at the branch limits of `normal::mass`: `h = 1/8`,
/// `|c| h = 1`, `c = h` (a bound at zero), and points on each side.
fn grid<T: Float>() -> Vec<(T, T)> {
    let eighth = T::ONE / T::from(8);
    let mut out = Vec::new();
    for h in [
        eighth,
        eighth - T::EPSILON,
        eighth + T::EPSILON,
        T::HALF,
        T::ONE,
        T::from(3),
    ] {
        for c in [
            T::ZERO,
            h,
            T::ONE / h,
            T::HALF,
            T::ONE,
            T::TWO,
            T::from(8),
            h * T::TWO,
        ] {
            out.push((c, h));
        }
    }
    for k in 1_u16..=64 {
        out.push((T::from(k) / T::from(16), T::from(k) / T::from(64)));
    }
    out
}

fn bits<T: Float>(x: T) -> u64 {
    x.to_f64().to_bits()
}

/// Given centres and half widths at the branch limits, when the centre changes sign,
/// then `normal_centred` gives the same bits (the fact behind `square.rs` lines 94 and 95
/// and `foster.rs` line 278).
#[test]
fn centred_mass_is_even_in_the_centre() {
    fn check<T: Float>() {
        for (c, h) in grid::<T>() {
            let plus = normal_centred(c, h).unwrap();
            let minus = normal_centred(-c, h).unwrap();
            assert_eq!(bits(plus), bits(minus), "c={c}, h={h}");
        }
    }
    check::<f32>();
    check::<f64>();
}

/// Given an encounter and its mirror `zm -> -zm`, when the square and Foster probabilities
/// are computed, then the bits do not change; the square also keeps its bits for `xm -> -xm`.
/// (Foster integrates over `t` from `-pi/2`, so an `xm` mirror may change its last bits.)
#[test]
fn mirrored_miss_gives_the_same_bits() {
    fn check<T: Float>() {
        let tenth = T::ONE / T::from(10);
        for (xm, zm, sxx, sxz, szz, r) in [
            // Small radius: the Foster chord cache is made.
            (T::HALF, T::ONE, T::TWO, T::ZERO, T::ONE, tenth),
            (T::ZERO, T::TWO, T::from(4), T::ZERO, T::ONE, tenth),
            // Large radius: no cache; the disk crosses the axes.
            (T::ONE, T::HALF, T::from(3), T::ZERO, T::ONE, T::TWO),
            (T::ZERO, T::ZERO, T::ONE, T::ZERO, T::ONE, T::ONE),
        ] {
            let e = Encounter {
                xm,
                zm,
                sxx,
                sxz,
                szz,
            };
            let z = Encounter {
                xm,
                zm: -zm,
                sxx,
                sxz,
                szz,
            };
            let x = Encounter {
                xm: -xm,
                zm,
                sxx,
                sxz,
                szz,
            };
            let f = pc_foster(e, r).unwrap();
            assert_eq!(bits(f), bits(pc_foster(z, r).unwrap()), "foster zm, r={r}");
            let s = pc_equal_area_square(e, r).unwrap();
            assert_eq!(
                bits(s),
                bits(pc_equal_area_square(z, r).unwrap()),
                "square zm"
            );
            assert_eq!(
                bits(s),
                bits(pc_equal_area_square(x, r).unwrap()),
                "square xm"
            );
            assert!(f > T::ZERO && f < T::ONE && s > T::ZERO && s < T::ONE);
        }
    }
    check::<f32>();
    check::<f64>();
}

/// The rounded oracle value `O` of `normal_upper_quantile` at `q` from a quantile fixture.
fn fixture(path: &str, q: &str) -> f64 {
    let text = std::fs::read_to_string(path).unwrap();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.first() == Some(&"normal_upper_quantile") && fields.get(2) == Some(&q) {
            return fields[4].parse().unwrap();
        }
    }
    panic!("no fixture row for q={q} in {path}");
}

/// Given a tail of exactly `1/4` (the start point switch of `normal_upper_quantile`), when
/// the quantile is computed in both precisions, then it has the bits of the rounded fixture
/// value, for `q = 1/4` and `q = 3/4`.
#[test]
fn quantile_at_a_quarter_tail_has_the_fixture_bits() {
    for q in ["0.25", "0.75"] {
        let want = fixture("tests/data/quantile.tsv", q);
        let got = normal_upper_quantile(q.parse::<f64>().unwrap()).unwrap();
        assert_eq!(got.to_bits(), want.to_bits(), "f64 q={q}");
        let want = fixture("tests/data/quantile_f32.tsv", q);
        let got = normal_upper_quantile(q.parse::<f32>().unwrap()).unwrap();
        assert_eq!(f64::from(got).to_bits(), want.to_bits(), "f32 q={q}");
    }
}

/// Given the zero matrix (with signed zeros), when the principal axes are computed, then
/// both variances and the angle are `+0` (the `0 / 0` of the minor variance is not seen).
#[test]
fn principal_axes_of_the_zero_matrix_are_zero() {
    for (sxx, sxy, syy) in [(0.0_f64, 0.0, 0.0), (-0.0, -0.0, -0.0), (0.0, -0.0, -0.0)] {
        let p = principal_2d(sxx, sxy, syy).unwrap();
        assert_eq!(p.var_major.to_bits(), 0, "{sxx} {sxy} {syy}");
        assert_eq!(p.var_minor.to_bits(), 0, "{sxx} {sxy} {syy}");
        assert_eq!(p.angle.to_bits(), 0, "{sxx} {sxy} {syy}");
    }
    let p = principal_2d(0.0_f32, 0.0, 0.0).unwrap();
    assert_eq!((p.var_major.to_bits(), p.var_minor.to_bits()), (0, 0));
}

/// Given an `f32` encounter whose major axis is the `z` axis (angle `pi/2`) and a radius small
/// enough for the chord cache, when `pc_foster` runs, then it gives the documented
/// `InvalidInput` named `"half"`: `cos t` is negative at a node next to the rounded `pi/2`
/// endpoint, and `Disk::integrand` must send that negative width to `normal_centred`, not to
/// the cache (kills `foster.rs` line 155, col 21 `>=` to `<`, col 32 and col 63 `&&` to `||`).
#[test]
fn negative_chord_width_near_the_endpoint_is_an_error_in_f32() {
    for r in [0.1_f32, 0.05] {
        let e = Encounter {
            xm: 0.0_f32,
            zm: 2.0,
            sxx: 1.0,
            sxz: 0.0,
            szz: 4.0,
        };
        let got = pc_foster(e, r);
        assert!(
            matches!(got, Err(Error::InvalidInput { name: "half", .. })),
            "r={r}: {got:?}"
        );
    }
}
