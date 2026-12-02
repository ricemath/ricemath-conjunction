//! Stateless C boundary for conjunction geometry; lengths use L and times use t.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_conjunction::{Approach, Cov3, Error, Frame, State, approach};

// Standalone no_std C artifacts supply their own panic handler and require panic=abort.
#[cfg(all(not(feature = "std"), not(test)))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Successful computation.
pub const RM_CONJUNCTION_OK: i32 = 0;
/// Invalid input, optionally with its parameter position.
pub const RM_CONJUNCTION_INVALID_INPUT: i32 = 1;
/// Valid inputs without a finite result.
pub const RM_CONJUNCTION_NO_VALUE: i32 = 2;
/// Iteration did not converge.
pub const RM_CONJUNCTION_NO_CONVERGENCE: i32 = 3;
/// Null pointer, with its parameter position.
pub const RM_CONJUNCTION_NULL_POINTER: i32 = 4;
/// A panic was caught at the boundary.
pub const RM_CONJUNCTION_PANIC: i32 = 5;
/// An unrecognized core error variant.
pub const RM_CONJUNCTION_UNKNOWN_ERROR: i32 = 6;

/// Validity bit for the expected integer.
pub const RM_CONJUNCTION_DETAIL_EXPECTED: u32 = 1;
/// Validity bit for the found integer.
pub const RM_CONJUNCTION_DETAIL_FOUND: u32 = 2;
/// Validity bit for the index.
pub const RM_CONJUNCTION_DETAIL_INDEX: u32 = 4;
/// Validity bit for the expected floating value.
pub const RM_CONJUNCTION_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Validity bit for the found floating value.
pub const RM_CONJUNCTION_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned error details shared by both floating precisions.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmConjunctionErrorDetail {
    /// Full status code, including the C argument position when available.
    pub code: i32,
    /// Validity bits for numeric details; currently always zero.
    pub set: u32,
    /// Expected integer, zero unless its validity bit is set.
    pub expected: u64,
    /// Found integer, zero unless its validity bit is set.
    pub found: u64,
    /// Index, zero unless its validity bit is set.
    pub index: u64,
    /// Expected floating value, zero unless its validity bit is set.
    pub expected_value: f64,
    /// Found floating value, zero unless its validity bit is set.
    pub found_value: f64,
    /// Core input name as NUL-terminated UTF-8, or empty when unavailable.
    pub field: [c_char; 32],
    /// Reason as NUL-terminated UTF-8, truncated at a character boundary.
    pub reason: [c_char; 128],
}

/// Compact boundary failure, expanded only when writing caller-owned details.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// Map a core error while retaining its core field name and reason.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

fn copy_text<const N: usize>(out: &mut [c_char; N], value: &str) {
    out.fill(0);
    let mut length = value.len().min(N.saturating_sub(1));
    while !value.is_char_boundary(length) {
        length -= 1;
    }
    for (to, byte) in out.iter_mut().zip(value.bytes().take(length)) {
        *to = c_char::from_ne_bytes([byte]);
    }
}

impl Fault {
    /// Expand this failure into a fully initialized C detail struct.
    #[must_use]
    pub fn detail(&self) -> RmConjunctionErrorDetail {
        let mut detail = RmConjunctionErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        copy_text(&mut detail.field, self.field);
        copy_text(&mut detail.reason, self.reason);
        detail
    }
}

// Caller guarantees detail is null or writable, aligned and disjoint from other arguments.
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmConjunctionErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: caller guarantees a writable aligned detail; the null check passed.
        unsafe {
            detail.write(fault.detail());
        }
    }
    fault.code
}

fn at(kind: i32, name: &str, params: &[&str]) -> i32 {
    params
        .iter()
        .zip(1_i32..)
        .find_map(|(p, position)| (*p == name).then_some(kind + 256 * position))
        .unwrap_or(kind)
}

/// Map a core error to a status, locating named inputs in the C parameter list.
#[must_use]
pub fn error_code(e: &Error, params: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => at(RM_CONJUNCTION_INVALID_INPUT, name, params),
        Error::NoValue { .. } => RM_CONJUNCTION_NO_VALUE,
        Error::NoConvergence { .. } => RM_CONJUNCTION_NO_CONVERGENCE,
        _ => RM_CONJUNCTION_UNKNOWN_ERROR,
    }
}

