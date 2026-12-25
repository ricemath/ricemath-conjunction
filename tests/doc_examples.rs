//! Executable README and guide examples, with checks that the published blocks match.

use core::cell::RefCell;
use core::fmt::Write as _;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Appends one printed line to the output of the running README example.
fn emit(args: core::fmt::Arguments<'_>) {
    OUT.with(|out| {
        let mut out = out.borrow_mut();
        // Writing to a `String` cannot fail.
        let _ = out.write_fmt(args);
        out.push('\n');
    });
}

/// In the README example modules, `println!` collects the output so that a test can compare it.
macro_rules! println {
    ($($arg:tt)*) => {
        crate::emit(format_args!($($arg)*))
    };
}

/// Returns the Rust programs (blocks with `fn main`) of README.md, each with the text block that follows it.
fn readme_examples() -> Vec<(String, String)> {
    let readme = include_str!("../README.md");
    let mut found = Vec::new();
    for tail in readme.split("```rust\n").skip(1) {
        let (code, rest) = tail.split_once("```").unwrap_or((tail, ""));
        if !code.contains("fn main") {
            continue;
        }
        let output = rest
            .trim_start()
            .strip_prefix("```text\n")
            .and_then(|text| text.split_once("```"))
            .map_or("", |(text, _)| text);
        found.push((code.to_string(), output.to_string()));
    }
    found
}

/// Returns the program text of the example module with this number.
fn example_source(number: usize) -> String {
    let source = include_str!("doc_examples.rs");
    let start = format!("mod readme_example_{number:02} {{");
    let (_, tail) = source.split_once(&start).unwrap_or_default();
    let (_, tail) = tail.split_once("// BEGIN").unwrap_or_default();
    let (program, _) = tail.split_once("// END").unwrap_or_default();
    program.to_string()
}

// Given each Rust block of README.md, when the tests run, then the block equals a tested program and its printed result equals the text block after it.
#[test]
fn readme_examples_run_and_print_the_shown_result() -> Result<(), ricemath_conjunction::Error> {
    let runs: [fn() -> Result<(), ricemath_conjunction::Error>; 21] = [
        readme_example_01::run,
        || {
            readme_example_02::run();
            Ok(())
        },
        readme_example_03::run,
        readme_example_04::run,
        readme_example_05::run,
        readme_example_06::run,
        readme_example_07::run,
        readme_example_08::run,
        readme_example_09::run,
        readme_example_10::run,
        readme_example_11::run,
        readme_example_12::run,
        readme_example_13::run,
        readme_example_14::run,
        readme_example_15::run,
        readme_example_16::run,
        readme_example_17::run,
        readme_example_18::run,
        || {
            readme_example_19::run();
            Ok(())
        },
        readme_example_20::run,
        readme_example_21::run,
    ];
    let blocks = readme_examples();
    assert_eq!(blocks.len(), 21, "README example count");
    let normalize = |text: &str| text.split_whitespace().collect::<String>();
    for (index, ((code, shown), run)) in blocks.iter().zip(runs).enumerate() {
        let number = index + 1;
        assert_eq!(
            normalize(code),
            normalize(&example_source(number)),
            "README example {number} differs from its tested copy"
        );
        OUT.with(|out| out.borrow_mut().clear());
        run()?;
        let printed = OUT.with(|out| out.borrow().clone());
        assert_eq!(
            printed.trim_end(),
            shown.trim_end(),
            "output of example {number}"
        );
    }
    Ok(())
}

// Given the crate-root exports, when reading the README, then every function has its own section and an index link.
#[test]
fn readme_has_a_section_for_every_root_function() {
    let readme = include_str!("../README.md");
    for export in include_str!("../src/lib.rs").split("pub use ").skip(1) {
        let Some((declaration, _)) = export.split_once(';') else {
            continue;
        };
        let Some((_, names)) = declaration.split_once("::") else {
            continue;
        };
        for name in names.trim_matches(['{', '}']).split(',').map(str::trim) {
            if name.starts_with(char::is_lowercase) {
                let section = format!("\n### `{name}`\n");
                assert!(readme.contains(&section), "no section {name}");
                let link = format!("(#{name})");
                assert!(readme.contains(&link), "no index link {name}");
            }
        }
    }
}

