//! Bitwise C replay, argument positions, error details, and concurrent determinism.
#[cfg(test)]
mod tests {
    use ricemath_conjunction as corelib;
    use ricemath_conjunction_capi::{self as c, RmConjunctionErrorDetail};

    /// Given a C string byte above 127, when it is read as `u8`, then the value is that byte.
    /// `c_char` is unsigned on some targets, so a comparison through `i8` is not valid.
    #[test]
    fn c_string_characters_compare_as_unsigned_bytes() {
        let byte = 0xe9_u8;
        let character = core::ffi::c_char::from_ne_bytes([byte]);
        let found = u8::from_ne_bytes(character.to_ne_bytes());
        assert_eq!(found, byte);
    }

    /// Given the C utility, when reading its version, then it equals the core version.
    #[test]
    fn version_matches_core() {
        // SAFETY: the version utility returns a static NUL-terminated string.
        let version = unsafe { core::ffi::CStr::from_ptr(c::rm_conjunction_version()) };
        assert_eq!(version.to_str().unwrap(), corelib::VERSION);
    }

    fn detail(dirty: bool) -> RmConjunctionErrorDetail {
        let n = u8::from(dirty);
        RmConjunctionErrorDetail {
            code: i32::from(n),
            set: u32::from(n),
            expected: u64::from(n),
            found: u64::from(n),
            index: u64::from(n),
            expected_value: f64::from(n),
            found_value: f64::from(n),
            field: [core::ffi::c_char::from_ne_bytes([n]); 32],
            reason: [core::ffi::c_char::from_ne_bytes([n]); 128],
        }
    }

