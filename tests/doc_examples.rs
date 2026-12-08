//! Executable README and guide examples, with checks that the published blocks match.

#[test]
fn readme_quick_start_block_1() {
    use ricemath_conjunction::{Encounter, pc_foster};
    let encounter = Encounter {
        xm: 3.0_f64,
        zm: 0.0,
        sxx: 4.0,
        sxz: 0.0,
        szz: 1.0,
    };
    let pc = pc_foster(encounter, 0.01);
    assert!(matches!(pc, Ok(value) if value > 0.0 && value < 1.0));
}

// Given the crate-root exports, when reading the README, then every function has an index row.
#[test]
fn readme_indexes_every_root_function() {
    let readme = include_str!("../README.md");
    assert!(readme.contains("## Find a function by its inputs and result"));
    for export in include_str!("../src/lib.rs").split("pub use ").skip(1) {
        let Some((declaration, _)) = export.split_once(';') else {
            continue;
        };
        let Some((_, names)) = declaration.split_once("::") else {
            continue;
        };
        for name in names.trim_matches(['{', '}']).split(',').map(str::trim) {
            if name.starts_with(char::is_lowercase) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
}

// Given the guide pages, when their Rust blocks are read, then each has an exact test body.
#[test]
fn guide_blocks_match_executable_examples() -> Result<(), Box<dyn core::error::Error>> {
    let tests = include_str!("doc_examples.rs");
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let page = path
            .file_stem()
            .and_then(|name| name.to_str())
            .ok_or("invalid page name")?;
        let guide = std::fs::read_to_string(&path)?;
        let mut blocks = 0;
        for (index, tail) in guide.split("```rust\n").skip(1).enumerate() {
            blocks += 1;
            let Some((body, _)) = tail.split_once("```") else {
                return Err(format!("unclosed Rust block in {page}").into());
            };
            let name = format!("fn {}_block_{}()", page.replace('-', "_"), index + 1);
            let Some((_, function)) = tests.split_once(&name) else {
                return Err(format!("missing executable example {name}").into());
            };
            let Some((_, function)) = function.split_once(" {\n") else {
                return Err(format!("missing body for {name}").into());
            };
            let Some((function, _)) = function.split_once("\n}") else {
                return Err(format!("missing end for {name}").into());
            };
            let normalize = |text: &str| text.split_whitespace().collect::<String>();
            assert_eq!(
                normalize(body),
                normalize(function),
                "example drift: {name}"
            );
        }
        assert!(
            blocks > 0 || page == "index",
            "missing Rust example in {page}"
        );
    }
    Ok(())
}

// Given README task groups, when opening the index, then each has a page and a question mapping.
#[test]
fn readme_task_groups_have_indexed_guides() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    let (_, questions) = index
        .split_once("## Which function do I need?")
        .ok_or("missing question map")?;
    let readme = include_str!("../README.md");
    let (_, groups) = readme
        .split_once("## What you can calculate")
        .ok_or("missing task groups")?;
    let (groups, _) = groups
        .split_once("\n## ")
        .ok_or("missing heading after task groups")?;
    for group in groups.lines().filter(|line| line.starts_with("- [")) {
        let (_, tail) = group
            .split_once("](docs/guide/")
            .ok_or("missing task guide link")?;
        let (page, _) = tail.split_once(')').ok_or("unclosed guide link")?;
        assert!(
            root.join("docs/guide").join(page).is_file(),
            "missing {page}"
        );
        let link = format!("]({page})");
        assert!(index.contains(&link), "unindexed {page}");
        assert!(questions.contains(&link), "no question mapping for {page}");
    }
    Ok(())
}

// Given README and all guides, when resolving Markdown links, then every target stays in the repository and exists.
#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        for tail in text.split("](").skip(1) {
            let (target, _) = tail.split_once(')').ok_or("unclosed Markdown link")?;
            let target = target.split('#').next().ok_or("missing link target")?;
            let resolved = page
                .parent()
                .ok_or("missing page directory")?
                .join(target)
                .canonicalize()?;
            assert!(
                resolved.starts_with(&root),
                "link outside repository: {target}"
            );
        }
    }
    Ok(())
}

// Given valid guide inputs, when the public API runs, then the printed result satisfies the assertions.
#[test]
fn closest_approach_and_encounter_plane_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_conjunction::{Cov3, State, closest_approach, encounter_frame, encounter_plane};
    use std::io::Write;
    let s1 = State {
        r: [0.0_f64, 0.0, 0.0],
        v: [0.0, 0.0, 0.0],
    };
    let s2 = State {
        r: [10.0, 3.0, 0.0],
        v: [-2.0, 0.0, 0.0],
    };
    let c = Cov3 {
        xx: 1.0,
        xy: 0.0,
        xz: 0.0,
        yy: 1.0,
        yz: 0.0,
        zz: 1.0,
    };
    let a = closest_approach(s1, s2)?;
    let f = encounter_frame(s1, s2)?;
    let e = encounter_plane(s1, s2, c, c)?;
    writeln!(
        std::io::stdout(),
        "TCA={} s, miss={} m, speed={} m/s",
        a.t,
        a.miss,
        a.speed
    )?;
    writeln!(std::io::stdout(), "frame={f:?}; encounter (m, m²)={e:?}")?;
    assert_eq!((a.t, a.miss, a.speed), (5.0, 3.0, 2.0));
    assert_eq!((e.xm, e.zm, e.sxx, e.sxz, e.szz), (3.0, 0.0, 2.0, 0.0, 2.0));
    Ok(())
}

