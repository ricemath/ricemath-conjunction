//! Three-dimensional miss distance: oracle replay (routes O and X) and properties (route P).

use ricemath_conjunction::distance3::{
    mahalanobis_3d, mahalanobis_3d_batch, mahalanobis_3d_combined, mahalanobis_3d_tail,
};
use ricemath_conjunction::{Cov3, Encounter, Error, Float, State, encounter_plane, mahalanobis_2d};

fn cov<T: Copy>(a: &[T]) -> Cov3<T> {
    Cov3 {
        xx: a[0],
        xy: a[1],
        xz: a[2],
        yy: a[3],
        yz: a[4],
        zz: a[5],
    }
}

fn error_name(e: Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        other => format!("{other:?}"),
    }
}

fn replay<T: Float + core::str::FromStr>(data: &str) {
    let mut counts = [0_usize; 2];
    for line in data.lines().filter(|l| !l.starts_with('#')) {
        let mut cells = line.split('\t');
        let name = cells.next().unwrap();
        let tail = name == "mahalanobis_3d_tail";
        for cell in cells {
            counts[usize::from(tail)] += 1;
            let (input, result) = cell.split_once('|').unwrap();
            let args: Vec<T> = input.split(' ').map(|s| s.parse().ok().unwrap()).collect();
            let got = match name {
                "mahalanobis_3d_tail" => mahalanobis_3d_tail(args[0]),
                "mahalanobis_3d" => {
                    let (r1, r2) = ([args[0], args[1], args[2]], [args[3], args[4], args[5]]);
                    mahalanobis_3d(r1, r2, cov(&args[6..12]), cov(&args[12..18]))
                }
                _ => {
                    // Route P: the combined and batch forms give the scalar result.
                    let (r1, r2) = ([args[0], args[1], args[2]], [args[3], args[4], args[5]]);
                    let (a, b) = (cov(&args[6..12]), cov(&args[12..18]));
                    let scalar = mahalanobis_3d(r1, r2, a, b);
                    let mut out = [Ok(T::ZERO)];
                    mahalanobis_3d_batch(&[r1], &[r2], &[a], &[b], &mut out).unwrap();
                    assert_eq!(out[0], scalar, "{cell}");
                    let sum = Cov3 {
                        xx: a.xx + b.xx,
                        xy: a.xy + b.xy,
                        xz: a.xz + b.xz,
                        yy: a.yy + b.yy,
                        yz: a.yz + b.yz,
                        zz: a.zz + b.zz,
                    };
                    let r = [r2[0] - r1[0], r2[1] - r1[1], r2[2] - r1[2]];
                    let combined = mahalanobis_3d_combined(r, sum);
                    if name == "mahalanobis_3d_batch" {
                        out[0]
                    } else {
                        combined
                    }
                }
            };
            let mut f = result.split(' ');
            let (error, o, scale, x) = (
                f.next().unwrap(),
                f.next().unwrap(),
                f.next().unwrap(),
                f.next().unwrap(),
            );
            if error != "-" {
                let actual = error_name(got.unwrap_err());
                if name == "mahalanobis_3d_combined" {
                    // The combined form names its arguments `r` and `c`.
                    assert!(
                        actual == "InvalidInput:r" || actual == "InvalidInput:c",
                        "{cell}"
                    );
                } else {
                    assert_eq!(error, actual, "{cell}");
                }
                continue;
            }
            let y = got.unwrap().to_f64();
            let o: f64 = o.parse().unwrap();
            let scale: f64 = scale.parse().unwrap();
            let bound = 64.0 * T::EPSILON.to_f64() * scale * o.abs() + T::MIN_POSITIVE.to_f64();
            assert!((y - o).abs() <= bound, "O: {cell}: {y} {o}");
            if x != "-" {
                let x: f64 = x.parse().unwrap();
                assert!((y - x).abs() <= bound + (x - o).abs(), "X: {cell}");
            }
        }
    }
    assert!(counts[0] >= 100 && counts[1] >= 10, "{counts:?}");
}

#[test]
fn replay_oracles() {
    replay::<f64>(include_str!("data/distance3.tsv"));
    replay::<f32>(include_str!("data/distance3_f32.tsv"));
}

#[test]
fn tail_at_two_is_the_check_value() {
    let p = mahalanobis_3d_tail(2.0_f64).unwrap();
    assert!((p - 0.261_464_129_949_111).abs() <= 1e-14);
    assert_eq!(mahalanobis_3d_tail(0.0_f64).unwrap(), 1.0);
}

