//! Given a changed signature or result bit of a plain function, when this test runs, then it fails
//! and names the function.
//!
//! The data file `tests/data/plain_api.txt` pins three kinds of line:
//! - `RUST <file> <signature>`: each `pub fn` of `src/` (without `src/simd/`) and each `pub use` of
//!   `src/lib.rs`;
//! - `CAPI <declaration>`: each function of `capi/include/ricemath_conjunction.h`;
//! - `BITS <type> <function> <point> <hex bits of the result, or Err>`.
//!
//! The test reads the sources and the header itself. A new function is allowed. The test never writes
//! the data. To write the data again after a change that the owner approved, run:
//!
//! ```text
//! cargo test -q --test plain_api_unchanged print_data -- --ignored --nocapture | grep '^PIN ' | sed 's/^PIN //' > tests/data/plain_api.txt
//! ```

use ricemath_conjunction::{
    Cov3, Encounter, State, alfano, approach, apsis_gap, closest_approach, encounter_duration,
    encounter_frame, encounter_plane, mahalanobis_2d, normal, pc_chan, pc_equal_area_square,
    pc_foster, pc_max_small_radius, pc_small_radius, principal_2d, screen,
};
use std::collections::BTreeSet;
use std::io::Write;

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Name of the function in a declaration or signature.
fn fn_name(decl: &str) -> String {
    let head = decl.split('(').next().unwrap_or("");
    let head = head.split('<').next().unwrap_or("");
    head.split_whitespace().last().unwrap_or("").to_string()
}

fn rust_lines() -> Vec<String> {
    let mut files = vec!["src/lib.rs".to_string()];
    for entry in std::fs::read_dir(format!("{}/src", env!("CARGO_MANIFEST_DIR"))).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if std::path::Path::new(&name)
            .extension()
            .is_some_and(|x| x == "rs")
            && name != "lib.rs"
        {
            files.push(format!("src/{name}"));
        }
    }
    files.sort();
    let mut out = Vec::new();
    for file in files {
        let text = read(&file);
        let lines: Vec<&str> = text.lines().collect();
        let mut i = 0;
        while let Some(line) = lines.get(i) {
            if line.starts_with("pub fn ") || line.starts_with("pub const fn ") {
                let mut sig = String::new();
                while let Some(l) = lines.get(i) {
                    let cut = l.trim_end().trim_end_matches('{').trim_end();
                    sig.push(' ');
                    sig.push_str(cut);
                    if l.trim_end().ends_with('{') {
                        break;
                    }
                    i += 1;
                }
                out.push(format!("RUST {file} {}", squash(&sig)));
            } else if file == "src/lib.rs" && line.starts_with("pub use ") {
                out.push(format!("RUST {file} {}", squash(line)));
            }
            i += 1;
        }
    }
    out
}

fn capi_lines() -> Vec<String> {
    let text = read("capi/include/ricemath_conjunction.h");
    let mut out = Vec::new();
    let mut open: Option<String> = None;
    for line in text.lines() {
        if let Some(buf) = open.as_mut() {
            buf.push(' ');
            buf.push_str(line);
        } else if !line.starts_with([' ', '\t', '#', '/', '*'])
            && !line.starts_with("typedef")
            && line.contains("rm_conjunction_")
            && line.contains('(')
        {
            open = Some(line.to_string());
        }
        if open.as_ref().is_some_and(|b| b.contains(';')) {
            if let Some(buf) = open.take() {
                out.push(format!("CAPI {}", squash(&buf)));
            }
        }
    }
    out
}

fn hex32(x: f32) -> String {
    format!("{:x}", x.to_bits())
}
fn hex64(x: f64) -> String {
    format!("{:x}", x.to_bits())
}