// Given valid guide inputs, when the public API runs, then the printed result satisfies the assertions.
#[test]
fn collision_probability_foster_chan_square_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_conjunction::{Encounter, pc_chan, pc_equal_area_square, pc_foster};
    use std::io::Write;
    let e = Encounter {
        xm: 3.0_f64,
        zm: 0.0,
        sxx: 4.0,
        sxz: 0.0,
        szz: 1.0,
    };
    let r = 0.01; // Hard-body disk radius in metres.
    let foster = pc_foster(e, r)?;
    let chan = pc_chan(e, r)?;
    let square = pc_equal_area_square(e, r)?;
    writeln!(
        std::io::stdout(),
        "Pc: Foster={foster}, Chan={chan}, square={square}"
    )?;
    for p in [foster, chan, square] {
        assert!((0.0..=1.0).contains(&p));
    }
    Ok(())
}

// Given valid guide inputs, when the public API runs, then the printed result satisfies the assertions.
#[test]
fn covariance_principal_axes_and_mahalanobis_distance_block_1()
-> Result<(), Box<dyn core::error::Error>> {
    use ricemath_conjunction::{Encounter, mahalanobis_2d, principal_2d};
    use std::io::Write;
    let e = Encounter {
        xm: 3.0_f64,
        zm: 0.0,
        sxx: 4.0,
        sxz: 0.0,
        szz: 1.0,
    };
    let axes = principal_2d(e.sxx, e.sxz, e.szz)?;
    let d = mahalanobis_2d(e)?;
    writeln!(
        std::io::stdout(),
        "axes (m², rad)={axes:?}; Mahalanobis distance={d}"
    )?;
    assert!(axes.var_major >= axes.var_minor && axes.var_minor > 0.0);
    assert!(d > 0.0 && d.is_finite());
    Ok(())
}

// Given valid guide inputs, when the public API runs, then the printed result satisfies the assertions.
#[test]
fn normal_interval_probability_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_conjunction::{normal_centred, normal_interval};
    use std::io::Write;
    let bounded = normal_interval(-1.0_f64, 1.0)?;
    let centred = normal_centred(0.0_f64, 1.0)?;
    let upper_half = normal_interval(0.0_f64, f64::INFINITY)?;
    writeln!(
        std::io::stdout(),
        "mass: bounds={bounded}, centred={centred}, upper half={upper_half}"
    )?;
    assert_eq!(bounded.to_bits(), centred.to_bits());
    assert_eq!(upper_half.to_bits(), 0.5_f64.to_bits());
    assert_eq!(normal_centred(0.0_f64, 0.0)?.to_bits(), 0.0_f64.to_bits());
    Ok(())
}

// Given valid guide inputs, when the public API runs, then results and boundary cases satisfy the assertions.
#[test]
fn maximum_small_radius_collision_probability_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_conjunction::{Encounter, Error, pc_max_small_radius, pc_small_radius};
    use std::io::Write;
    let e = Encounter {
        xm: 3.0_f64,
        zm: 0.0,
        sxx: 4.0,
        sxz: 0.0,
        szz: 1.0,
    };
    let r = 0.01; // Hard-body disk radius in metres.
    let supplied = pc_small_radius(e, r)?;
    let maximum = pc_max_small_radius(e, r)?;
    writeln!(
        std::io::stdout(),
        "small-radius Pc={supplied}; maximum={}, scale k={}",
        maximum.pc,
        maximum.k
    )?;
    assert!(maximum.pc >= supplied && maximum.k > 0.0);
    let zero_miss = Encounter {
        xm: 0.0,
        zm: 0.0,
        ..e
    };
    assert!(matches!(
        pc_max_small_radius(zero_miss, r),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}

// Given valid guide inputs, when the public API runs, then results and boundary cases satisfy the assertions.
#[test]
fn orbit_screening_and_encounter_duration_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_conjunction::{apsis_gap, encounter_duration};
    use std::io::Write;
    let gap = apsis_gap(7_000_000.0_f64, 0.0, 7_100_000.0, 0.0)?;
    let duration = encounter_duration(3.0_f64, 2.0, 5.0)?;
    writeln!(
        std::io::stdout(),
        "radial gap={gap} m; time inside sphere={duration} s"
    )?;
    assert!(gap > 0.0);
    assert_eq!(duration.to_bits(), 4.0_f64.to_bits());
    assert_eq!(
        encounter_duration(5.0_f64, 2.0, 5.0)?.to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        encounter_duration(6.0_f64, 2.0, 5.0)?.to_bits(),
        0.0_f64.to_bits()
    );
    Ok(())
}