#[test]
fn tail_is_decreasing() {
    let mut last = 2.0_f64;
    for k in 0..60_u8 {
        let p = mahalanobis_3d_tail(f64::from(k) * 0.25).unwrap();
        assert!(p < last && (0.0..=1.0).contains(&p));
        last = p;
    }
}

fn rotate(m: [[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2])
}

#[test]
fn rotation_of_both_states_keeps_d() {
    let (s, c) = 0.7_f64.sin_cos();
    let (s2, c2) = (-0.4_f64).sin_cos();
    let rz = [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]];
    let rx = [[1.0, 0.0, 0.0], [0.0, c2, -s2], [0.0, s2, c2]];
    let q: [[f64; 3]; 3] =
        [0, 1, 2].map(|i| [0, 1, 2].map(|j| (0..3).map(|k| rx[i][k] * rz[k][j]).sum()));
    let c1 = Cov3 {
        xx: 2.0,
        xy: 0.5,
        xz: -0.25,
        yy: 3.0,
        yz: 0.75,
        zz: 4.0,
    };
    let c2m = Cov3 {
        xx: 1.0,
        xy: 0.1,
        xz: 0.0,
        yy: 2.0,
        yz: 0.0,
        zz: 3.0,
    };
    let rot = |c: Cov3<f64>| {
        let m = [[c.xx, c.xy, c.xz], [c.xy, c.yy, c.yz], [c.xz, c.yz, c.zz]];
        // Q M Q^T
        let qm: [[f64; 3]; 3] =
            [0, 1, 2].map(|i| [0, 1, 2].map(|j| (0..3).map(|k| q[i][k] * m[k][j]).sum()));
        let r: [[f64; 3]; 3] =
            [0, 1, 2].map(|i| [0, 1, 2].map(|j| (0..3).map(|k| qm[i][k] * q[j][k]).sum()));
        Cov3 {
            xx: r[0][0],
            xy: r[0][1],
            xz: r[0][2],
            yy: r[1][1],
            yz: r[1][2],
            zz: r[2][2],
        }
    };
    let (a, b) = ([100.0, -20.0, 5.0], [101.0, -19.0, 7.0]);
    let d0 = mahalanobis_3d(a, b, c1, c2m).unwrap();
    let d1 = mahalanobis_3d(rotate(q, a), rotate(q, b), rot(c1), rot(c2m)).unwrap();
    assert!((d0 - d1).abs() <= 1e-12 * d0, "{d0} {d1}");
}

#[test]
fn encounter_plane_distance_is_not_larger() {
    let s1 = State {
        r: [7000.0_f64, 0.0, 0.0],
        v: [0.0, 7.5, 0.0],
    };
    let s2 = State {
        r: [7001.0, 2.0, 0.5],
        v: [0.0, -7.0, 0.1],
    };
    let c1 = Cov3 {
        xx: 1.0,
        xy: 0.1,
        xz: 0.0,
        yy: 2.0,
        yz: 0.0,
        zz: 3.0,
    };
    let c2 = Cov3 {
        xx: 2.0,
        xy: 0.0,
        xz: 0.1,
        yy: 1.0,
        yz: 0.0,
        zz: 1.5,
    };
    let e: Encounter<f64> = encounter_plane(s1, s2, c1, c2).unwrap();
    let d2 = mahalanobis_2d(e).unwrap();
    // The relative position at the epoch differs from the miss point, so use the miss point:
    // r = xm along the miss vector gives the plane distance for the same covariance.
    let ap = ricemath_conjunction::closest_approach(s1, s2).unwrap();
    let f = ricemath_conjunction::encounter_frame(s1, s2).unwrap();
    let r = f.x.map(|v| v * ap.miss);
    let sum = Cov3 {
        xx: 3.0,
        xy: 0.1,
        xz: 0.1,
        yy: 3.0,
        yz: 0.0,
        zz: 4.5,
    };
    let d3 = mahalanobis_3d_combined(r, sum).unwrap();
    assert!(d2 <= d3 * (1.0 + 1e-12), "{d2} {d3}");
}