    #[derive(Debug, PartialEq)]
    struct Observation {
        code: i32,
        bits: Vec<u64>,
        detail: RmConjunctionErrorDetail,
        detail_bits: [u64; 2],
    }
    impl Observation {
        fn new(code: i32, bits: Vec<u64>, detail: RmConjunctionErrorDetail) -> Self {
            Self {
                code,
                bits,
                detail,
                detail_bits: [
                    detail.expected_value.to_bits(),
                    detail.found_value.to_bits(),
                ],
            }
        }
    }
    struct Info {
        positions: &'static [i32],
        errors: &'static [(&'static str, i32)],
    }
    fn error_code(e: &corelib::Error, info: &Info, args: &[impl corelib::Float]) -> i32 {
        match e {
            corelib::Error::InvalidInput { name, .. } => {
                let position = info
                    .errors
                    .iter()
                    .find(|(n, _)| n == name)
                    .unwrap_or_else(|| panic!("unknown core error name {name}"))
                    .1;
                let position = if position < 0 {
                    if args[12..18].iter().all(|v| v.is_finite())
                        && [args[12], args[15], args[17]]
                            .iter()
                            .all(|v| v.to_f64() >= 0.0)
                    {
                        3
                    } else {
                        2
                    }
                } else {
                    position
                };
                1 + 256 * (position + 1)
            }
            corelib::Error::NoValue { .. } => 2,
            corelib::Error::NoConvergence { .. } => 3,
            other => panic!("unknown core error {other:?}"),
        }
    }
    macro_rules! kind {
        (Value) => { T };
        ($kind:ident) => { c::$kind<T> };
    }
    macro_rules! argument {
        ($arg:ident, Value, $null:ident) => {
            $arg
        };
        ($arg:ident, $kind:ident, $null:ident) => {
            if $null == stringify!($arg) {
                core::ptr::null()
            } else {
                &raw const $arg
            }
        };
    }
    macro_rules! is_pointer {
        (Value) => {
            false
        };
        ($kind:ident) => {
            true
        };
    }
    macro_rules! select {
        (wide, $wide:ident, $narrow:ident) => {
            c::$wide
        };
        (narrow, $wide:ident, $narrow:ident) => {
            c::$narrow
        };
    }
    macro_rules! layout {
        ($kind:ident, $a:ident => {$($field:ident: $value:expr),+}, $s:ident => $flat:expr) => {
            impl Pack for c::$kind<T> {
                fn pack($a: &[T]) -> Self { Self { $($field: $value),+ } }
                fn numbers(self) -> Vec<T> { let $s = self; $flat }
            }
        };
    }
    // Keep the expected path independent of the boundary's conversion implementations.
    macro_rules! mirror {
        ($c:ident, $rust:ident, $($field:ident),+) => {
            impl Mirror for c::$c<T> {
                type Core = corelib::$rust<T>;
                fn core(self) -> Self::Core { corelib::$rust { $($field: self.$field),+ } }
                fn from_core(value: Self::Core) -> Self { Self { $($field: value.$field),+ } }
            }
        };
    }
    macro_rules! precision {
        ($module:ident, $t:ident, $which:ident, $files:expr, $minimum:expr, $rtn:expr;
         $($path:ident::$function:ident, $wide:ident, $narrow:ident, $result:ident,
           [$($arg:ident: $kind:ident @ $start:literal),+],
           [$($position:literal),+], [$($error:literal: $ep:literal),+];)+) => {
            mod $module {
                use super::*;
                type T = $t;
                trait Mirror: Sized {
                    type Core;
                    fn core(self) -> Self::Core;
                    fn from_core(value: Self::Core) -> Self;
                }
                impl Mirror for T {
                    type Core = T;
                    fn core(self) -> T { self }
                    fn from_core(value: T) -> Self { value }
                }
                mirror!(RmConjunctionState, State, r, v);
                mirror!(RmConjunctionCov3, Cov3, xx, xy, xz, yy, yz, zz);
                mirror!(RmConjunctionEncounter, Encounter, xm, zm, sxx, sxz, szz);
                mirror!(RmConjunctionApproach, Approach, t, miss, speed);
                mirror!(RmConjunctionFrame, Frame, x, y, z);
                mirror!(RmConjunctionPrincipal2, Principal2, var_major, var_minor, angle);
                mirror!(RmConjunctionPcMax, PcMax, pc, k);
                impl Mirror for c::RmConjunctionPair<T> {
                    type Core = [T; 2];
                    fn core(self) -> Self::Core { [self.lo, self.hi] }
                    fn from_core([lo, hi]: Self::Core) -> Self { Self { lo, hi } }
                }
                impl Mirror for c::RmConjunctionVec3<T> {
                    type Core = [T; 3];
                    fn core(self) -> Self::Core { [self.x, self.y, self.z] }
                    fn from_core([x, y, z]: Self::Core) -> Self { Self { x, y, z } }
                }
                trait Pack: Sized {
                    fn pack(a: &[T]) -> Self;
                    fn numbers(self) -> Vec<T>;
                    fn marker() -> Self { let marker: T = -123.0; Self::pack(&[marker; 9]) }
                    fn bits(self) -> Vec<u64> {
                        self.numbers().into_iter().map(|v| u64::from(v.to_bits())).collect()
                    }
                }
                impl Pack for T {
                    fn pack(a: &[T]) -> Self { a[0] }
                    fn numbers(self) -> Vec<T> { vec![self] }
                }
                layout!(RmConjunctionState, a => {r: [a[0], a[1], a[2]], v: [a[3], a[4], a[5]]}, s => [s.r, s.v].concat());
                layout!(RmConjunctionCov3, a => {xx: a[0], xy: a[1], xz: a[2], yy: a[3], yz: a[4], zz: a[5]}, s => vec![s.xx, s.xy, s.xz, s.yy, s.yz, s.zz]);
                layout!(RmConjunctionEncounter, a => {xm: a[0], zm: a[1], sxx: a[2], sxz: a[3], szz: a[4]}, s => vec![s.xm, s.zm, s.sxx, s.sxz, s.szz]);
                layout!(RmConjunctionApproach, a => {t: a[0], miss: a[1], speed: a[2]}, s => vec![s.t, s.miss, s.speed]);
                layout!(RmConjunctionFrame, a => {x: [a[0], a[1], a[2]], y: [a[3], a[4], a[5]], z: [a[6], a[7], a[8]]}, s => [s.x, s.y, s.z].concat());
                layout!(RmConjunctionPrincipal2, a => {var_major: a[0], var_minor: a[1], angle: a[2]}, s => vec![s.var_major, s.var_minor, s.angle]);
                layout!(RmConjunctionPcMax, a => {pc: a[0], k: a[1]}, s => vec![s.pc, s.k]);

                layout!(RmConjunctionPair, a => {lo: a[0], hi: a[1]}, s => vec![s.lo, s.hi]);
                layout!(RmConjunctionVec3, a => {x: a[0], y: a[1], z: a[2]}, s => vec![s.x, s.y, s.z]);

                fn info(name: &str) -> Option<Info> {
                    match name {
                        $(stringify!($function) => Some(Info {
                            positions: &[$($position),+], errors: &[$(($error, $ep)),+],
                        }),)+
                        _ => None,
                    }
                }
                #[derive(Clone, Debug)]
                struct Row {
                    name: &'static str,
                    args: Vec<T>,
                    error: bool,
                }
                fn rows() -> Vec<Row> {
                    let mut rows = Vec::new();
                    for data in $files {
                        let mut lines = data.lines().filter(|s| !s.starts_with('#'));
                        // Ellipsoid data packs cases and result fields on each function line.
                        if !data.lines().any(|line| line.starts_with("function\t")) {
                            for line in lines {
                                let (name, cases) = line.split_once('\t').unwrap();
                                for case in cases.split('\t') {
                                    let (args, result) = case.split_once('|').unwrap();
                                    rows.push(Row { name, args: args.split_whitespace()
                                        .map(|v| v.parse::<T>().unwrap()).collect(),
                                        error: !result.starts_with("- ") });
                                }
                            }
                            continue;
                        }
                        let header: Vec<_> = lines.next().unwrap().split('\t').collect();
                        let column = |name| header.iter().position(|s| *s == name).unwrap();
                        let (name, args, error) = (column("function"), column("args"), column("error"));
                        for line in lines {
                            let cols: Vec<_> = line.split('\t').collect();
                            if let Some(info) = info(cols[name]) {
                                let args: Vec<T> = cols[args].split(' ').map(|n| n.parse::<T>().unwrap()).collect();
                                assert_eq!(args.len(), info.positions.len(), "{}", cols[name]);
                                rows.push(Row { name: cols[name], args, error: cols[error] != "-" });
                            }
                        }
                    }
                    rows
                }
                fn core_call(row: &Row) -> Observation {
                    let a = &row.args;
                    match row.name {
                        $(stringify!($function) => {
                            $(let $arg = <kind!($kind)>::pack(&a[$start..]);)+
                            let result = corelib::$path::$function::<T>($($arg.core()),+);
                            match result {
                                Ok(value) => {
                                    let value = <kind!($result)>::from_core(value);
                                    Observation::new(0, value.bits(), detail(false))
                                }
                                Err(e) => {
                                    let code = error_code(&e, &info(row.name).unwrap(), a);
                                    let mut detail = c::fault_of(&e, &[$(stringify!($arg),)+ "out"]).detail();
                                    detail.code = code;
                                    Observation::new(code, <kind!($result)>::marker().bits(), detail)
                                },
                            }
                        },)+
                        _ => panic!("unknown row {}", row.name),
                    }
                }
                fn c_call(row: &Row, null_detail: bool) -> Observation {
                    c_call_with_null(row, null_detail, "")
                }
                fn c_call_with_null(row: &Row, null_detail: bool, null: &str) -> Observation {
                    let a = &row.args;
                    let mut detail = detail(true);
                    let pointer = if null_detail { core::ptr::null_mut() } else { &raw mut detail };
                    match row.name {
                        $(stringify!($function) => {
                            $(let $arg = <kind!($kind)>::pack(&a[$start..]);)+
                            let mut out = <kind!($result)>::marker();
                            // SAFETY: typed local inputs, output and detail are live, aligned and disjoint.
                            let code = unsafe { select!($which, $wide, $narrow)(
                                $(argument!($arg, $kind, null),)+
                                if null == "out" { core::ptr::null_mut() } else { &raw mut out }, pointer) };
                            Observation::new(code, out.bits(), detail)
                        },)+
                        _ => panic!("unknown row {}", row.name),
                    }
                }
                fn threads(rows: &[Row]) {
                    let stored: Vec<_> = rows.iter().map(|r| c_call(r, false)).collect();
                    std::thread::scope(|scope| {
                        for start in 0..4 {
                            let stored = &stored;
                            scope.spawn(move || {
                                for offset in 0..rows.len() * 3 {
                                    let i = (offset + start * rows.len() / 4) % rows.len();
                                    assert_eq!(c_call(&rows[i], false), stored[i], "{:?}", rows[i]);
                                }
                            });
                        }
                    });
                }
                #[test]
                fn replay() {
                    let rows = rows();
                    let mut errors = 0;
                    let mut failures = Vec::new();
                    for row in &rows {
                        let expected = core_call(row);
                        let actual = c_call(row, false);
                        errors += usize::from(expected.code != 0);
                        let mut matches = expected == actual && (expected.code != 0) == row.error;
                        if expected.code != 0 {
                            let without_detail = c_call(row, true);
                            matches &= without_detail.code == expected.code && without_detail.bits == expected.bits;
                        }
                        if !matches && failures.len() < 20 {
                            failures.push(format!("{row:?}: expected {expected:?}, got {actual:?}"));
                        }
                    }
                    println!("{}: {} rows, {errors} error rows", stringify!($t), rows.len());
                    assert!(failures.is_empty(), "{}", failures.join("\n"));
                    let (minimum_rows, minimum_errors) = $minimum;
                    assert!(rows.len() >= minimum_rows && errors >= minimum_errors);
                    assert_eq!(errors, rows.iter().filter(|r| r.error).count());
                    $(assert!(rows.iter().any(|r| r.name == stringify!($function)));)+
                    for (name, minimum) in ["rtn_frame", "cov_rtn_to_inertial", "cov_inertial_to_rtn"].into_iter().zip($rtn) {
                        let count = rows.iter().filter(|r| r.name == name).count();
                        println!("{} {name}: {count} rows", stringify!($t));
                        assert!(count >= minimum);
                    }
                    threads(&rows);
                }
                // Null checks precede input reads; output and caller-owned details stay isolated.
                #[test]
                fn null_pointer_matrix() {
                    let rows = rows();
                    $(
                        let row = rows.iter().find(|r| r.name == stringify!($function)
                            && core_call(r).code == 0).unwrap();
                        let names = [$((stringify!($arg), is_pointer!($kind)),)+ ("out", true)];
                        for (position, (name, pointer)) in names.iter().enumerate() {
                            if !pointer { continue; }
                            let mut invalid = row.clone();
                            invalid.args.fill(T::NAN);
                            let actual = c_call_with_null(&invalid, false, name);
                            let expected = 4 + 256 * (i32::try_from(position).unwrap() + 1);
                            assert_eq!(actual.code, expected, "{} {name}", row.name);
                            assert_eq!(actual.bits, <kind!($result)>::marker().bits());
                            assert_eq!(actual.detail.code, expected);
                            assert_eq!(actual.detail.set, 0);
                            // SAFETY: detail strings are initialized and NUL-terminated.
                            let field = unsafe { core::ffi::CStr::from_ptr(actual.detail.field.as_ptr()) };
                            assert_eq!(field.to_str().unwrap(), *name);
                            let without = c_call_with_null(&invalid, true, name);
                            assert_eq!(without.code, expected);
                            assert_eq!(without.bits, actual.bits);
                        }
                    )+
                }
                // D5.5 requires the full original surface, including all thirteen extensions.
                #[test]
                fn original_function_inventory() {
                    let names = [$(stringify!($function)),+];
                    assert_eq!(names.len(), 30, "C replay must cover every D1 function");
                }
                #[test]
                fn nan_gives_the_position() {
                    let rows = rows();
                    let mut calls = 0;
                    let mut failures = Vec::new();
                    for name in [$(stringify!($function)),+] {
                        let row = rows.iter().find(|r| r.name == name && core_call(r).code == 0).unwrap();
                        for (i, position) in info(name).unwrap().positions.iter().enumerate() {
                            let mut bad = row.clone();
                            bad.args[i] = T::NAN;
                            // An adjacent second fault must not replace the first argument.
                            if let Some(next) = bad.args.get_mut(i + 1) { *next = T::NAN; }
                            let observed = c_call(&bad, false);
                            let code = observed.code;
                            assert_eq!(observed.bits, core_call(&bad).bits);
                            assert_eq!(observed.detail.code, code);
                            let expected = 1 + 256 * (position + 1);
                            if code != expected && failures.len() < 20 {
                                failures.push(format!("{bad:?}: number {i}: expected {expected}, got {code}"));
                            }
                            calls += 1;
                        }
                    }
                    assert_eq!(calls, 228);
                    assert!(failures.is_empty(), "{}", failures.join("\n"));
                }
            }
        };
    }
    macro_rules! suites {
        ($($rows:tt)*) => {
            precision!(wide, f64, wide,
                [include_str!("../../tests/fixtures/values.tsv"), include_str!("../../tests/data/rtn.tsv"), include_str!("../../tests/data/encounter_rtn.tsv"), include_str!("../../tests/data/pc_dilution.tsv"), include_str!("../../tests/data/pc_shape.tsv"), include_str!("../../tests/data/quantile.tsv"), include_str!("../../tests/data/ellipsoid.tsv")],
                (1293, 439), [201, 167, 168]; $($rows)*);
            precision!(narrow, f32, narrow,
                [include_str!("../../tests/fixtures/values_f32.tsv"), include_str!("../../tests/data/rtn_f32.tsv"), include_str!("../../tests/data/encounter_rtn_f32.tsv"), include_str!("../../tests/data/pc_dilution_f32.tsv"), include_str!("../../tests/data/pc_shape_f32.tsv"), include_str!("../../tests/data/quantile_f32.tsv"), include_str!("../../tests/data/ellipsoid_f32.tsv")],
                (1251, 445), [193, 157, 158]; $($rows)*);
        };
    }
    suites! {
        alfano::pc_orientation_bounds, rm_conjunction_pc_orientation_bounds, rm_conjunction_pc_orientation_bounds_f32, RmConjunctionPair,
        [e: RmConjunctionEncounter @ 0, r: Value @ 5], [0,0,0,0,0,1], ["xm": 0, "zm": 0, "sxx": 0, "sxz": 0, "szz": 0, "r": 1];
        alfano::pc_max_major_axis, rm_conjunction_pc_max_major_axis, rm_conjunction_pc_max_major_axis_f32, RmConjunctionPcMax,
        [e: RmConjunctionEncounter @ 0, r: Value @ 5], [0,0,0,0,0,1], ["xm": 0, "zm": 0, "sxx": 0, "sxz": 0, "szz": 0, "r": 1];
        alfano::pc_max_orientation_scale, rm_conjunction_pc_max_orientation_scale, rm_conjunction_pc_max_orientation_scale_f32, RmConjunctionPcMax,
        [e: RmConjunctionEncounter @ 0, r: Value @ 5], [0,0,0,0,0,1], ["xm": 0, "zm": 0, "sxx": 0, "sxz": 0, "szz": 0, "r": 1];
        alfano::pc_small_radius_scaled, rm_conjunction_pc_small_radius_scaled, rm_conjunction_pc_small_radius_scaled_f32, Value,
        [e: RmConjunctionEncounter @ 0, r: Value @ 5, k: Value @ 6], [0,0,0,0,0,1,2], ["xm": 0, "zm": 0, "sxx": 0, "sxz": 0, "szz": 0, "r": 1, "k": 2];
        alfano::pc_dilution_scales, rm_conjunction_pc_dilution_scales, rm_conjunction_pc_dilution_scales_f32, RmConjunctionPair,
        [e: RmConjunctionEncounter @ 0, r: Value @ 5, threshold: Value @ 6], [0,0,0,0,0,1,2], ["xm": 0, "zm": 0, "sxx": 0, "sxz": 0, "szz": 0, "r": 1, "threshold": 2];
        normal::normal_upper_tail, rm_conjunction_normal_upper_tail, rm_conjunction_normal_upper_tail_f32, Value,
        [x: Value @ 0], [0], ["x": 0];
        normal::normal_upper_quantile, rm_conjunction_normal_upper_quantile, rm_conjunction_normal_upper_quantile_f32, Value,
        [q: Value @ 0], [0], ["q": 0];
        normal::normal_quantile, rm_conjunction_normal_quantile, rm_conjunction_normal_quantile_f32, Value,
        [p: Value @ 0], [0], ["p": 0];
        screen::ellipsoid_entry_exit, rm_conjunction_ellipsoid_entry_exit, rm_conjunction_ellipsoid_entry_exit_f32, RmConjunctionPair,
        [dr: RmConjunctionVec3 @ 0, dv: RmConjunctionVec3 @ 3, axes: RmConjunctionVec3 @ 6], [0,0,0,1,1,1,2,2,2], ["dr": 0, "dv": 1, "axes": 2];
        screen::ellipsoid_duration, rm_conjunction_ellipsoid_duration, rm_conjunction_ellipsoid_duration_f32, Value,
        [dr: RmConjunctionVec3 @ 0, dv: RmConjunctionVec3 @ 3, axes: RmConjunctionVec3 @ 6], [0,0,0,1,1,1,2,2,2], ["dr": 0, "dv": 1, "axes": 2];
        approach::relative_state_rtn, rm_conjunction_relative_state_rtn, rm_conjunction_relative_state_rtn_f32, RmConjunctionState,
        [s1: RmConjunctionState @ 0, s2: RmConjunctionState @ 6], [0,0,0,0,0,0,1,1,1,1,1,1], ["s1": 0, "s2": 1];
        approach::miss_vector_rtn, rm_conjunction_miss_vector_rtn, rm_conjunction_miss_vector_rtn_f32, RmConjunctionVec3,
        [s1: RmConjunctionState @ 0, s2: RmConjunctionState @ 6], [0,0,0,0,0,0,1,1,1,1,1,1], ["s1": 0, "s2": 1];
        approach::encounter_plane_rtn, rm_conjunction_encounter_plane_rtn, rm_conjunction_encounter_plane_rtn_f32, RmConjunctionEncounter,
        [s1: RmConjunctionState @ 0, s2: RmConjunctionState @ 6, c1_rtn: RmConjunctionCov3 @ 12, c2_rtn: RmConjunctionCov3 @ 18], [0,0,0,0,0,0,1,1,1,1,1,1,2,2,2,2,2,2,3,3,3,3,3,3], ["s1": 0, "s2": 1, "c1": 2, "c2": 3, "c": -1];
        approach::closest_approach, rm_conjunction_closest_approach, rm_conjunction_closest_approach_f32, RmConjunctionApproach,
        [s1: RmConjunctionState @ 0, s2: RmConjunctionState @ 6],
        [0,0,0,0,0,0,1,1,1,1,1,1], ["s1": 0, "s2": 1];
        approach::encounter_frame, rm_conjunction_encounter_frame, rm_conjunction_encounter_frame_f32, RmConjunctionFrame,
        [s1: RmConjunctionState @ 0, s2: RmConjunctionState @ 6],
        [0,0,0,0,0,0,1,1,1,1,1,1], ["s1": 0, "s2": 1];
        approach::rtn_frame, rm_conjunction_rtn_frame, rm_conjunction_rtn_frame_f32, RmConjunctionFrame,
        [s: RmConjunctionState @ 0], [0,0,0,0,0,0], ["s": 0];
        approach::cov_rtn_to_inertial, rm_conjunction_cov_rtn_to_inertial, rm_conjunction_cov_rtn_to_inertial_f32, RmConjunctionCov3,
        [s: RmConjunctionState @ 0, c: RmConjunctionCov3 @ 6],
        [0,0,0,0,0,0,1,1,1,1,1,1], ["s": 0, "c": 1];
        approach::cov_inertial_to_rtn, rm_conjunction_cov_inertial_to_rtn, rm_conjunction_cov_inertial_to_rtn_f32, RmConjunctionCov3,
        [s: RmConjunctionState @ 0, c: RmConjunctionCov3 @ 6],
        [0,0,0,0,0,0,1,1,1,1,1,1], ["s": 0, "c": 1];
        encounter::encounter_plane, rm_conjunction_encounter_plane, rm_conjunction_encounter_plane_f32, RmConjunctionEncounter,
        [s1: RmConjunctionState @ 0, s2: RmConjunctionState @ 6, c1: RmConjunctionCov3 @ 12, c2: RmConjunctionCov3 @ 18],
        [0,0,0,0,0,0,1,1,1,1,1,1,2,2,2,2,2,2,3,3,3,3,3,3], ["s1": 0, "s2": 1, "c1": 2, "c2": 3];
        gauss2::principal_2d, rm_conjunction_principal_2d, rm_conjunction_principal_2d_f32, RmConjunctionPrincipal2,
        [sxx: Value @ 0, sxy: Value @ 1, syy: Value @ 2], [0,1,2], ["sxx": 0, "sxy": 1, "syy": 2];
        gauss2::mahalanobis_2d, rm_conjunction_mahalanobis_2d, rm_conjunction_mahalanobis_2d_f32, Value,
        [e: RmConjunctionEncounter @ 0], [0,0,0,0,0], ["xm": 0, "zm": 0, "sxx": 0, "sxz": 0, "szz": 0];
        gauss2::pc_small_radius, rm_conjunction_pc_small_radius, rm_conjunction_pc_small_radius_f32, Value,
        [e: RmConjunctionEncounter @ 0, r: Value @ 5], [0,0,0,0,0,1], ["xm": 0, "zm": 0, "sxx": 0, "sxz": 0, "szz": 0, "r": 1];
        normal::normal_interval, rm_conjunction_normal_interval, rm_conjunction_normal_interval_f32, Value,
        [lo: Value @ 0, hi: Value @ 1], [0,1], ["lo": 0, "hi": 1];
        normal::normal_centred, rm_conjunction_normal_centred, rm_conjunction_normal_centred_f32, Value,
        [centre: Value @ 0, half: Value @ 1], [0,1], ["centre": 0, "half": 1];
        foster::pc_foster, rm_conjunction_pc_foster, rm_conjunction_pc_foster_f32, Value,
        [e: RmConjunctionEncounter @ 0, r: Value @ 5], [0,0,0,0,0,1], ["xm": 0, "zm": 0, "sxx": 0, "sxz": 0, "szz": 0, "r": 1];
        chan::pc_chan, rm_conjunction_pc_chan, rm_conjunction_pc_chan_f32, Value,
        [e: RmConjunctionEncounter @ 0, r: Value @ 5], [0,0,0,0,0,1], ["xm": 0, "zm": 0, "sxx": 0, "sxz": 0, "szz": 0, "r": 1];
        square::pc_equal_area_square, rm_conjunction_pc_equal_area_square, rm_conjunction_pc_equal_area_square_f32, Value,
        [e: RmConjunctionEncounter @ 0, r: Value @ 5], [0,0,0,0,0,1], ["xm": 0, "zm": 0, "sxx": 0, "sxz": 0, "szz": 0, "r": 1];
        alfano::pc_max_small_radius, rm_conjunction_pc_max_small_radius, rm_conjunction_pc_max_small_radius_f32, RmConjunctionPcMax,
        [e: RmConjunctionEncounter @ 0, r: Value @ 5], [0,0,0,0,0,1], ["xm": 0, "zm": 0, "sxx": 0, "sxz": 0, "szz": 0, "r": 1];
        screen::apsis_gap, rm_conjunction_apsis_gap, rm_conjunction_apsis_gap_f32, Value,
        [a1: Value @ 0, e1: Value @ 1, a2: Value @ 2, e2: Value @ 3], [0,1,2,3], ["a1": 0, "e1": 1, "a2": 2, "e2": 3];
        screen::encounter_duration, rm_conjunction_encounter_duration, rm_conjunction_encounter_duration_f32, Value,
        [miss: Value @ 0, speed: Value @ 1, d: Value @ 2], [0,1,2], ["miss": 0, "speed": 1, "d": 2];
    }
}
