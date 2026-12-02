//! Dilution-region reference replay and scale identities.
use ricemath_conjunction::alfano::{pc_dilution_scales, pc_small_radius_scaled};
use ricemath_conjunction::{Encounter, Float, pc_max_small_radius, pc_small_radius};

fn sample<T: Float>() -> Encounter<T> {
    Encounter { xm: T::TWO, zm: T::ONE, sxx: T::from(4), sxz: T::HALF, szz: T::TWO }
}

fn properties<T: Float>() {
    let e = sample::<T>();
    let r = T::ONE / T::from(10);
    let m = pc_max_small_radius(e, r).unwrap();
    let baseline = pc_small_radius(e, r).unwrap();
    let scaled = pc_small_radius_scaled(e, r, T::ONE).unwrap();
    assert!((scaled - baseline).abs() <= T::from(64) * T::EPSILON * baseline);
    let mut previous: Option<[T; 2]> = None;
    for divisor in [2, 10, 100, 1000] {
        let threshold = m.pc / T::from(divisor);
        let [lo, hi] = pc_dilution_scales(e, r, threshold).unwrap();
        assert!(lo < m.k && m.k < hi);
        for k in [lo, hi] {
            let p = pc_small_radius_scaled(e, r, k).unwrap();
            assert!((p - threshold).abs() <= T::from(64) * T::EPSILON * threshold,
                "k={k}, p={p}, threshold={threshold}");
        }
        if let Some([old_lo, old_hi]) = previous {
            assert!(lo < old_lo && hi > old_hi);
        }
        previous = Some([lo, hi]);
    }
    let [lo, hi] = pc_dilution_scales(e, r, m.pc).unwrap();
    assert_eq!(lo.to_f64().to_bits(), m.k.to_f64().to_bits());
    assert_eq!(hi.to_f64().to_bits(), m.k.to_f64().to_bits());
}

#[test]
fn scale_properties_f64() { properties::<f64>(); }
#[test]
fn scale_properties_f32() { properties::<f32>(); }