macro_rules! suite {
    ($name:ident, $t:ty, $tag:expr, $hex:expr) => {
        mod $name {
            use super::{
                Cov3, Encounter, State, alfano, approach, apsis_gap, closest_approach,
                encounter_duration, encounter_frame, encounter_plane, mahalanobis_2d, normal,
                pc_chan, pc_equal_area_square, pc_foster, pc_max_small_radius, pc_small_radius,
                principal_2d, screen,
            };

            type T = $t;
            type Put<'a> = dyn FnMut(&str, usize, Result<Vec<T>, ricemath_conjunction::Error>) + 'a;

            fn states() -> ([State<T>; 3], [State<T>; 3]) {
                let s1 = [
                    State::<T> {
                        r: [7000.0, 100.0, 50.0],
                        v: [0.5, 7.4, 0.3],
                    },
                    State {
                        r: [6900.0, -200.0, 10.0],
                        v: [-0.2, 7.5, 1.0],
                    },
                    State {
                        r: [7200.0, 0.0, 300.0],
                        v: [0.0, 7.3, -0.5],
                    },
                ];
                let s2 = [
                    State::<T> {
                        r: [7000.5, 101.0, 50.5],
                        v: [0.1, -7.4, 0.5],
                    },
                    State {
                        r: [6901.0, -199.0, 11.0],
                        v: [1.0, -7.4, -0.3],
                    },
                    State {
                        r: [7201.0, 2.0, 299.0],
                        v: [-0.3, -7.2, 0.4],
                    },
                ];
                (s1, s2)
            }

            fn covariances() -> [Cov3<T>; 3] {
                [
                    Cov3::<T> {
                        xx: 0.04,
                        xy: 0.001,
                        xz: 0.002,
                        yy: 0.09,
                        yz: 0.003,
                        zz: 0.16,
                    },
                    Cov3 {
                        xx: 0.25,
                        xy: -0.01,
                        xz: 0.0,
                        yy: 0.36,
                        yz: 0.02,
                        zz: 0.49,
                    },
                    Cov3 {
                        xx: 1.0,
                        xy: 0.1,
                        xz: -0.1,
                        yy: 2.0,
                        yz: 0.2,
                        zz: 3.0,
                    },
                ]
            }

            fn encounters() -> [Encounter<T>; 3] {
                [
                    Encounter::<T> {
                        xm: 0.5,
                        zm: 0.2,
                        sxx: 0.04,
                        sxz: 0.005,
                        szz: 0.09,
                    },
                    Encounter {
                        xm: 0.1,
                        zm: 0.0,
                        sxx: 0.01,
                        sxz: 0.0,
                        szz: 0.01,
                    },
                    Encounter {
                        xm: 1.5,
                        zm: -0.7,
                        sxx: 0.5,
                        sxz: -0.1,
                        szz: 0.3,
                    },
                ]
            }

            fn geometry(put: &mut Put<'_>) {
                let (s1, s2) = states();
                let c = covariances();
                for p in 0..3 {
                    let (a, b, cv, cw) = (s1[p], s2[p], c[p], c[(p + 1) % 3]);
                    put(
                        "closest_approach",
                        p,
                        closest_approach(a, b).map(|x| vec![x.t, x.miss, x.speed]),
                    );
                    put(
                        "encounter_frame",
                        p,
                        encounter_frame(a, b).map(|f| [f.x, f.y, f.z].concat()),
                    );
                    put(
                        "rtn_frame",
                        p,
                        approach::rtn_frame(a).map(|f| [f.x, f.y, f.z].concat()),
                    );
                    put(
                        "cov_rtn_to_inertial",
                        p,
                        approach::cov_rtn_to_inertial(a, cv)
                            .map(|x| vec![x.xx, x.xy, x.xz, x.yy, x.yz, x.zz]),
                    );
                    put(
                        "cov_inertial_to_rtn",
                        p,
                        approach::cov_inertial_to_rtn(a, cv)
                            .map(|x| vec![x.xx, x.xy, x.xz, x.yy, x.yz, x.zz]),
                    );
                    put(
                        "encounter_plane",
                        p,
                        encounter_plane(a, b, cv, cw)
                            .map(|x| vec![x.xm, x.zm, x.sxx, x.sxz, x.szz]),
                    );
                    put(
                        "encounter_plane_rtn",
                        p,
                        approach::encounter_plane_rtn(a, b, cv, cw)
                            .map(|x| vec![x.xm, x.zm, x.sxx, x.sxz, x.szz]),
                    );
                    put(
                        "relative_state_rtn",
                        p,
                        approach::relative_state_rtn(a, b).map(|x| [x.r, x.v].concat()),
                    );
                    put(
                        "miss_vector_rtn",
                        p,
                        approach::miss_vector_rtn(a, b).map(|x| x.to_vec()),
                    );
                }
            }

            fn probabilities(put: &mut Put<'_>) {
                let e = encounters();
                let r: [T; 3] = [0.05, 0.02, 0.1];
                for p in 0..3 {
                    let (en, rr) = (e[p], r[p]);
                    put(
                        "principal_2d",
                        p,
                        principal_2d(en.sxx, en.sxz, en.szz)
                            .map(|x| vec![x.var_major, x.var_minor, x.angle]),
                    );
                    put("mahalanobis_2d", p, mahalanobis_2d(en).map(|x| vec![x]));
                    put(
                        "pc_small_radius",
                        p,
                        pc_small_radius(en, rr).map(|x| vec![x]),
                    );
                    put("pc_foster", p, pc_foster(en, rr).map(|x| vec![x]));
                    put("pc_chan", p, pc_chan(en, rr).map(|x| vec![x]));
                    put(
                        "pc_equal_area_square",
                        p,
                        pc_equal_area_square(en, rr).map(|x| vec![x]),
                    );
                    put(
                        "pc_max_small_radius",
                        p,
                        pc_max_small_radius(en, rr).map(|x| vec![x.pc, x.k]),
                    );
                    put(
                        "pc_orientation_bounds",
                        p,
                        alfano::pc_orientation_bounds(en, rr).map(|x| x.to_vec()),
                    );
                    put(
                        "pc_max_major_axis",
                        p,
                        alfano::pc_max_major_axis(en, rr).map(|x| vec![x.pc, x.k]),
                    );
                    put(
                        "pc_max_orientation_scale",
                        p,
                        alfano::pc_max_orientation_scale(en, rr).map(|x| vec![x.pc, x.k]),
                    );
                    put(
                        "pc_small_radius_scaled",
                        p,
                        alfano::pc_small_radius_scaled(en, rr, [1.5, 2.0, 3.0][p]).map(|x| vec![x]),
                    );
                    put(
                        "pc_dilution_scales",
                        p,
                        alfano::pc_dilution_scales(en, rr, [0.5, 0.25, 0.75][p] * 0.001)
                            .map(|x| x.to_vec()),
                    );
                }
            }

            fn scalars(put: &mut Put<'_>) {
                let gaps: [[T; 4]; 3] = [
                    [7000.0, 0.001, 7100.0, 0.002],
                    [1.0, 0.1, 2.0, 0.2],
                    [8000.0, 0.01, 7000.0, 0.0],
                ];
                let durs: [[T; 3]; 3] = [[1.0, 10.0, 5.0], [0.5, 7.5, 2.0], [3.0, 12.0, 10.0]];
                let ivs: [[T; 2]; 3] = [[-1.0, 1.0], [0.5, 2.0], [-3.0, 0.2]];
                let cts: [[T; 2]; 3] = [[0.0, 1.0], [1.0, 0.5], [-2.0, 3.0]];
                let xs: [T; 3] = [0.5, 1.5, 3.0];
                let qs: [T; 3] = [0.1, 0.01, 0.4];
                let ps: [T; 3] = [0.9, 0.025, 0.6];
                let dr: [[T; 3]; 3] = [[10.0, 0.5, 0.2], [8.0, -3.0, 0.5], [20.0, 5.0, -2.0]];
                let dv: [[T; 3]; 3] = [[-5.0, 0.5, 0.1], [-4.0, 1.0, 0.2], [-9.0, -1.0, 0.5]];
                let ax: [[T; 3]; 3] = [[3.0, 3.0, 2.0], [5.0, 4.0, 3.0], [6.0, 6.0, 6.0]];
                for p in 0..3 {
                    let [a1, e1, a2, e2] = gaps[p];
                    put("apsis_gap", p, apsis_gap(a1, e1, a2, e2).map(|x| vec![x]));
                    let [m, sp, d] = durs[p];
                    put(
                        "encounter_duration",
                        p,
                        encounter_duration(m, sp, d).map(|x| vec![x]),
                    );
                    put(
                        "normal_interval",
                        p,
                        normal::normal_interval(ivs[p][0], ivs[p][1]).map(|x| vec![x]),
                    );
                    put(
                        "normal_centred",
                        p,
                        normal::normal_centred(cts[p][0], cts[p][1]).map(|x| vec![x]),
                    );
                    put(
                        "normal_upper_tail",
                        p,
                        normal::normal_upper_tail(xs[p]).map(|x| vec![x]),
                    );
                    put(
                        "normal_upper_quantile",
                        p,
                        normal::normal_upper_quantile(qs[p]).map(|x| vec![x]),
                    );
                    put(
                        "normal_quantile",
                        p,
                        normal::normal_quantile(ps[p]).map(|x| vec![x]),
                    );
                    put(
                        "ellipsoid_entry_exit",
                        p,
                        screen::ellipsoid_entry_exit(dr[p], dv[p], ax[p]).map(|x| x.to_vec()),
                    );
                    put(
                        "ellipsoid_duration",
                        p,
                        screen::ellipsoid_duration(dr[p], dv[p], ax[p]).map(|x| vec![x]),
                    );
                }
            }

            pub(super) fn points() -> Vec<String> {
                let mut out = Vec::new();
                let mut put =
                    |f: &str, p: usize, r: Result<Vec<T>, ricemath_conjunction::Error>| {
                        let v = match r {
                            Ok(v) => v.into_iter().map($hex).collect::<Vec<_>>().join(","),
                            Err(_) => "Err".to_string(),
                        };
                        out.push(format!("BITS {} {f} {p} {v}", $tag));
                    };
                geometry(&mut put);
                probabilities(&mut put);
                scalars(&mut put);
                out
            }
        }
    };
}

