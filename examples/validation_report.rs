//! Replay all fixture rows and write a deterministic validation report as JSON.

#[path = "../tests/common/mod.rs"]
mod common;

use core::fmt::Write;
use core::str::FromStr;
use ricemath_conjunction::{
    Approach, Cov3, Encounter, Error, Float, Frame, PcMax, Principal2, State, apsis_gap,
    closest_approach, encounter_duration, encounter_frame, encounter_plane, mahalanobis_2d,
    normal_centred, normal_interval, pc_chan, pc_equal_area_square, pc_foster, pc_max_small_radius,
    pc_small_radius, principal_2d,
};

fn states<T: Float>(a: &[T]) -> Result<(State<T>, State<T>), Error> {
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

fn pick_approach<T: Float>(s: &Approach<T>, field: &str) -> Result<T, Error> {
    match field {
        "t" => Ok(s.t),
        "miss" => Ok(s.miss),
        "speed" => Ok(s.speed),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn pick_frame<T: Float>(f: &Frame<T>, field: &str) -> Result<T, Error> {
    let (v, part) = match field.split_once('_') {
        Some(("x", p)) => (f.x, p),
        Some(("y", p)) => (f.y, p),
        Some(("z", p)) => (f.z, p),
        _ => return Err(Error::NoValue { reason: "field" }),
    };
    let [vx, vy, vz] = v;
    match part {
        "x" => Ok(vx),
        "y" => Ok(vy),
        "z" => Ok(vz),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn enc<T: Float>(a: &[T]) -> Result<Encounter<T>, Error> {
    match a {
        &[xm, zm, sxx, sxz, szz, ..] => Ok(Encounter {
            xm,
            zm,
            sxx,
            sxz,
            szz,
        }),
        _ => Err(Error::NoValue {
            reason: "5 arguments",
        }),
    }
}

fn last<T: Float>(a: &[T]) -> Result<T, Error> {
    a.last().copied().ok_or(Error::NoValue {
        reason: "an argument",
    })
}

fn pick_gauss2<T: Float>(p: &Principal2<T>, field: &str) -> Result<T, Error> {
    match field {
        "var_major" => Ok(p.var_major),
        "var_minor" => Ok(p.var_minor),
        "angle" => Ok(p.angle),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn state<T: Float>(rx: T, ry: T, rz: T, vx: T, vy: T, vz: T) -> State<T> {
    State {
        r: [rx, ry, rz],
        v: [vx, vy, vz],
    }
}

fn cov<T: Float>(xx: T, xy: T, xz: T, yy: T, yz: T, zz: T) -> Cov3<T> {
    Cov3 {
        xx,
        xy,
        xz,
        yy,
        yz,
        zz,
    }
}

fn parts<T: Float>(a: &[T]) -> Result<Scene<T>, Error> {
    match a {
        &[
            r1x,
            r1y,
            r1z,
            v1x,
            v1y,
            v1z,
            r2x,
            r2y,
            r2z,
            v2x,
            v2y,
            v2z,
            axx,
            axy,
            axz,
            ayy,
            ayz,
            azz,
            bxx,
            bxy,
            bxz,
            byy,
            byz,
            bzz,
        ] => Ok(Scene {
            s1: state(r1x, r1y, r1z, v1x, v1y, v1z),
            s2: state(r2x, r2y, r2z, v2x, v2y, v2z),
            c1: cov(axx, axy, axz, ayy, ayz, azz),
            c2: cov(bxx, bxy, bxz, byy, byz, bzz),
        }),
        _ => Err(Error::NoValue {
            reason: "24 arguments",
        }),
    }
}

fn pick_encounter<T: Float>(e: &Encounter<T>, field: &str) -> Result<T, Error> {
    match field {
        "xm" => Ok(e.xm),
        "zm" => Ok(e.zm),
        "sxx" => Ok(e.sxx),
        "sxz" => Ok(e.sxz),
        "szz" => Ok(e.szz),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn pick_alfano<T: Float>(p: &PcMax<T>, field: &str) -> Result<T, Error> {
    match field {
        "pc" => Ok(p.pc),
        "k" => Ok(p.k),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

struct Scene<T> {
    s1: State<T>,
    s2: State<T>,
    c1: Cov3<T>,
    c2: Cov3<T>,
}

fn replay<T, F>(name: &'static str, f: F) -> Result<(&'static str, common::Report), String>
where
    T: Float + FromStr,
    F: Fn(&str, &str, &[T]) -> Result<T, Error>,
{
    Ok((name, common::replay::<T, _>(name, f)?))
}

/// Replay in module-declaration order, then function-definition order within each module.
fn reports<T: Float + FromStr>() -> Result<[(&'static str, common::Report); 14], String> {
    Ok([
        replay::<T, _>("pc_max_small_radius", |_, f, a| {
            pc_max_small_radius(enc(a)?, last(a)?).and_then(|p| pick_alfano(&p, f))
        })?,
        replay::<T, _>("closest_approach", |_, f, a| {
            let (s1, s2) = states(a)?;
            closest_approach(s1, s2).and_then(|s| pick_approach(&s, f))
        })?,
        replay::<T, _>("encounter_frame", |_, f, a| {
            let (s1, s2) = states(a)?;
            encounter_frame(s1, s2).and_then(|s| pick_frame(&s, f))
        })?,
        replay::<T, _>("pc_chan", |_, _, a| pc_chan(enc(a)?, last(a)?))?,
        replay::<T, _>("encounter_plane", |_, f, a| {
            let s = parts(a)?;
            encounter_plane(s.s1, s.s2, s.c1, s.c2).and_then(|e| pick_encounter(&e, f))
        })?,
        replay::<T, _>("pc_foster", |_, _, a| pc_foster(enc(a)?, last(a)?))?,
        replay::<T, _>("principal_2d", |_, f, a| match a {
            &[sxx, sxy, syy] => principal_2d(sxx, sxy, syy).and_then(|p| pick_gauss2(&p, f)),
            _ => Err(Error::NoValue { reason: "3" }),
        })?,
        replay::<T, _>("mahalanobis_2d", |_, _, a| mahalanobis_2d(enc(a)?))?,
        replay::<T, _>("pc_small_radius", |_, _, a| {
            pc_small_radius(enc(a)?, last(a)?)
        })?,
        replay::<T, _>("normal_interval", |_, _, a| match a {
            &[lo, hi] => normal_interval(lo, hi),
            _ => Err(Error::NoValue { reason: "2" }),
        })?,
        replay::<T, _>("normal_centred", |_, _, a| match a {
            &[c, h] => normal_centred(c, h),
            _ => Err(Error::NoValue { reason: "2" }),
        })?,
        replay::<T, _>("apsis_gap", |_, _, a| match a {
            &[a1, e1, a2, e2, ..] => apsis_gap(a1, e1, a2, e2),
            _ => Err(Error::NoValue {
                reason: "4 arguments",
            }),
        })?,
        replay::<T, _>("encounter_duration", |_, _, a| match a {
            &[miss, speed, d, ..] => encounter_duration(miss, speed, d),
            _ => Err(Error::NoValue {
                reason: "3 arguments",
            }),
        })?,
        replay::<T, _>("pc_equal_area_square", |_, _, a| {
            pc_equal_area_square(enc(a)?, last(a)?)
        })?,
    ])
}

fn validation_report() -> Result<String, String> {
    // Complete both replays before opening the output: a failed row writes no report.
    let f64_reports = reports::<f64>()?;
    let f32_reports = reports::<f32>()?;
    let mut json = String::from("[\n");
    let mut separator = "";
    for ((name, wide), (_, narrow)) in f64_reports.into_iter().zip(f32_reports) {
        for (kind, report) in [("f64", wide), ("f32", narrow)] {
            write!(json, "{separator}  {{\"name\":\"{name}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}",
                report.rows, report.error_rows, report.x_rows, report.worst)
                .map_err(|e| e.to_string())?;
            separator = ",\n";
        }
    }
    json.push_str("\n]\n");
    Ok(json)
}

fn main() -> Result<(), String> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected an output path")?;
    let json = validation_report()?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::validation_report;

    /// Given all fixture functions, replay yields 28 deterministic entries, f64 before f32.
    #[test]
    fn report_covers_all_functions_and_both_types() {
        let json = validation_report().unwrap();
        let entries: Vec<_> = json
            .lines()
            .filter(|line| line.starts_with("  {"))
            .collect();
        assert_eq!(entries.len(), 28);
        for pair in entries.chunks_exact(2) {
            let [wide, narrow] = pair else {
                panic!("expected two types")
            };
            assert!(wide.contains("\"type\":\"f64\""));
            assert!(narrow.contains("\"type\":\"f32\""));
            assert_eq!(wide.split(',').next(), narrow.split(',').next());
        }
        assert_eq!(json, include_str!("../docs/validation-report.json"));
        assert_eq!(json, validation_report().unwrap());
    }
}
