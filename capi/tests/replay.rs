//! Bitwise C replay, argument positions, error details, and concurrent determinism.
#[cfg(test)]
mod tests {
    use ricemath_conjunction as corelib;
    use ricemath_conjunction_capi::{self as c, RmConjunctionErrorDetail};

    fn detail(dirty: bool) -> RmConjunctionErrorDetail {
        let n = u8::from(dirty);
        RmConjunctionErrorDetail {
            code: i32::from(n), set: u32::from(n), expected: u64::from(n),
            found: u64::from(n), index: u64::from(n),
            expected_value: f64::from(n), found_value: f64::from(n),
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
            Self { code, bits, detail,
                detail_bits: [detail.expected_value.to_bits(), detail.found_value.to_bits()] }
        }
    }
    struct Info {
        positions: &'static [i32],
        errors: &'static [(&'static str, i32)],
    }
    fn error_code(e: &corelib::Error, info: &Info) -> i32 {
        match e {
            corelib::Error::InvalidInput { name, .. } => {
                let position = info.errors.iter().find(|(n, _)| n == name)
                    .unwrap_or_else(|| panic!("unknown core error name {name}" )).1;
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
        ($arg:ident, Value) => { $arg };
        ($arg:ident, $kind:ident) => { &raw const $arg };
    }
    macro_rules! select {
        (wide, $wide:ident, $narrow:ident) => { c::$wide };
        (narrow, $wide:ident, $narrow:ident) => { c::$narrow };
    }
    macro_rules! layout {
        ($kind:ident, $a:ident => {$($field:ident: $value:expr),+}, $s:ident => $flat:expr) => {
            impl Pack for c::$kind<T> {
                fn pack($a: &[T]) -> Self { Self { $($field: $value),+ } }
                fn numbers(self) -> Vec<T> { let $s = self; $flat }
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
                trait Pack: Sized {
                    fn pack(a: &[T]) -> Self;
                    fn numbers(self) -> Vec<T>;
                    fn marker() -> Self { Self::pack(&[-123.0 as_marker!($t); 9]) }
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
                            let result = corelib::$path::$function($($arg.into()),+);
                            match result {
                                Ok(value) => {
                                    let value: kind!($result) = value.into();
                                    Observation::new(0, value.bits(), detail(false))
                                }
                                Err(e) => Observation::new(error_code(&e, &info(row.name).unwrap()),
                                    <kind!($result)>::marker().bits(),
                                    c::fault_of(&e, &[$(stringify!($arg),)+ "out"]).detail()),
                            }
                        },)+
                        _ => panic!("unknown row {}", row.name),
                    }
                }
                fn c_call(row: &Row, null_detail: bool) -> Observation {
                    let a = &row.args;
                    let mut detail = detail(true);
                    let pointer = if null_detail { core::ptr::null_mut() } else { &raw mut detail };
                    match row.name {
                        $(stringify!($function) => {
                            $(let $arg = <kind!($kind)>::pack(&a[$start..]);)+
                            let mut out = <kind!($result)>::marker();
                            // SAFETY: typed local inputs, output and detail are live, aligned and disjoint.
                            let code = unsafe { select!($which, $wide, $narrow)(
                                $(argument!($arg, $kind),)+ &raw mut out, pointer) };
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
                            let code = c_call(&bad, true).code;
                            let expected = 1 + 256 * (position + 1);
                            if code != expected && failures.len() < 20 {
                                failures.push(format!("{bad:?}: number {i}: expected {expected}, got {code}"));
                            }
                            calls += 1;
                        }
                    }
                    assert_eq!(calls, 127);
                    assert!(failures.is_empty(), "{}", failures.join("\n"));
                }
            }
        };
    }
    macro_rules! suites {
        ($($rows:tt)*) => {
            precision!(wide, f64, wide,
                [include_str!("../../tests/fixtures/values.tsv"), include_str!("../../tests/data/rtn.tsv")],
                (1293, 439), [201, 167, 168]; $($rows)*);
            precision!(narrow, f32, narrow,
                [include_str!("../../tests/fixtures/values_f32.tsv"), include_str!("../../tests/data/rtn_f32.tsv")],
                (1251, 445), [193, 157, 158]; $($rows)*);
        };
    }
