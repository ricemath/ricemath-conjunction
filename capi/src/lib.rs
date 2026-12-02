//! Stateless C boundary for conjunction geometry; lengths use L and times use t.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_conjunction::{Approach, Cov3, Error, Frame, State, approach};

#[cfg(all(not(feature = "std"), target_os = "none"))]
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
    params: &[&str],
    nulls: &[bool],
    out: *mut T,
    f: impl FnOnce() -> Result<T, Error>,
) -> i32 {
    for (name, null) in params.iter().zip(nulls) {
        if *null {
            return at(RM_CONJUNCTION_NULL_POINTER, name, params);
        }
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return RM_CONJUNCTION_PANIC;
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(value) => {
            // SAFETY: caller guarantees out is writable and its null check has passed.
            unsafe {
                out.write(value);
            }
            RM_CONJUNCTION_OK
        }
        Err(e) => error_code(&e, params),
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
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: input_type!($kind, $t),)+ out: *mut c_type!($result, $t)) -> i32 {
            let f = || { $core($(read!($arg, $kind)),+).map(Into::into) };
            // SAFETY: the caller supplies valid pointers; nulls are checked before reads or writes.
            unsafe { call(&[$(stringify!($arg),)+ "out"], &[$(null!($arg, $kind),)+ out.is_null()], out, f) }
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
    macro_rules! invoke {
        ($f:ident($($a:expr),* $(,)?)) => {{
            // SAFETY: arguments are live aligned objects or intentional nulls handled by the ABI.
            unsafe { $f($($a),*) }
        }};
    }
    macro_rules! bits {
        ($a:ident, $b:ident; $($field:ident),+) => {
            assert_eq!([$($a.$field),+].map(T::to_bits), [$($b.$field),+].map(T::to_bits));
        };
    }
    macro_rules! frame_bits {
        ($a:ident, $b:ident) => {
            for (x, y) in [($a.x, $b.x), ($a.y, $b.y), ($a.z, $b.z)] {
                assert_eq!(x.map(T::to_bits), y.map(T::to_bits));
            }
        };
    }
    macro_rules! suite {
        ($module:ident, $t:ty, $closest:ident, $encounter:ident, $rtn:ident, $to:ident, $from:ident, $n:expr) => {
            mod $module {
                use super::*;
                type T = $t;
                const A1: RmConjunctionState<T> = RmConjunctionState {
                    r: [0.0; 3],
                    v: [0.0; 3],
                };
                const A2: RmConjunctionState<T> = RmConjunctionState {
                    r: [10.0, 3.0, 0.0],
                    v: [-2.0, 0.0, 0.0],
                };
                const S: RmConjunctionState<T> = RmConjunctionState {
                    r: [7000.0, 0.0, 0.0],
                    v: [0.0, 7.5, 0.0],
                };
                const BAD: RmConjunctionState<T> = RmConjunctionState {
                    r: [T::NAN, 0.0, 0.0],
                    ..A1
                };
                const K: RmConjunctionCov3<T> = RmConjunctionCov3 {
                    xx: 1.0,
                    xy: 0.0,
                    xz: 0.0,
                    yy: 2.0,
                    yz: 0.0,
                    zz: 3.0,
                };
                type Pair = (
                    *const RmConjunctionState<T>,
                    *const RmConjunctionState<T>,
                    i32,
                );
                fn cases() -> [Pair; 6] {
                    [
                        (&A1, &A1, 2),
                        (&BAD, &A2, 257),
                        (&A1, &BAD, 513),
                        (ptr::null(), &A2, 260),
                        (ptr::null(), ptr::null(), 260),
                        (&A1, ptr::null(), 516),
                    ]
                }
                #[test]
                fn closest() -> Result<(), Error> {
                    let marker = RmConjunctionApproach {
                        t: 41.0,
                        miss: 42.0,
                        speed: 43.0,
                    };
                    let mut out = marker;
                    assert_eq!(invoke!($closest(&A1, &A2, &raw mut out)), 0);
                    let expected = approach::closest_approach(A1.into(), A2.into())?;
                    bits! { out, expected; t, miss, speed }
                    let exact = RmConjunctionApproach::<T> {
                        t: 5.0,
                        miss: 3.0,
                        speed: 2.0,
                    };
                    bits! { out, exact; t, miss, speed }
                    out = marker;
                    for (a, b, code) in cases() {
                        assert_eq!(invoke!($closest(a, b, &raw mut out)), code);
                        bits! { out, marker; t, miss, speed }
                    }
                    assert_eq!(invoke!($closest(&A1, &A2, ptr::null_mut())), 772);
                    Ok(())
                }
                #[test]
                fn frames() -> Result<(), Error> {
                    let marker = RmConjunctionFrame {
                        x: [41.0; 3],
                        y: [42.0; 3],
                        z: [43.0; 3],
                    };
                    let mut out = marker;
                    assert_eq!(invoke!($encounter(&A1, &A2, &raw mut out)), 0);
                    let expected = approach::encounter_frame(A1.into(), A2.into())?;
                    frame_bits! { out, expected }
                    out = marker;
                    for (a, b, code) in cases() {
                        assert_eq!(invoke!($encounter(a, b, &raw mut out)), code);
                        frame_bits! { out, marker }
                    }
                    assert_eq!(invoke!($encounter(&A1, &A2, ptr::null_mut())), 772);
                    assert_eq!(invoke!($rtn(&S, &raw mut out)), 0);
                    let expected = approach::rtn_frame(S.into())?;
                    frame_bits! { out, expected }
                    out = marker;
                    let errors: [(*const RmConjunctionState<T>, i32); 3] =
                        [(&A1, 2), (&BAD, 257), (ptr::null(), 260)];
                    for (a, code) in errors {
                        assert_eq!(invoke!($rtn(a, &raw mut out)), code);
                        frame_bits! { out, marker }
                    }
                    assert_eq!(invoke!($rtn(ptr::null(), ptr::null_mut())), 260);
                    assert_eq!(invoke!($rtn(&S, ptr::null_mut())), 516);
                    Ok(())
                }
                #[test]
                fn rotations() -> Result<(), Error> {
                    type C = RmConjunctionCov3<T>;
                    type Rotation =
                        unsafe extern "C" fn(*const RmConjunctionState<T>, *const C, *mut C) -> i32;
                    type CoreRotation = fn(State<T>, Cov3<T>) -> Result<Cov3<T>, Error>;
                    let rotations: [(Rotation, CoreRotation); 2] = [
                        ($to, approach::cov_rtn_to_inertial),
                        ($from, approach::cov_inertial_to_rtn),
                    ];
                    let marker = C {
                        xx: 41.0,
                        xy: 42.0,
                        xz: 43.0,
                        yy: 44.0,
                        yz: 45.0,
                        zz: 46.0,
                    };
                    let negative = C { xx: -1.0, ..K };
                    let errors: [(*const RmConjunctionState<T>, *const C, i32); 6] = [
                        (&A1, &K, 2),
                        (&BAD, &K, 257),
                        (&S, &negative, 513),
                        (ptr::null(), &K, 260),
                        (ptr::null(), ptr::null(), 260),
                        (&S, ptr::null(), 516),
                    ];
                    for (f, core_f) in rotations {
                        let mut out = marker;
                        assert_eq!(invoke!(f(&S, &K, &raw mut out)), 0);
                        let expected = core_f(S.into(), K.into())?;
                        bits! { out, expected; xx, xy, xz, yy, yz, zz }
                        out = marker;
                        for (a, c, code) in errors {
                            assert_eq!(invoke!(f(a, c, &raw mut out)), code);
                            bits! { out, marker; xx, xy, xz, yy, yz, zz }
                        }
                        assert_eq!(invoke!(f(&S, &K, ptr::null_mut())), 772);
                    }
                    Ok(())
                }
                #[test]
                fn layout() {
                    assert_eq!(size_of::<RmConjunctionState<T>>(), 6 * $n);
                    assert_eq!(offset_of!(RmConjunctionState<T>, v), 3 * $n);
                    assert_eq!(size_of::<RmConjunctionCov3<T>>(), 6 * $n);
                    assert_eq!(offset_of!(RmConjunctionCov3<T>, zz), 5 * $n);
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
        let unknown_name = Error::InvalidInput {
            name: "missing",
            reason: "test",
        };
        assert_eq!(error_code(&unknown_name, &["s"]), 1);
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_preserves_output() {
        let mut marker = 41;
        // SAFETY: marker is live and writable, and the null flags match the parameter.
        let code = unsafe {
            call(
                &["out"],
                &[false],
                &raw mut marker,
                || -> Result<i32, Error> { std::panic::resume_unwind(Box::new(())) },
            )
        };
        assert_eq!(code, 5);
        assert_eq!(marker, 41);
    }
}
