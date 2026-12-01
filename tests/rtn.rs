//! RTN reference replay (O and X), errors, and geometric properties (P).
use ricemath_conjunction::approach::{cov_inertial_to_rtn, cov_rtn_to_inertial, rtn_frame};
use ricemath_conjunction::{Cov3, Error, Float, State};

fn evaluate<T: Float>(name: &str, field: &str, a: &[T]) -> Result<T, Error> {
    let (&[rx, ry, rz, vx, vy, vz], tail) = a.split_at(6) else {
        return Err(Error::NoValue {
            reason: "fixture shape",
        });
    };
    let s = State {
        r: [rx, ry, rz],
        v: [vx, vy, vz],
    };
    let (names, values) = if name == "rtn_frame" {
        let f = rtn_frame(s)?;
        (
            "x_x x_y x_z y_x y_y y_z z_x z_y z_z",
            [f.x, f.y, f.z].concat(),
        )
    } else {
        let &[xx, xy, xz, yy, yz, zz] = tail else {
            return Err(Error::NoValue {
                reason: "fixture shape",
            });
        };
        let c = Cov3 {
            xx,
            xy,
            xz,
            yy,
            yz,
            zz,
        };
        let c = if name == "cov_rtn_to_inertial" {
            cov_rtn_to_inertial(s, c)?
        } else {
            cov_inertial_to_rtn(s, c)?
        };
        (
            "xx xy xz yy yz zz",
            vec![c.xx, c.xy, c.xz, c.yy, c.yz, c.zz],
        )
    };
    Ok(names
        .split_whitespace()
        .zip(values)
        .find(|(f, _)| *f == field)
        .unwrap()
        .1)
}

fn replay<T: Float + core::str::FromStr>(data: &str) {
    let mut counts = [(0, 0); 3];
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let cols: Vec<_> = line.split('\t').collect();
        let &[name, field, args, error, o, scale, k, x] = cols.as_slice() else {
            assert_eq!(cols.len(), 8);
            continue;
        };
        let a: Vec<T> = args
            .split_whitespace()
            .map(|s| s.parse().ok().unwrap())
            .collect();
        let result = evaluate(name, field, &a);
        let i = match name {
            "rtn_frame" => 0,
            "cov_rtn_to_inertial" => 1,
            _ => 2,
        };
        let count = counts.get_mut(i).unwrap();
        count.0 += 1;
        if error == "-" {
            let y = result.unwrap().to_f64();
            let double: Vec<f64> = args
                .split_whitespace()
                .map(|v| v.parse().unwrap())
                .collect();
            let near = evaluate(name, field, &double).unwrap();
            let o: f64 = o.parse().unwrap();
            let bound =
                k.parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale.parse::<f64>().unwrap();
            assert!(
                (y - near).abs() <= bound + 64.0 * f64::EPSILON * scale.parse::<f64>().unwrap()
            );
            assert!((y - o).abs() <= bound, "{line}: y={y}, bound={bound}");
            if x != "-" {
                let x: f64 = x.parse().unwrap();
                assert!(
                    (y - x).abs() <= bound + (x - o).abs(),
                    "{line}: route X y={y}"
                );
            }
        } else {
            count.1 += 1;
            match result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(error, format!("InvalidInput:{name}"));
                }
                Err(Error::NoValue { .. }) => assert_eq!(error, "NoValue"),
                other => assert_eq!(format!("{other:?}"), error, "{line}"),
            }
        }
    }
    for (rows, errors) in counts {
        assert!(rows >= 150 && errors >= 20);
    }
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/rtn.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/rtn_f32.tsv"));
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}
#[test]
fn frame_and_covariance_properties() {
    for s in [
        State {
            r: [6778.137, 12.5, -3.25],
            v: [0.1, 7.6, 1.2],
        },
        State {
            r: [1.0, 0.0, 0.0],
            v: [1.0, 1e-12, 0.0],
        },
    ] {
        let f = rtn_frame(s).unwrap();
        let ([xx, xy, xz], [yx, yy, yz]) = (f.x, f.y);
        let cross = [xy * yz - xz * yy, xz * yx - xx * yz, xx * yy - xy * yx];
        for (a, b) in cross.into_iter().zip(f.z) {
            assert!((a - b).abs() < 1e-14);
        }
        for a in [f.x, f.y, f.z] {
            assert!((dot(a, a) - 1.0).abs() < 1e-14);
        }
        for (a, b) in [(f.x, f.y), (f.x, f.z), (f.y, f.z)] {
            assert!(dot(a, b).abs() < 1e-14);
        }
        let c = Cov3 {
            xx: 4.0,
            xy: 0.2,
            xz: -0.1,
            yy: 2.0,
            yz: 0.3,
            zz: 1.0,
        };
        let d = cov_rtn_to_inertial(s, c).unwrap();
        let e = cov_inertial_to_rtn(s, d).unwrap();
        let bound = 64.0 * f64::EPSILON * (c.xx + c.yy + c.zz);
        assert!((d.xx + d.yy + d.zz - c.xx - c.yy - c.zz).abs() <= bound);
        for (a, b) in [c.xx, c.xy, c.xz, c.yy, c.yz, c.zz]
            .into_iter()
            .zip([e.xx, e.xy, e.xz, e.yy, e.yz, e.zz])
        {
            assert!((a - b).abs() <= bound);
        }
    }
}