/// A C position and velocity at the common epoch.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmConjunctionState<T> {
    /// Position in L.
    pub r: [T; 3],
    /// Velocity in L / t.
    pub v: [T; 3],
}
/// A symmetric C position covariance.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmConjunctionCov3<T> {
    /// Variance in L^2.
    pub xx: T,
    /// Covariance in L^2.
    pub xy: T,
    /// Covariance in L^2.
    pub xz: T,
    /// Variance in L^2.
    pub yy: T,
    /// Covariance in L^2.
    pub yz: T,
    /// Variance in L^2.
    pub zz: T,
}
/// C closest approach result.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmConjunctionApproach<T> {
    /// Time in t.
    pub t: T,
    /// Miss distance in L.
    pub miss: T,
    /// Relative speed in L / t.
    pub speed: T,
}
/// C frame with orthonormal axes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmConjunctionFrame<T> {
    /// Dimensionless x unit vector.
    pub x: [T; 3],
    /// Dimensionless y unit vector.
    pub y: [T; 3],
    /// Dimensionless z unit vector.
    pub z: [T; 3],
}
macro_rules! copy {
    ($from:ident => $to:ident, $($field:ident),+) => {
        impl<T> From<$from<T>> for $to<T> {
            fn from(value: $from<T>) -> Self { Self { $($field: value.$field),+ } }
        }
    };
}
copy!(RmConjunctionState => State, r, v);
copy!(RmConjunctionCov3 => Cov3, xx, xy, xz, yy, yz, zz);
copy!(Cov3 => RmConjunctionCov3, xx, xy, xz, yy, yz, zz);
copy!(Approach => RmConjunctionApproach, t, miss, speed);
copy!(Frame => RmConjunctionFrame, x, y, z);

