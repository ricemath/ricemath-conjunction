//! Checks `pc_chan_u` against a central difference of the plain call and the nominal bits.
use ricemath_conjunction::chan::{pc_chan_propagate, pc_chan_u};
use ricemath_conjunction::uncertain::Measured;
use ricemath_conjunction::{Encounter, pc_chan};

fn plain(v: [f64; 6]) -> f64 {
    let e = Encounter {
        xm: v[0],
        zm: v[1],
        sxx: v[2],
        sxz: v[3],
        szz: v[4],
    };
    pc_chan(e, v[5]).unwrap()
}

#[test]
fn value_bits_and_exact_inputs() {
    let v = [1.0_f64, 0.5, 4.0, 0.5, 2.0, 0.9];
    let m = v.map(Measured::exact);
    let out = pc_chan_u(m[0], m[1], m[2], m[3], m[4], m[5]).unwrap();
    assert_eq!(out.value.to_bits(), plain(v).to_bits());
    assert_eq!(out.std_dev, 0.0);
}

#[test]
fn gradient_matches_central_difference() {
    let v = [1.0_f64, 0.5, 4.0, 0.5, 2.0, 0.9];
    let g = pc_chan_propagate(v, [0.0; 6], None).unwrap().gradient;
    for i in 0..6 {
        let h = 1e-6 * v[i].abs().max(1.0);
        let (mut a, mut b) = (v, v);
        a[i] += h;
        b[i] -= h;
        let d = (plain(a) - plain(b)) / (2.0 * h);
        assert!((g[i] - d).abs() <= 1e-6 * d.abs().max(1e-6), "input {i}");
    }
}

#[test]
fn zero_miss_warns_and_negative_std_dev_errors() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let out = pc_chan_u(
        m(0.0, 0.1),
        m(0.0, 0.1),
        m(4.0, 0.0),
        m(0.0, 0.0),
        m(2.0, 0.0),
        m(0.9, 0.0),
    )
    .unwrap();
    assert!(out.warning.is_some());
    assert!(Measured::new(1.0_f64, -1.0).is_err());
}