#[test]
fn batch_matches_scalar_and_checks_lengths() {
    let c = Cov3 {
        xx: 2.0_f64,
        xy: 0.5,
        xz: 0.0,
        yy: 3.0,
        yz: 0.0,
        zz: 4.0,
    };
    let r1 = [[0.0; 3], [1.0, 2.0, 3.0]];
    let r2 = [[1.0, 1.0, 1.0], [f64::NAN, 0.0, 0.0]];
    let mut out = [Ok(0.0); 2];
    mahalanobis_3d_batch(&r1, &r2, &[c, c], &[c, c], &mut out).unwrap();
    assert_eq!(out[0], mahalanobis_3d(r1[0], r2[0], c, c));
    assert_eq!(out[1], mahalanobis_3d(r1[1], r2[1], c, c));
    assert!(out[1].is_err());
    let mut sentinel = [Ok(7.0); 2];
    let e = mahalanobis_3d_batch(&r1, &r2, &[c], &[c, c], &mut sentinel).unwrap_err();
    assert_eq!((e.argument, e.expected, e.actual), ("c1", 2, 1));
    assert_eq!(sentinel, [Ok(7.0); 2]);
}

#[test]
fn one_invalid_input_for_each_argument() {
    let c = Cov3 {
        xx: 1.0_f64,
        xy: 0.0,
        xz: 0.0,
        yy: 1.0,
        yz: 0.0,
        zz: 1.0,
    };
    let z = [0.0; 3];
    let bad = [f64::NAN, 0.0, 0.0];
    let name = |r: Result<f64, Error>| error_name(r.unwrap_err());
    assert_eq!(name(mahalanobis_3d(bad, z, c, c)), "InvalidInput:r1");
    assert_eq!(name(mahalanobis_3d(z, bad, c, c)), "InvalidInput:r2");
    assert_eq!(
        name(mahalanobis_3d(
            z,
            z,
            Cov3 {
                xy: f64::INFINITY,
                ..c
            },
            c
        )),
        "InvalidInput:c1"
    );
    assert_eq!(
        name(mahalanobis_3d(z, z, c, Cov3 { zz: f64::NAN, ..c })),
        "InvalidInput:c2"
    );
    let zero = Cov3 {
        xx: 0.0,
        xy: 0.0,
        xz: 0.0,
        yy: 0.0,
        yz: 0.0,
        zz: 0.0,
    };
    assert_eq!(name(mahalanobis_3d(z, z, zero, zero)), "InvalidInput:c2");
    assert_eq!(name(mahalanobis_3d_combined(bad, c)), "InvalidInput:r");
    assert_eq!(name(mahalanobis_3d_combined(z, zero)), "InvalidInput:c");
    for d in [-1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            error_name(mahalanobis_3d_tail(d).unwrap_err()),
            "InvalidInput:d"
        );
    }
}

/// Prints the largest error of each fixture in units of eps and of eps times the condition number.
/// Run: `cargo test --test distance3 print_accuracy -- --ignored --nocapture`.
#[test]
#[ignore = "measurement for docs/expansion/distance-in-three-dimensions.md"]
fn print_accuracy() {
    fn measure<T: Float + core::str::FromStr>(data: &str, label: &str) {
        let mut worst = [0.0_f64; 2];
        for line in data.lines().filter(|l| !l.starts_with('#')) {
            let mut cells = line.split('\t');
            let name = cells.next().unwrap();
            if name == "mahalanobis_3d_combined" || name == "mahalanobis_3d_batch" {
                continue;
            }
            for cell in cells {
                let (input, result) = cell.split_once('|').unwrap();
                let f: Vec<&str> = result.split(' ').collect();
                if f[0] != "-" {
                    continue;
                }
                let a: Vec<T> = input.split(' ').map(|s| s.parse().ok().unwrap()).collect();
                let y = if name == "mahalanobis_3d_tail" {
                    mahalanobis_3d_tail(a[0])
                } else {
                    mahalanobis_3d(
                        [a[0], a[1], a[2]],
                        [a[3], a[4], a[5]],
                        cov(&a[6..12]),
                        cov(&a[12..18]),
                    )
                }
                .unwrap()
                .to_f64();
                let o: f64 = f[1].parse().unwrap();
                let scale: f64 = f[2].parse().unwrap();
                if o > T::MIN_POSITIVE.to_f64() {
                    let e = ((y - o) / o).abs() / T::EPSILON.to_f64();
                    let k = usize::from(name == "mahalanobis_3d_tail");
                    worst[k] = worst[k].max(e / scale);
                }
            }
        }
        println!(
            "{label}: d {:.2} eps per condition, tail {:.2} eps",
            worst[0], worst[1]
        );
    }
    measure::<f64>(include_str!("data/distance3.tsv"), "f64");
    measure::<f32>(include_str!("data/distance3_f32.tsv"), "f32");
}