// Given each function section, when it is read, then it has the seven parts in order.
#[test]
fn readme_function_sections_have_all_parts() {
    let readme = include_str!("../README.md");
    let (_, functions) = readme.split_once("\n## Functions\n").unwrap_or_default();
    let (functions, _) = functions.split_once("\n## Errors\n").unwrap_or_default();
    let parts = [
        "**In plain words:**",
        "**Call:**",
        "**Inputs:**",
        "**Result:**",
        "**Errors:**",
        "**Example:**",
        "**Method:**",
    ];
    let mut count = 0;
    for section in functions.split("\n### `").skip(1) {
        count += 1;
        let mut from = 0;
        for part in parts {
            let Some(at) = section[from..].find(part) else {
                panic!(
                    "missing {part} in the section of {}",
                    section.lines().next().unwrap_or_default()
                );
            };
            from += at;
        }
    }
    assert_eq!(count, 21, "function section count");
}

// Given the README, when its links are read, then each one is absolute in the repository or a `#` link to a heading of the page.
#[test]
fn readme_links_are_absolute_or_anchors() {
    let readme = include_str!("../README.md");
    let base = "https://github.com/ricemath/ricemath-conjunction/blob/main/";
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for tail in readme.split("](").skip(1) {
        let target = tail.split(')').next().unwrap_or_default();
        if let Some(path) = target.strip_prefix(base) {
            let path = path.split('#').next().unwrap_or_default();
            assert!(root.join(path).exists(), "link target missing: {target}");
        } else if !target.starts_with("https://") {
            assert!(target.starts_with('#'), "relative link: {target}");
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
            if target.starts_with("https://") {
                continue;
            }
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

mod readme_example_01 {
    // BEGIN
    use ricemath_conjunction::{Encounter, Error, pc_foster};

    fn main() -> Result<(), Error> {
        let encounter = Encounter {
            xm: 150.0_f64,
            zm: 80.0,
            sxx: 10_000.0,
            sxz: 2_000.0,
            szz: 6_000.0,
        };
        let pc = pc_foster(encounter, 10.0)?;
        println!("Pc = {pc:.4e}");
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_02 {
    // BEGIN
    use ricemath_conjunction::{Encounter, pc_foster};

    fn main() {
        let encounter = Encounter {
            xm: 150.0_f64,
            zm: 80.0,
            sxx: 10_000.0,
            sxz: 2_000.0,
            szz: 6_000.0,
        };
        match pc_foster(encounter, -1.0) {
            Ok(pc) => println!("Pc = {pc:.4e}"),
            Err(error) => println!("error: {error}"),
        }
    }
    // END

    pub(crate) fn run() {
        main();
    }
}

mod readme_example_03 {
    // BEGIN
    use ricemath_conjunction::{Error, State, closest_approach};

    fn main() -> Result<(), Error> {
        let s1 = State {
            r: [7_000_000.0_f64, 0.0, 0.0],
            v: [0.0, 7_500.0, 0.0],
        };
        let s2 = State {
            r: [7_000_200.0, 3_000.0, 100.0],
            v: [0.0, -7_500.0, 0.0],
        };
        let a = closest_approach(s1, s2)?;
        println!(
            "t = {:.3} s, miss = {:.3} m, speed = {:.1} m/s",
            a.t, a.miss, a.speed
        );
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_04 {
    // BEGIN
    use ricemath_conjunction::{Error, State, encounter_frame};

    fn main() -> Result<(), Error> {
        let s1 = State {
            r: [7_000_000.0_f64, 0.0, 0.0],
            v: [0.0, 7_500.0, 0.0],
        };
        let s2 = State {
            r: [7_000_200.0, 3_000.0, 100.0],
            v: [0.0, -7_500.0, 0.0],
        };
        let f = encounter_frame(s1, s2)?;
        println!("x = {:.4?}", f.x);
        println!("y = {:.4?}", f.y);
        println!("z = {:.4?}", f.z);
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_05 {
    // BEGIN
    use ricemath_conjunction::{Cov3, Error, State, encounter_plane};

    fn main() -> Result<(), Error> {
        let s1 = State {
            r: [7_000_000.0_f64, 0.0, 0.0],
            v: [0.0, 7_500.0, 0.0],
        };
        let s2 = State {
            r: [7_000_200.0, 3_000.0, 100.0],
            v: [0.0, -7_500.0, 0.0],
        };
        let c1 = Cov3 {
            xx: 2_500.0,
            xy: 0.0,
            xz: 0.0,
            yy: 40_000.0,
            yz: 0.0,
            zz: 2_500.0,
        };
        let c2 = c1;
        let e = encounter_plane(s1, s2, c1, c2)?;
        println!("miss point: xm = {:.3} m, zm = {:.3} m", e.xm, e.zm);
        println!(
            "covariance: sxx = {:.1}, sxz = {:.1}, szz = {:.1} m^2",
            e.sxx, e.sxz, e.szz
        );
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_06 {
    // BEGIN
    use ricemath_conjunction::{Error, principal_2d};

    fn main() -> Result<(), Error> {
        let p = principal_2d(10_000.0_f64, 2_000.0, 6_000.0)?;
        println!(
            "major = {:.1}, minor = {:.1}, angle = {:.4} rad",
            p.var_major, p.var_minor, p.angle
        );
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_07 {
    // BEGIN
    use ricemath_conjunction::{Encounter, Error, mahalanobis_2d};

    fn main() -> Result<(), Error> {
        let encounter = Encounter {
            xm: 150.0_f64,
            zm: 80.0,
            sxx: 10_000.0,
            sxz: 2_000.0,
            szz: 6_000.0,
        };
        let d = mahalanobis_2d(encounter)?;
        println!("distance = {d:.4} standard deviations");
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_08 {
    // BEGIN
    use ricemath_conjunction::{Encounter, Error, pc_small_radius};

    fn main() -> Result<(), Error> {
        let encounter = Encounter {
            xm: 150.0_f64,
            zm: 80.0,
            sxx: 10_000.0,
            sxz: 2_000.0,
            szz: 6_000.0,
        };
        let pc = pc_small_radius(encounter, 10.0)?;
        println!("Pc = {pc:.4e}");
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_09 {
    // BEGIN
    use ricemath_conjunction::{Encounter, Error, pc_foster};

    fn main() -> Result<(), Error> {
        let encounter = Encounter {
            xm: 150.0_f64,
            zm: 80.0,
            sxx: 10_000.0,
            sxz: 2_000.0,
            szz: 6_000.0,
        };
        let pc = pc_foster(encounter, 10.0)?;
        println!("Pc = {pc:.4e}");
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_10 {
    // BEGIN
    use ricemath_conjunction::{Encounter, Error, pc_chan};

    fn main() -> Result<(), Error> {
        let encounter = Encounter {
            xm: 150.0_f64,
            zm: 80.0,
            sxx: 10_000.0,
            sxz: 2_000.0,
            szz: 6_000.0,
        };
        let pc = pc_chan(encounter, 10.0)?;
        println!("Pc = {pc:.4e}");
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_11 {
    // BEGIN
    use ricemath_conjunction::{Encounter, Error, pc_equal_area_square};

    fn main() -> Result<(), Error> {
        let encounter = Encounter {
            xm: 150.0_f64,
            zm: 80.0,
            sxx: 10_000.0,
            sxz: 2_000.0,
            szz: 6_000.0,
        };
        let pc = pc_equal_area_square(encounter, 10.0)?;
        println!("Pc = {pc:.4e}");
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_12 {
    // BEGIN
    use ricemath_conjunction::{Encounter, Error, pc_max_small_radius};

    fn main() -> Result<(), Error> {
        let encounter = Encounter {
            xm: 150.0_f64,
            zm: 80.0,
            sxx: 10_000.0,
            sxz: 2_000.0,
            szz: 6_000.0,
        };
        let m = pc_max_small_radius(encounter, 10.0)?;
        println!("largest Pc = {:.4e} at k = {:.4}", m.pc, m.k);
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_13 {
    // BEGIN
    use ricemath_conjunction::{Error, normal_interval};

    fn main() -> Result<(), Error> {
        let p = normal_interval(-1.0_f64, 1.0)?;
        println!("P(-1 <= Z <= 1) = {p:.6}");
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_14 {
    // BEGIN
    use ricemath_conjunction::{Error, normal_centred};

    fn main() -> Result<(), Error> {
        let p = normal_centred(0.5_f64, 1.5)?;
        println!("P(-1 <= Z <= 2) = {p:.6}");
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_15 {
    // BEGIN
    use ricemath_conjunction::{Error, apsis_gap};

    fn main() -> Result<(), Error> {
        let gap = apsis_gap(7_000_000.0_f64, 0.001, 7_400_000.0, 0.01)?;
        println!("gap = {gap:.1} m");
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_16 {
    // BEGIN
    use ricemath_conjunction::{Error, encounter_duration};

    fn main() -> Result<(), Error> {
        let t = encounter_duration(200.0_f64, 14_000.0, 1_000.0)?;
        println!("time inside the sphere = {t:.4} s");
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_21 {
    // BEGIN
    use ricemath_conjunction::{Error, normal_interval};

    fn main() -> Result<(), Error> {
        let p = normal_interval(-1.0_f32, 1.0)?;
        println!("P(-1 <= Z <= 1) = {p:.6}");
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

// Given plain and measured inputs, when pc_foster and pc_foster_u run, then the values have the same bits.
#[test]
fn numbers_with_an_uncertainty_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_conjunction::foster::pc_foster_u;
    use ricemath_conjunction::{Encounter, Measured, pc_foster};
    use std::io::Write;
    let e = Encounter {
        xm: 3.0_f64,
        zm: 0.0,
        sxx: 4.0,
        sxz: 0.0,
        szz: 1.0,
    };
    let plain = pc_foster(e, 0.5)?;
    let m = |value: f64, std_dev: f64| Measured::new(value, std_dev);
    let measured = pc_foster_u(
        m(3.0, 0.1)?,
        m(0.0, 0.1)?,
        m(4.0, 0.2)?,
        m(0.0, 0.0)?,
        m(1.0, 0.05)?,
        m(0.5, 0.01)?,
    )?;
    writeln!(std::io::stdout(), "plain: {plain:.6e}")?;
    let line = format!(
        "measured: {:.6e} +/- {:.3e}",
        measured.value, measured.std_dev
    );
    writeln!(std::io::stdout(), "{line}")?;
    assert_eq!(line, "measured: 1.986792e-2 +/- 1.824e-3");
    assert_eq!(plain.to_bits(), measured.value.to_bits());
    assert!(measured.std_dev > 0.0);
    Ok(())
}

// Given a radius within two standard deviations of zero, when pc_foster_u runs, then a warning is given.
#[test]
fn numbers_with_an_uncertainty_block_2() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_conjunction::{Measured, foster::pc_foster_u};
    use std::io::Write;
    let m = |value: f64, std_dev: f64| Measured::new(value, std_dev);
    let near = pc_foster_u(
        m(3.0, 0.1)?,
        m(0.0, 0.1)?,
        m(4.0, 0.2)?,
        m(0.0, 0.0)?,
        m(1.0, 0.05)?,
        m(0.5, 0.3)?,
    )?;
    writeln!(std::io::stdout(), "{near}")?;
    assert_eq!(
        near.to_string(),
        "0.019867922605577473 +/- 0.023407570181102323 (warning: near_limit: r)"
    );
    Ok(())
}

mod readme_example_17 {
    // BEGIN
    use ricemath_conjunction::{Cov3, Error, mahalanobis_3d};

    fn main() -> Result<(), Error> {
        let c = Cov3 {
            xx: 1.0_f64,
            xy: 0.0,
            xz: 0.0,
            yy: 1.0,
            yz: 0.0,
            zz: 1.0,
        };
        let d = mahalanobis_3d([0.0, 0.0, 0.0], [3.0, 4.0, 0.0], c, c)?;
        println!("distance = {d:.4} standard deviations");
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_18 {
    // BEGIN
    use ricemath_conjunction::{Cov3, Error, mahalanobis_3d_combined};

    fn main() -> Result<(), Error> {
        let c = Cov3 {
            xx: 4.0_f64,
            xy: 0.0,
            xz: 0.0,
            yy: 1.0,
            yz: 0.0,
            zz: 1.0,
        };
        let d = mahalanobis_3d_combined([2.0, 0.0, 0.0], c)?;
        println!("distance = {d:.4} standard deviations");
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}

mod readme_example_19 {
    // BEGIN
    use ricemath_conjunction::{Cov3, mahalanobis_3d_batch};

    fn main() {
        let c = Cov3 {
            xx: 1.0_f64,
            xy: 0.0,
            xz: 0.0,
            yy: 1.0,
            yz: 0.0,
            zz: 1.0,
        };
        let mut out = [Ok(0.0)];
        mahalanobis_3d_batch(&[[0.0; 3]], &[[3.0, 4.0, 0.0]], &[c], &[c], &mut out).unwrap();
        println!("distance = {:.4}", out[0].unwrap());
    }
    // END

    pub(crate) fn run() -> () {
        main()
    }
}

mod readme_example_20 {
    // BEGIN
    use ricemath_conjunction::{Error, mahalanobis_3d_tail};

    fn main() -> Result<(), Error> {
        let p = mahalanobis_3d_tail(2.0_f64)?;
        println!("tail = {p:.6}");
        Ok(())
    }
    // END

    pub(crate) fn run() -> Result<(), Error> {
        main()
    }
}