// Caller guarantees a writable, aligned output unless its matching null flag is true.
unsafe fn call<T>(
    params: &[&'static str],
    nulls: &[bool],
    out: *mut T,
    f: impl FnOnce() -> Result<T, Error>,
) -> Result<(), Fault> {
    for (name, null) in params.iter().zip(nulls) {
        if *null {
            return Err(Fault {
                code: at(RM_CONJUNCTION_NULL_POINTER, name, params),
                field: name,
                reason: "the pointer is null",
            });
        }
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return Err(Fault {
            code: RM_CONJUNCTION_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(value) => {
            // SAFETY: caller guarantees out is writable and its null check has passed.
            unsafe {
                out.write(value);
            }
            Ok(())
        }
        Err(e) => Err(fault_of(&e, params)),
    }
}
macro_rules! c_type {
    (Value, $t:ty) => { $t };
    (State, $t:ty) => { RmConjunctionState<$t> };
    (Cov3, $t:ty) => { RmConjunctionCov3<$t> };
    (Approach, $t:ty) => { RmConjunctionApproach<$t> };
    (Frame, $t:ty) => { RmConjunctionFrame<$t> };
}
macro_rules! input_type {
    (Value, $t:ty) => { $t };
    ($kind:ident, $t:ty) => { *const c_type!($kind, $t) };
}
macro_rules! null {
    ($arg:ident, Value) => {
        false
    };
    ($arg:ident, $kind:ident) => {
        $arg.is_null()
    };
}
macro_rules! read {
    ($arg:ident, Value) => {
        $arg
    };
    ($arg:ident, $kind:ident) => {{
        // SAFETY: the export requires readable aligned inputs; call checked all nulls.
        unsafe { $arg.read() }.into()
    }};
}
macro_rules! export {
    ($doc:literal, $wide:ident, $narrow:ident, $core:path, $result:ident, $($arg:ident: $kind:ident),+) => {
        export!(@one $doc, $wide, f64, $core, $result, $($arg: $kind),+);
        export!(@one $doc, $narrow, f32, $core, $result, $($arg: $kind),+);
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path, $result:ident, $($arg:ident: $kind:ident),+) => {
        #[doc = $doc]
        /// Returns a status; writes out only on success. Nulls are checked in parameter order.
        /// # Safety
        /// Non-null inputs must point to readable aligned objects; out must point to a writable
        /// aligned object. Objects must remain live and free of concurrent writes during the call.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does not
        /// overlap another argument. A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: input_type!($kind, $t),)+ out: *mut c_type!($result, $t), detail: *mut RmConjunctionErrorDetail) -> i32 {
            let f = || { $core($(read!($arg, $kind)),+).map(Into::into) };
            // SAFETY: the caller supplies valid pointers; nulls are checked before reads or writes.
            let result = unsafe { call(&[$(stringify!($arg),)+ "out"], &[$(null!($arg, $kind),)+ out.is_null()], out, f) };
            // SAFETY: the caller guarantees detail is null or valid for one disjoint write.
            unsafe { finish(result, detail) }
        }
    };
}
export! { "time, length and speed.", rm_conjunction_closest_approach, rm_conjunction_closest_approach_f32, approach::closest_approach, Approach, s1: State, s2: State }
export! { "dimensionless encounter axes.", rm_conjunction_encounter_frame, rm_conjunction_encounter_frame_f32, approach::encounter_frame, Frame, s1: State, s2: State }
export! { "dimensionless RTN axes.", rm_conjunction_rtn_frame, rm_conjunction_rtn_frame_f32, approach::rtn_frame, Frame, s: State }
export! { "inertial covariance in L^2.", rm_conjunction_cov_rtn_to_inertial, rm_conjunction_cov_rtn_to_inertial_f32, approach::cov_rtn_to_inertial, Cov3, s: State, c: Cov3 }
export! { "RTN covariance in L^2.", rm_conjunction_cov_inertial_to_rtn, rm_conjunction_cov_inertial_to_rtn_f32, approach::cov_inertial_to_rtn, Cov3, s: State, c: Cov3 }

/// The low byte of a full status code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_error_kind(code: i32) -> i32 {
    code & 255
}
/// A static NUL-terminated kind name for a full status code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_error_kind_name(code: i32) -> *const c_char {
    match rm_conjunction_error_kind(code) {
        RM_CONJUNCTION_OK => c"ok",
        RM_CONJUNCTION_INVALID_INPUT => c"invalid_input",
        RM_CONJUNCTION_NO_VALUE => c"no_value",
        RM_CONJUNCTION_NO_CONVERGENCE => c"no_convergence",
        RM_CONJUNCTION_NULL_POINTER => c"null_pointer",
        RM_CONJUNCTION_PANIC => c"panic",
        RM_CONJUNCTION_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// A static NUL-terminated crate version.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    fn dirty_detail() -> RmConjunctionErrorDetail {
        RmConjunctionErrorDetail {
            code: -1,
            set: 31,
            expected: 1,
            found: 2,
            index: 3,
            expected_value: 4.0,
            found_value: 5.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn text<const N: usize>(actual: [c_char; N], expected: &str) {
        let bytes = actual.map(|b| u8::from_ne_bytes(b.to_ne_bytes()));
        assert!(core::str::from_utf8(&bytes).is_ok());
        for (actual, expected) in bytes
            .iter()
            .copied()
            .zip(expected.bytes().chain(core::iter::repeat(0)))
        {
            assert_eq!(actual, expected);
        }
        assert_eq!(bytes.last(), Some(&0));
    }
    fn check_detail(d: RmConjunctionErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!([d.expected_value, d.found_value].map(f64::to_bits), [0; 2]);
        text(d.field, field);
        text(d.reason, reason);
    }
    #[test]
    fn detail_layout() {
        type D = RmConjunctionErrorDetail;
        assert_eq!(size_of::<D>(), 208);
        assert_eq!(
            [
                offset_of!(D, code),
                offset_of!(D, set),
                offset_of!(D, expected),
                offset_of!(D, found),
                offset_of!(D, index),
                offset_of!(D, expected_value),
                offset_of!(D, found_value),
                offset_of!(D, field),
                offset_of!(D, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        assert_eq!(
            [
                RM_CONJUNCTION_DETAIL_EXPECTED,
                RM_CONJUNCTION_DETAIL_FOUND,
                RM_CONJUNCTION_DETAIL_INDEX,
                RM_CONJUNCTION_DETAIL_EXPECTED_VALUE,
                RM_CONJUNCTION_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }
    #[test]
    fn core_fault_details() {
        for (e, code, field, reason) in [
            (
                Error::InvalidInput {
                    name: "c",
                    reason: "x",
                },
                513,
                "c",
                "x",
            ),
            (
                Error::InvalidInput {
                    name: "other",
                    reason: "x",
                },
                1,
                "other",
                "x",
            ),
            (Error::NoConvergence { reason: "y" }, 3, "", "y"),
            (Error::NoValue { reason: "z" }, 2, "", "z"),
        ] {
            check_detail(
                fault_of(&e, &["s", "c", "out"]).detail(),
                code,
                field,
                reason,
            );
        }
    }
    #[test]
    fn utf8_truncation() {
        for (value, expected) in [
            (
                "1234567890123456789012345678901",
                "1234567890123456789012345678901",
            ),
            (
                "12345678901234567890123456789012",
                "1234567890123456789012345678901",
            ),
            (
                "1234567890123456789012345678901234567890",
                "1234567890123456789012345678901",
            ),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            check_detail(
                Fault {
                    code: 1,
                    field: value,
                    reason: value,
                }
                .detail(),
                1,
                expected,
                value,
            );
        }
        let reason = "éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé";
        let mut buffer = [0; 128];
        copy_text(&mut buffer, reason);
        text(
            buffer,
            "ééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé",
        );
    }
    macro_rules! detailed {
        ($f:ident($($a:expr),* $(,)?)) => {{
            // SAFETY: each pointer is live and aligned or an intentional null, with no overlap.
            unsafe { $f($($a),*) }
        }};
    }
    macro_rules! invoke {
        ($f:ident($($a:expr),* $(,)?)) => {{
            // SAFETY: arguments are live aligned objects or intentional nulls handled by the ABI.
            unsafe { $f($($a),*, ptr::null_mut()) }
        }};
    }
    macro_rules! bits {
        ($a:ident, $b:ident, Approach) => { bits!($a, $b; t, miss, speed); };
        ($a:ident, $b:ident, Cov3) => { bits!($a, $b; xx, xy, xz, yy, yz, zz); };
        ($a:ident, $b:ident, Frame) => {
            for (x, y) in [($a.x, $b.x), ($a.y, $b.y), ($a.z, $b.z)] { assert_eq!(x.map(T::to_bits), y.map(T::to_bits)); }
        };
        ($a:ident, $b:ident; $($field:ident),+) => {
            assert_eq!([$($a.$field),+].map(T::to_bits), [$($b.$field),+].map(T::to_bits));
        };
    }
    macro_rules! check {
        ($f:ident, $core:path, $kind:ident, $marker:expr; $($arg:ident = $value:expr),+; $errors:expr; $nullcode:expr) => {{
            let marker = $marker;
            let mut out = marker;
            $(let $arg = $value;)+
            assert_eq!(invoke!($f($(&$arg),+, &raw mut out)), 0);
            let expected = $core($($arg.into()),+)?;
            bits!(out, expected, $kind);
            out = marker;
            for ($($arg,)+ code) in $errors {
                assert_eq!(invoke!($f($($arg),+, &raw mut out)), code);
                bits!(out, marker, $kind);
            }
            assert_eq!(invoke!($f($(&$arg),+, ptr::null_mut())), $nullcode);
            assert_eq!(invoke!($f($({ let _ = &$arg; ptr::null() }),+, ptr::null_mut())), 260);
        }};
    }
    macro_rules! suite {
        ($module:ident, $t:ty, $closest:ident, $encounter:ident, $rtn:ident, $to:ident, $from:ident, $n:expr) => {
            mod $module {
                use super::*;
                type T = $t;
                type CS = RmConjunctionState<T>;
                type CC = RmConjunctionCov3<T>;
                const A1: CS = CS { r: [0.0; 3], v: [0.0; 3] };
                const A2: CS = CS { r: [10.0, 3.0, 0.0], v: [-2.0, 0.0, 0.0] };
                const S: CS = CS { r: [7000.0, 0.0, 0.0], v: [0.0, 7.5, 0.0] };
                const BAD: CS = CS { r: [T::NAN, 0.0, 0.0], ..A1 };
                const K: CC = CC { xx: 1.0, xy: 0.0, xz: 0.0, yy: 2.0, yz: 0.0, zz: 3.0 };
                fn failed_detail(case: u8) -> RmConjunctionErrorDetail {
                    let mut d = dirty_detail();
                    let marker = RmConjunctionApproach { t: 41.0, miss: 42.0, speed: 43.0 };
                    let mut out = marker;
                    let (a, b, null_out, code, field, reason) = match case {
                        0 => (&A1, &BAD, false, 513, "s2", "must be finite"),
                        1 => (&A1, &A1, false, 2, "", "the relative velocity is zero"),
                        _ => (&A1, &A2, true, 772, "out", "the pointer is null"),
                    };
                    let output = if null_out { ptr::null_mut() } else { &raw mut out };
                    assert_eq!(detailed!($closest(a, b, output, &raw mut d)), code);
                    check_detail(d, code, field, reason);
                    bits!(out, marker, Approach);
                    assert_eq!(detailed!($closest(a, b, output, ptr::null_mut())), code);
                    bits!(out, marker, Approach);
                    d
                }
                #[test]
                fn error_details() {
                    for case in 0..3 { let _ = failed_detail(case); }
                    let mut d = dirty_detail();
                    let negative = CC { xx: -1.0, ..K };
                    let mut out = K;
                    assert_eq!(detailed!($from(&S, &negative, &raw mut out, &raw mut d)), 513);
                    check_detail(d, 513, "c", "finite entries and nonnegative variances required");
                    bits!(out, K, Cov3);
                    assert_eq!(detailed!($from(&S, &negative, &raw mut out, ptr::null_mut())), 513);
                    bits!(out, K, Cov3);
                    let mut result = RmConjunctionApproach { t: 0.0, miss: 0.0, speed: 0.0 };
                    assert_eq!(detailed!($closest(&A1, &A2, &raw mut result, &raw mut d)), 0);
                    check_detail(d, 0, "", "");
                    let mut uninitialized = core::mem::MaybeUninit::uninit();
                    assert_eq!(detailed!($closest(&A1, &BAD, &raw mut result, uninitialized.as_mut_ptr())), 513);
                    // SAFETY: the failed call writes the complete detail object.
                    check_detail(unsafe { uninitialized.assume_init() }, 513, "s2", "must be finite");
                }
                #[cfg(feature = "std")]
                #[test]
                fn independent_threads() {
                    std::thread::scope(|scope| {
                        for case in 0..4 { scope.spawn(move || {
                            if case < 3 { let _ = failed_detail(case); }
                            else {
                                let mut d = dirty_detail();
                                let mut out = K;
                                assert_eq!(detailed!($from(&BAD, &K, &raw mut out, &raw mut d)), 257);
                                check_detail(d, 257, "s", "must be finite");
                            }
                        }); }
                    });
                }
                fn cases() -> [(*const CS, *const CS, i32); 6] {
                    [(&A1, &A1, 2), (&BAD, &A2, 257), (&A1, &BAD, 513), (ptr::null(), &A2, 260), (ptr::null(), ptr::null(), 260), (&A1, ptr::null(), 516)]
                }
                #[test]
                fn closest() -> Result<(), Error> {
                    check! { $closest, approach::closest_approach, Approach, RmConjunctionApproach { t: 41.0, miss: 42.0, speed: 43.0 }; a = A1, b = A2; cases(); 772 }
                    let mut out = RmConjunctionApproach { t: 0.0, miss: 0.0, speed: 0.0 };
                    assert_eq!(invoke!($closest(&A1, &A2, &raw mut out)), 0);
                    let exact: [T; 3] = [5.0, 3.0, 2.0];
                    assert_eq!([out.t, out.miss, out.speed].map(T::to_bits), exact.map(T::to_bits));
                    Ok(())
                }
                #[test]
                fn frames() -> Result<(), Error> {
                    let marker = RmConjunctionFrame { x: [41.0; 3], y: [42.0; 3], z: [43.0; 3] };
                    check! { $encounter, approach::encounter_frame, Frame, marker; a = A1, b = A2; cases(); 772 }
                    let errors: [(*const CS, i32); 3] = [(&A1, 2), (&BAD, 257), (ptr::null(), 260)];
                    check! { $rtn, approach::rtn_frame, Frame, marker; s = S; errors; 516 }
                    assert_eq!(invoke!($rtn(ptr::null(), ptr::null_mut())), 260);
                    Ok(())
                }
                #[test]
                fn rotations() -> Result<(), Error> {
                    let marker = CC { xx: 41.0, xy: 42.0, xz: 43.0, yy: 44.0, yz: 45.0, zz: 46.0 };
                    let negative = CC { xx: -1.0, ..K };
                    let errors: [(*const CS, *const CC, i32); 6] = [(&A1, &K, 2), (&BAD, &K, 257), (&S, &negative, 513), (ptr::null(), &K, 260), (ptr::null(), ptr::null(), 260), (&S, ptr::null(), 516)];
                    check! { $to, approach::cov_rtn_to_inertial, Cov3, marker; s = S, c = K; errors; 772 }
                    check! { $from, approach::cov_inertial_to_rtn, Cov3, marker; s = S, c = K; errors; 772 }
                    Ok(())
                }
                #[test]
                fn layout() {
                    assert_eq!(size_of::<CS>(), 6 * $n);
                    assert_eq!(offset_of!(CS, v), 3 * $n);
                    assert_eq!(size_of::<CC>(), 6 * $n);
                    assert_eq!(offset_of!(CC, zz), 5 * $n);
                    assert_eq!(size_of::<RmConjunctionApproach<T>>(), 3 * $n);
                    assert_eq!(size_of::<RmConjunctionFrame<T>>(), 9 * $n);
                }
            }
        };
    }
    suite! { double, f64, rm_conjunction_closest_approach, rm_conjunction_encounter_frame, rm_conjunction_rtn_frame, rm_conjunction_cov_rtn_to_inertial, rm_conjunction_cov_inertial_to_rtn, 8 }
    suite! { single, f32, rm_conjunction_closest_approach_f32, rm_conjunction_encounter_frame_f32, rm_conjunction_rtn_frame_f32, rm_conjunction_cov_rtn_to_inertial_f32, rm_conjunction_cov_inertial_to_rtn_f32, 4 }
    #[test]
    fn status_and_version() {
        for (code, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"no_convergence"),
            (4, c"null_pointer"),
            (5, c"panic"),
            (6, c"unknown_error"),
            (99, c"unknown"),
            (513, c"invalid_input"),
        ] {
            assert_eq!(rm_conjunction_error_kind(code), code & 255);
            // SAFETY: the function returns a static NUL-terminated string.
            let actual = unsafe { CStr::from_ptr(rm_conjunction_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
        // SAFETY: the version is a static NUL-terminated string.
        let version = unsafe { CStr::from_ptr(rm_conjunction_version()) };
        assert_eq!(version.to_bytes(), ricemath_conjunction::VERSION.as_bytes());
        assert_eq!(error_code(&Error::NoConvergence { reason: "test" }, &[]), 3);
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_preserves_output() {
        let mut marker = 41;
        // SAFETY: marker is live and writable, and the null flags match the parameter.
        let result = unsafe {
            call(
                &["out"],
                &[false],
                &raw mut marker,
                || -> Result<i32, Error> { std::panic::resume_unwind(Box::new(())) },
            )
        };
        let mut d = dirty_detail();
        // SAFETY: d is live, aligned, writable and disjoint from marker.
        assert_eq!(unsafe { finish(result, &raw mut d) }, 5);
        check_detail(d, 5, "", "the library had an internal error");
        assert_eq!(marker, 41);
    }
}