suite!(bits_f64, f64, "f64", super::hex64);
suite!(bits_f32, f32, "f32", super::hex32);

fn current() -> Vec<String> {
    let mut all = rust_lines();
    all.extend(capi_lines());
    all.extend(bits_f64::points());
    all.extend(bits_f32::points());
    all
}

#[test]
#[ignore = "writes the data lines to the standard output; see the header"]
fn print_data() {
    let mut out = std::io::stdout().lock();
    for line in current() {
        writeln!(out, "PIN {line}").unwrap();
    }
}

#[test]
fn no_pinned_point_is_an_error_value() {
    for line in bits_f64::points().iter().chain(bits_f32::points().iter()) {
        assert!(
            !line.ends_with(" Err"),
            "a normal point returns an error: {line}"
        );
    }
}

#[test]
fn pinned_signatures_and_results_are_unchanged() {
    let pinned = read("tests/data/plain_api.txt");
    let now: BTreeSet<String> = current().into_iter().collect();
    let mut problems = Vec::new();
    let mut count = 0;
    for line in pinned
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        count += 1;
        if now.contains(line) {
            continue;
        }
        let name = if line.starts_with("BITS ") {
            let mut w = line.split_whitespace();
            let (ty, f, p) = (
                w.nth(1).unwrap_or(""),
                w.next().unwrap_or(""),
                w.next().unwrap_or(""),
            );
            format!("{f} ({ty}, point {p})")
        } else if let Some(rest) = line.strip_prefix("RUST ") {
            fn_name(rest.split_once(' ').map_or(rest, |x| x.1))
        } else {
            fn_name(line.strip_prefix("CAPI ").unwrap_or(line))
        };
        problems.push(format!("{name}: changed or missing: {line}"));
    }
    assert!(
        count > 200,
        "the data file is empty or short: {count} lines"
    );
    assert!(
        problems.is_empty(),
        "plain API changed:\n{}",
        problems.join("\n")
    );
}

// not here: mahalanobis_3d: results are compared with the generated values in tests/distance3.rs
// not here: mahalanobis_3d_combined: results are compared with the generated values in tests/distance3.rs
// not here: mahalanobis_3d_tail: results are compared with the generated values in tests/distance3.rs
// not here: error_kind: gives a whole number code of an error, checked in the C tests
// not here: error_kind_name: gives a text
// not here: note_text: gives a text
// not here: version: gives a text

/// Every ricemath library uses one exact version of libm, so that two of them work together and
/// give the same bits.
#[test]
fn libm_version_is_exact() {
    let manifest = read("Cargo.toml");
    let lines: Vec<&str> = manifest
        .lines()
        .filter(|line| line.trim_start().starts_with("libm"))
        .collect();
    assert!(!lines.is_empty(), "Cargo.toml has no libm line");
    for line in lines {
        assert!(
            line.contains("\"=0.2.16\"") && !line.contains("force-soft-floats"),
            "libm must be \"=0.2.16\": {line}"
        );
    }
}
