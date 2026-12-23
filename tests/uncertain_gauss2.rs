//! Given measured inputs, when the _u forms of gauss2 run, then they agree with the plain call
//! and with a central difference of it.
use ricemath_conjunction::gauss2::{
    pc_small_radius_propagate, pc_small_radius_u, principal_2d_propagate, principal_2d_u,
};
use ricemath_conjunction::uncertain::Measured;
use ricemath_conjunction::{Encounter, pc_small_radius, principal_2d};

fn plain(v: [f64; 6]) -> f64 {
    let e = Encounter {
        xm: v[0],
        zm: v[1],
        sxx: v[2],
        sxz: v[3],
        szz: v[4],
    };
    pc_small_radius(e, v[5]).unwrap()
}

#[test]
fn small_radius_gradient_matches_central_difference() {
    let v: [f64; 6] = [1.0, 0.5, 4.0, 0.5, 2.0, 0.3];
    let p = pc_small_radius_propagate(v, [0.0; 6], None).unwrap();
    assert_eq!(p.output.value.to_bits(), plain(v).to_bits());
    assert_eq!(p.output.std_dev, 0.0);
    for i in 0..6 {
        let h = 1e-6;
        let (mut a, mut b) = (v, v);
        a[i] += h;
        b[i] -= h;
        let fd = (plain(a) - plain(b)) / (2.0 * h);
        assert!(
            (p.gradient[i] - fd).abs() <= 1e-7 * fd.abs().max(1e-3),
            "input {i}"
        );
    }
}

#[test]
fn small_radius_std_dev_and_warning() {
    let m = |x: f64, s: f64| Measured::new(x, s).unwrap();
    let r = pc_small_radius_u(
        m(1.0, 0.1),
        m(0.5, 0.0),
        m(4.0, 0.0),
        m(0.5, 0.0),
        m(2.0, 0.0),
        m(0.3, 0.2),
    )
    .unwrap();
    assert!(r.std_dev > 0.0 && r.warning.is_some());
    assert!(Measured::new(1.0, -1.0_f64).is_err());
}

#[test]
fn principal_jump_and_exact_values() {
    let m = |x: f64, s: f64| Measured::new(x, s).unwrap();
    let ok = principal_2d_u(m(3.0, 0.01), m(0.5, 0.01), m(1.0, 0.01)).unwrap();
    let plain_p = principal_2d(3.0_f64, 0.5, 1.0).unwrap();
    let major = ok.var_major.unwrap();
    assert_eq!(major.value.to_bits(), plain_p.var_major.to_bits());
    assert!(major.std_dev > 0.0 && ok.angle.is_ok() && ok.angle.unwrap().warning.is_none());
    let seam = principal_2d_u(m(1.0, 0.1), m(0.0, 0.1), m(1.0, 0.1)).unwrap();
    assert!(seam.angle.is_err() && seam.var_major.is_err());
    let near = principal_2d_u(m(1.0, 0.1), m(0.05, 0.1), m(1.0, 0.1)).unwrap();
    assert!(near.angle.is_err() && near.var_major.unwrap().warning.is_some());
    let exact = principal_2d_u(m(1.0, 0.0), m(0.0, 0.0), m(1.0, 0.0)).unwrap();
    assert_eq!(exact.var_major.unwrap().std_dev, 0.0);
    let all = principal_2d_propagate([1.0_f64, 0.0, 1.0], [0.0; 3], None).unwrap();
    assert!(all.var_major.is_err());
}

#[test]
fn principal_gradient_matches_central_difference() {
    let v = [3.0_f64, 0.5, 1.0];
    let p = principal_2d_propagate(v, [0.0; 3], None).unwrap();
    let f = |w: [f64; 3]| principal_2d(w[0], w[1], w[2]).unwrap();
    for i in 0..3 {
        let h = 1e-6;
        let (mut a, mut b) = (v, v);
        a[i] += h;
        b[i] -= h;
        let (fa, fb) = (f(a), f(b));
        let d = [
            (fa.var_major - fb.var_major) / (2.0 * h),
            (fa.var_minor - fb.var_minor) / (2.0 * h),
            (fa.angle - fb.angle) / (2.0 * h),
        ];
        let g = [
            p.var_major.unwrap().gradient[i],
            p.var_minor.unwrap().gradient[i],
            p.angle.unwrap().gradient[i],
        ];
        for k in 0..3 {
            assert!((g[k] - d[k]).abs() < 1e-7, "output {k} input {i}");
        }
    }
}
