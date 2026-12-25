//! C uncertainty propagation: values and standard deviations in, values, deviations, notes and
//! optional full gradients out. Every call validates and computes before it writes any output.
use crate::{
    Fault, RM_CONJUNCTION_DETAIL_INDEX, RM_CONJUNCTION_INVALID_INPUT,
    RM_CONJUNCTION_NO_CONVERGENCE, RM_CONJUNCTION_NO_VALUE, RM_CONJUNCTION_NULL_POINTER,
    RM_CONJUNCTION_PANIC, RM_CONJUNCTION_UNKNOWN_ERROR, RmConjunctionErrorDetail, alfano, chan,
    foster, gauss2, normal, screen, square,
};
use core::ffi::{CStr, c_char};
use ricemath_conjunction::{Error, uncertain_geometry};
use ricemath_conjunction::uncertain::{
    Propagated, Unavailable, UncertainError, UncertainFloat, WarningKind,
};

/// No finite linear uncertainty exists for any output; the reason is in the detail.
pub const RM_CONJUNCTION_UNAVAILABLE: i32 = 7;
/// Note kind: the output is valid and has no note.
pub const RM_CONJUNCTION_NOTE_NONE: i32 = 0;
/// Note kind: an input interval reaches a limit or seam (valid result).
pub const RM_CONJUNCTION_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable (NaN value and deviation).
pub const RM_CONJUNCTION_NOTE_UNAVAILABLE: i32 = 2;

type Field<T, const N: usize> = Result<Propagated<T, N>, Unavailable>;

/// The raw C arguments of one call, in parameter order.
struct Args<T> {
    value: *const T,
    std_dev: *const T,
    correlation: *const T,
    out_value: *mut T,
    out_std_dev: *mut T,
    gradient: *mut T,
    note: *mut i32,
}

const NEAR: [&CStr; 9] = [
    c"near_limit: a branch quantity or an input",
    c"near_limit: input 1",
    c"near_limit: input 2",
    c"near_limit: input 3",
    c"near_limit: input 4",
    c"near_limit: input 5",
    c"near_limit: input 6",
    c"near_limit: input 7",
    c"near_limit: input 8 or later",
];
const GONE: [&CStr; 9] = [
    c"unavailable: no single linear uncertainty",
    c"unavailable: input 1",
    c"unavailable: input 2",
    c"unavailable: input 3",
    c"unavailable: input 4",
    c"unavailable: input 5",
    c"unavailable: input 6",
    c"unavailable: input 7",
    c"unavailable: input 8 or later",
];

/// Static text of a note: kind in the low byte, one-based input position times 256 above it.
/// Returns an empty string for no note and a fixed text for an unknown kind; never NULL.
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_note_text(note: i32) -> *const c_char {
    let position = usize::try_from(note >> 8).unwrap_or(0).min(8);
    let text = match note & 255 {
        RM_CONJUNCTION_NOTE_NONE if note == 0 => c"",
        RM_CONJUNCTION_NOTE_NEAR_LIMIT => NEAR.get(position).copied().unwrap_or(c""),
        RM_CONJUNCTION_NOTE_UNAVAILABLE => GONE.get(position).copied().unwrap_or(c""),
        _ => c"unknown note",
    };
    text.as_ptr()
}

fn position(names: &[&str], wanted: &str) -> i32 {
    names
        .iter()
        .zip(1_i32..)
        .find_map(|(n, p)| (*n == wanted).then_some(p))
        .unwrap_or(0)
}
fn position_in_text(names: &[&str], text: &str) -> i32 {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .find_map(|w| {
            let p = position(names, w);
            (p > 0).then_some(p)
        })
        .unwrap_or(0)
}

/// A boundary failure with an optional input index; the detail struct is built only at the write.
type Failure = (Fault, Option<u64>);

fn fault_detail(error: &UncertainError, names: &[&str]) -> Failure {
    let (code, field, reason, index) = match error {
        UncertainError::BadStdDev { input } => (
            RM_CONJUNCTION_INVALID_INPUT + 256 * 2,
            "std_dev",
            "std_dev is negative, infinite or NaN",
            Some(position(names, input) - 1),
        ),
        UncertainError::BadCorrelation { reason } => (
            RM_CONJUNCTION_INVALID_INPUT + 256 * 3,
            "correlation",
            *reason,
            None,
        ),
        UncertainError::Unavailable(u) => (RM_CONJUNCTION_UNAVAILABLE, "", u.reason, None),
        UncertainError::Plain(e) => match e {
            Error::InvalidInput { name, reason } => (
                RM_CONJUNCTION_INVALID_INPUT + 256,
                *name,
                *reason,
                Some(position(names, name) - 1),
            ),
            Error::NoValue { reason } => (RM_CONJUNCTION_NO_VALUE, "", *reason, None),
            Error::NoConvergence { reason } => (RM_CONJUNCTION_NO_CONVERGENCE, "", *reason, None),
            _ => (RM_CONJUNCTION_UNKNOWN_ERROR, "", "", None),
        },
        _ => (RM_CONJUNCTION_UNKNOWN_ERROR, "", "", None),
    };
    (
        Fault {
            code,
            field,
            reason,
        },
        index.and_then(|i| u64::try_from(i).ok()),
    )
}

fn single<T, const N: usize>(
    r: Result<Propagated<T, N>, UncertainError>,
) -> Result<[Field<T, N>; 1], UncertainError> {
    r.map(|p| [Ok(p)])
}
fn pc_max<T>(
    r: Result<alfano::PcMaxPropagated<T>, UncertainError>,
) -> Result<[Field<T, 6>; 2], UncertainError> {
    r.map(|p| [p.pc, p.k])
}
fn pair<T, const N: usize>(
    r: Result<alfano::PairPropagated<T, N>, UncertainError>,
) -> Result<[Field<T, N>; 2], UncertainError> {
    r.map(|p| [p.lo, p.hi])
}
fn principal<T>(
    r: Result<gauss2::Principal2Propagated<T>, UncertainError>,
) -> Result<[Field<T, 3>; 3], UncertainError> {
    r.map(|p| [p.var_major, p.var_minor, p.angle])
}

/// A vector result: each output gets its deviation, its gradient row and the shared warning.
fn multi<T: UncertainFloat, const N: usize, const M: usize>(
    r: Result<uncertain_geometry::Multi<T, N, M>, UncertainError>,
) -> Result<[Field<T, N>; M], UncertainError> {
    r.map(|m| {
        core::array::from_fn(|k| {
            let at = |a: &[T; M]| a.get(k).copied().unwrap_or(T::NAN);
            Ok(Propagated {
                output: ricemath_conjunction::uncertain::Uncertain {
                    value: at(&m.value),
                    std_dev: at(&m.std_dev),
                    warning: m.warning,
                },
                gradient: m.jacobian.get(k).copied().unwrap_or([T::NAN; N]),
            })
        })
    })
}

fn note_of<T: UncertainFloat, const N: usize>(names: &[&str], p: &Propagated<T, N>) -> i32 {
    p.output.warning.map_or(0, |w| match w.kind {
        WarningKind::NearLimit => RM_CONJUNCTION_NOTE_NEAR_LIMIT + 256 * position(names, w.input),
        _ => RM_CONJUNCTION_NOTE_NEAR_LIMIT,
    })
}

type Outcome<T, const N: usize, const M: usize> = Result<[Field<T, N>; M], Failure>;

fn compute<T: UncertainFloat, const N: usize, const M: usize>(
    names: &[&'static str; N],
    a: &Args<T>,
    f: impl FnOnce([T; N], [T; N], Option<[[T; N]; N]>) -> Result<[Field<T, N>; M], UncertainError>,
) -> Outcome<T, N, M> {
    let required = [
        ("value", a.value.is_null(), 1),
        ("std_dev", a.std_dev.is_null(), 2),
        ("out_value", a.out_value.is_null(), 4),
        ("out_std_dev", a.out_std_dev.is_null(), 5),
        ("note", a.note.is_null(), 7),
    ];
    if let Some((name, _, p)) = required.iter().find(|r| r.1) {
        return Err((
            Fault {
                code: RM_CONJUNCTION_NULL_POINTER + 256 * p,
                field: name,
                reason: "the pointer is null",
            },
            None,
        ));
    }
    // SAFETY: the null checks passed; the caller guarantees N readable values.
    let values: [T; N] = core::array::from_fn(|i| unsafe { a.value.wrapping_add(i).read() });
    // SAFETY: as above for the deviations.
    let devs: [T; N] = core::array::from_fn(|i| unsafe { a.std_dev.wrapping_add(i).read() });
    let matrix = (!a.correlation.is_null()).then(|| {
        core::array::from_fn(|i| {
            // SAFETY: a non-null correlation holds N*N readable values in row-major order.
            core::array::from_fn(|j| unsafe { a.correlation.wrapping_add(i * N + j).read() })
        })
    });
    #[cfg(feature = "std")]
    let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| f(values, devs, matrix)));
    #[cfg(not(feature = "std"))]
    let r: Result<_, ()> = Ok(f(values, devs, matrix));
    match r {
        Err(_) => Err((
            Fault {
                code: RM_CONJUNCTION_PANIC,
                field: "",
                reason: "the library had an internal error",
            },
            None,
        )),
        Ok(Err(e)) => Err(fault_detail(&e, names)),
        Ok(Ok(fields)) => {
            if fields.iter().all(Result::is_err) {
                let reason = fields
                    .iter()
                    .find_map(|x| x.as_ref().err())
                    .map_or("", |u| u.reason);
                Err(fault_detail(
                    &UncertainError::Unavailable(Unavailable { reason }),
                    names,
                ))
            } else {
                Ok(fields)
            }
        }
    }
}

/// Run one propagation. Pointer contract as in the header: non-null inputs are readable arrays of
/// N (and N*N) values, outputs are writable arrays of M (and M*N) values, none overlap.
unsafe fn run<T: UncertainFloat, const N: usize, const M: usize>(
    names: [&'static str; N],
    a: &Args<T>,
    detail: *mut RmConjunctionErrorDetail,
    f: impl FnOnce([T; N], [T; N], Option<[[T; N]; N]>) -> Result<[Field<T, N>; M], UncertainError>,
) -> i32 {
    let (code, d) = match compute(&names, a, f) {
        Err((fault, index)) => {
            let mut d = fault.detail();
            if let Some(i) = index {
                d.set |= RM_CONJUNCTION_DETAIL_INDEX;
                d.index = i;
            }
            (d.code, d)
        }
        Ok(fields) => {
            for (k, field) in fields.iter().enumerate() {
                let (v, s, g, n) = match field {
                    Ok(p) => (
                        p.output.value,
                        p.output.std_dev,
                        p.gradient,
                        note_of(&names, p),
                    ),
                    Err(u) => (
                        T::NAN,
                        T::NAN,
                        [T::NAN; N],
                        RM_CONJUNCTION_NOTE_UNAVAILABLE + 256 * position_in_text(&names, u.reason),
                    ),
                };
                // SAFETY: the required outputs were checked non-null and hold M values by contract.
                unsafe { a.out_value.wrapping_add(k).write(v) };
                // SAFETY: as above.
                unsafe { a.out_std_dev.wrapping_add(k).write(s) };
                // SAFETY: as above.
                unsafe { a.note.wrapping_add(k).write(n) };
                if !a.gradient.is_null() {
                    for (i, x) in g.iter().enumerate() {
                        // SAFETY: a non-null gradient holds M*N writable values.
                        unsafe { a.gradient.wrapping_add(k * N + i).write(*x) };
                    }
                }
            }
            (
                0,
                Fault {
                    code: 0,
                    field: "",
                    reason: "",
                }
                .detail(),
            )
        }
    };
    if !detail.is_null() {
        // SAFETY: detail is null or writable, aligned and disjoint, by contract.
        unsafe { detail.write(d) };
    }
    code
}

macro_rules! export_propagate {
    ($doc:literal, $wide:ident, $narrow:ident, $core:path, $adapt:path, $m:literal, $n:literal, $names:expr) => {
        export_propagate!(@one $doc, $wide, f64, $core, $adapt, $m, $n, $names);
        export_propagate!(@one $doc, $narrow, f32, $core, $adapt, $m, $n, $names);
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path, $adapt:path, $m:literal, $n:literal, $names:expr) => {
        #[doc = $doc]
        /// Returns a status; writes outputs only when it is zero. NULL correlation means independent
        /// inputs; NULL gradient skips the full gradients; NULL detail is allowed.
        /// # Safety
        /// Pointers must be readable or writable aligned arrays of the lengths in the header and
        /// must not overlap; objects stay live and unwritten by others during the call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            value: *const $t,
            std_dev: *const $t,
            correlation: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            gradient: *mut $t,
            note: *mut i32,
            detail: *mut RmConjunctionErrorDetail,
        ) -> i32 {
            let args = Args { value, std_dev, correlation, out_value, out_std_dev, gradient, note };
            let names: [&'static str; $n] = $names;
            // SAFETY: the caller upholds the pointer contract stated above.
            unsafe { run::<$t, $n, $m>(names, &args, detail, |v, s, c| $adapt($core(v, s, c))) }
        }
    };
}

// Names are in the plain parameter order; encounter fields are listed one by one.
export_propagate! { "Pc of Foster, inputs xm zm sxx sxz szz r.", rm_conjunction_pc_foster_propagate, rm_conjunction_pc_foster_propagate_f32, foster::pc_foster_propagate, single, 1, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"] }
export_propagate! { "Pc of Chan, inputs xm zm sxx sxz szz r.", rm_conjunction_pc_chan_propagate, rm_conjunction_pc_chan_propagate_f32, chan::pc_chan_propagate, single, 1, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"] }
export_propagate! { "Small-radius Pc, inputs xm zm sxx sxz szz r.", rm_conjunction_pc_small_radius_propagate, rm_conjunction_pc_small_radius_propagate_f32, gauss2::pc_small_radius_propagate, single, 1, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"] }
export_propagate! { "Principal form (major variance, minor variance, angle), inputs sxx sxy syy.", rm_conjunction_principal_2d_propagate, rm_conjunction_principal_2d_propagate_f32, gauss2::principal_2d_propagate, principal, 3, 3, ["sxx", "sxy", "syy"] }
export_propagate! { "Normal interval probability, inputs lo hi.", rm_conjunction_normal_interval_propagate, rm_conjunction_normal_interval_propagate_f32, normal::normal_interval_propagate, single, 1, 2, ["lo", "hi"] }
export_propagate! { "Normal centred interval probability, inputs centre half.", rm_conjunction_normal_centred_propagate, rm_conjunction_normal_centred_propagate_f32, normal::normal_centred_propagate, single, 1, 2, ["centre", "half"] }
export_propagate! { "Normal upper tail, input x.", rm_conjunction_normal_upper_tail_propagate, rm_conjunction_normal_upper_tail_propagate_f32, normal::normal_upper_tail_propagate, single, 1, 1, ["x"] }
export_propagate! { "Normal upper quantile, input q.", rm_conjunction_normal_upper_quantile_propagate, rm_conjunction_normal_upper_quantile_propagate_f32, normal::normal_upper_quantile_propagate, single, 1, 1, ["q"] }
export_propagate! { "Normal quantile, input p.", rm_conjunction_normal_quantile_propagate, rm_conjunction_normal_quantile_propagate_f32, normal::normal_quantile_propagate, single, 1, 1, ["p"] }
export_propagate! { "Apsis gap, inputs a1 e1 a2 e2.", rm_conjunction_apsis_gap_propagate, rm_conjunction_apsis_gap_propagate_f32, screen::apsis_gap_propagate, single, 1, 4, ["a1", "e1", "a2", "e2"] }
export_propagate! { "Encounter duration, inputs miss speed d.", rm_conjunction_encounter_duration_propagate, rm_conjunction_encounter_duration_propagate_f32, screen::encounter_duration_propagate, single, 1, 3, ["miss", "speed", "d"] }
export_propagate! { "Maximum Pc and scale (pc, k), inputs xm zm sxx sxz szz r.", rm_conjunction_pc_max_small_radius_propagate, rm_conjunction_pc_max_small_radius_propagate_f32, alfano::pc_max_small_radius_propagate, pc_max, 2, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"] }
export_propagate! { "Maximum Pc and scale with the major axis (pc, k), inputs xm zm sxx sxz szz r.", rm_conjunction_pc_max_major_axis_propagate, rm_conjunction_pc_max_major_axis_propagate_f32, alfano::pc_max_major_axis_propagate, pc_max, 2, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"] }
export_propagate! { "Maximum Pc and scale over orientation (pc, k), inputs xm zm sxx sxz szz r.", rm_conjunction_pc_max_orientation_scale_propagate, rm_conjunction_pc_max_orientation_scale_propagate_f32, alfano::pc_max_orientation_scale_propagate, pc_max, 2, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"] }
export_propagate! { "Pc bounds over orientation (lo, hi), inputs xm zm sxx sxz szz r.", rm_conjunction_pc_orientation_bounds_propagate, rm_conjunction_pc_orientation_bounds_propagate_f32, alfano::pc_orientation_bounds_propagate, pair, 2, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"] }
export_propagate! { "Equal-area-square Pc, inputs xm zm sxx sxz szz r.", rm_conjunction_pc_equal_area_square_propagate, rm_conjunction_pc_equal_area_square_propagate_f32, square::pc_equal_area_square_propagate, single, 1, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"] }
export_propagate! { "Scaled small-radius Pc, inputs xm zm sxx sxz szz r k.", rm_conjunction_pc_small_radius_scaled_propagate, rm_conjunction_pc_small_radius_scaled_propagate_f32, alfano::pc_small_radius_scaled_propagate, single, 1, 7, ["xm", "zm", "sxx", "sxz", "szz", "r", "k"] }
export_propagate! { "Dilution scales (lo, hi), inputs xm zm sxx sxz szz r threshold.", rm_conjunction_pc_dilution_scales_propagate, rm_conjunction_pc_dilution_scales_propagate_f32, alfano::pc_dilution_scales_propagate, pair, 2, 7, ["xm", "zm", "sxx", "sxz", "szz", "r", "threshold"] }

// Geometry: vector results give one deviation and one gradient row per output (the Jacobian);
// the full output covariance is J S J^T from that Jacobian and the input covariance.
export_propagate! { "Closest approach (miss, speed, time), inputs two states.", rm_conjunction_closest_approach_propagate, rm_conjunction_closest_approach_propagate_f32, uncertain_geometry::closest_approach_propagate, multi, 3, 12, ["r1x", "r1y", "r1z", "v1x", "v1y", "v1z", "r2x", "r2y", "r2z", "v2x", "v2y", "v2z"] }
export_propagate! { "Encounter frame (nine numbers), inputs two states.", rm_conjunction_encounter_frame_propagate, rm_conjunction_encounter_frame_propagate_f32, uncertain_geometry::encounter_frame_propagate, multi, 9, 12, ["r1x", "r1y", "r1z", "v1x", "v1y", "v1z", "r2x", "r2y", "r2z", "v2x", "v2y", "v2z"] }
export_propagate! { "RTN frame (nine numbers), inputs one state.", rm_conjunction_rtn_frame_propagate, rm_conjunction_rtn_frame_propagate_f32, uncertain_geometry::rtn_frame_propagate, multi, 9, 6, ["rx", "ry", "rz", "vx", "vy", "vz"] }
export_propagate! { "Covariance from RTN to inertial (six numbers), inputs state and covariance.", rm_conjunction_cov_rtn_to_inertial_propagate, rm_conjunction_cov_rtn_to_inertial_propagate_f32, uncertain_geometry::cov_rtn_to_inertial_propagate, multi, 6, 12, ["rx", "ry", "rz", "vx", "vy", "vz", "xx", "xy", "xz", "yy", "yz", "zz"] }
export_propagate! { "Covariance from inertial to RTN (six numbers), inputs state and covariance.", rm_conjunction_cov_inertial_to_rtn_propagate, rm_conjunction_cov_inertial_to_rtn_propagate_f32, uncertain_geometry::cov_inertial_to_rtn_propagate, multi, 6, 12, ["rx", "ry", "rz", "vx", "vy", "vz", "xx", "xy", "xz", "yy", "yz", "zz"] }
export_propagate! { "Encounter plane from RTN covariances (five numbers), inputs two states and two covariances.", rm_conjunction_encounter_plane_rtn_propagate, rm_conjunction_encounter_plane_rtn_propagate_f32, uncertain_geometry::encounter_plane_rtn_propagate, multi, 5, 24, ["r1x", "r1y", "r1z", "v1x", "v1y", "v1z", "r2x", "r2y", "r2z", "v2x", "v2y", "v2z", "c1xx", "c1xy", "c1xz", "c1yy", "c1yz", "c1zz", "c2xx", "c2xy", "c2xz", "c2yy", "c2yz", "c2zz"] }
export_propagate! { "Encounter plane (five numbers), inputs two states and two covariances.", rm_conjunction_encounter_plane_propagate, rm_conjunction_encounter_plane_propagate_f32, uncertain_geometry::encounter_plane_propagate, multi, 5, 24, ["r1x", "r1y", "r1z", "v1x", "v1y", "v1z", "r2x", "r2y", "r2z", "v2x", "v2y", "v2z", "c1xx", "c1xy", "c1xz", "c1yy", "c1yz", "c1zz", "c2xx", "c2xy", "c2xz", "c2yy", "c2yz", "c2zz"] }
export_propagate! { "Relative state in RTN (six numbers), inputs two states.", rm_conjunction_relative_state_rtn_propagate, rm_conjunction_relative_state_rtn_propagate_f32, uncertain_geometry::relative_state_rtn_propagate, multi, 6, 12, ["r1x", "r1y", "r1z", "v1x", "v1y", "v1z", "r2x", "r2y", "r2z", "v2x", "v2y", "v2z"] }
export_propagate! { "Miss vector in RTN (three numbers), inputs two states.", rm_conjunction_miss_vector_rtn_propagate, rm_conjunction_miss_vector_rtn_propagate_f32, uncertain_geometry::miss_vector_rtn_propagate, multi, 3, 12, ["r1x", "r1y", "r1z", "v1x", "v1y", "v1z", "r2x", "r2y", "r2z", "v2x", "v2y", "v2z"] }
export_propagate! { "Mahalanobis distance, inputs xm zm sxx sxz szz.", rm_conjunction_mahalanobis_2d_propagate, rm_conjunction_mahalanobis_2d_propagate_f32, uncertain_geometry::mahalanobis_2d_propagate, multi, 1, 5, ["xm", "zm", "sxx", "sxz", "szz"] }
export_propagate! { "Ellipsoid entry and exit times (two numbers), inputs dr dv a b c.", rm_conjunction_ellipsoid_entry_exit_propagate, rm_conjunction_ellipsoid_entry_exit_propagate_f32, uncertain_geometry::ellipsoid_entry_exit_propagate, multi, 2, 9, ["dr_x", "dr_y", "dr_z", "dv_x", "dv_y", "dv_z", "a", "b", "c"] }
export_propagate! { "Ellipsoid duration, inputs dr dv a b c.", rm_conjunction_ellipsoid_duration_propagate, rm_conjunction_ellipsoid_duration_propagate_f32, uncertain_geometry::ellipsoid_duration_propagate, multi, 1, 9, ["dr_x", "dr_y", "dr_z", "dv_x", "dv_y", "dv_z", "a", "b", "c"] }

/// One measured real in the C layout: nominal value, then standard deviation.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MeasuredIn<T> {
    value: T,
    std_dev: T,
}

/// One measured result in the C layout: value, standard deviation, then the 32-bit note.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MeasuredOut<T> {
    value: T,
    std_dev: T,
    note: i32,
}

/// Write a null-pointer failure of the measured interface; `p` is the one-based argument position.
unsafe fn null_fault(detail: *mut RmConjunctionErrorDetail, field: &'static str, p: i32) -> i32 {
    let d = Fault {
        code: RM_CONJUNCTION_NULL_POINTER + 256 * p,
        field,
        reason: "the pointer is null",
    }
    .detail();
    if !detail.is_null() {
        // SAFETY: detail is null or writable, aligned and disjoint, by contract.
        unsafe { detail.write(d) };
    }
    d.code
}

/// Value, deviation and note of one output field.
fn field_out<T: UncertainFloat, const N: usize>(
    names: &[&str],
    field: &Field<T, N>,
) -> (T, T, i32) {
    match field {
        Ok(p) => (p.output.value, p.output.std_dev, note_of(names, p)),
        Err(u) => (
            T::NAN,
            T::NAN,
            RM_CONJUNCTION_NOTE_UNAVAILABLE + 256 * position_in_text(names, u.reason),
        ),
    }
}

/// Run one measured call. The first `head` inputs share argument one (a struct of measured
/// values); each later input is its own argument. Outputs are written only on status zero.
unsafe fn run_measured<T: UncertainFloat, const N: usize, const M: usize>(
    names: [&'static str; N],
    head: usize,
    inputs: &[MeasuredIn<T>; N],
    out: *mut MeasuredOut<T>,
    detail: *mut RmConjunctionErrorDetail,
    f: impl FnOnce([T; N], [T; N], Option<[[T; N]; N]>) -> Result<[Field<T, N>; M], UncertainError>,
) -> i32 {
    let arg_count = N.saturating_sub(head) + usize::from(head > 0);
    if out.is_null() {
        let p = i32::try_from(arg_count + 1).unwrap_or(0);
        // SAFETY: the detail contract is the caller's.
        return unsafe { null_fault(detail, "out", p) };
    }
    let values: [T; N] = core::array::from_fn(|i| inputs.get(i).map_or(T::NAN, |m| m.value));
    let devs: [T; N] = core::array::from_fn(|i| inputs.get(i).map_or(T::NAN, |m| m.std_dev));
    let mut scratch_v = [T::NAN; M];
    let mut scratch_s = [T::NAN; M];
    let mut scratch_n = [0_i32; M];
    let args = Args {
        value: values.as_ptr(),
        std_dev: devs.as_ptr(),
        correlation: core::ptr::null(),
        out_value: scratch_v.as_mut_ptr(),
        out_std_dev: scratch_s.as_mut_ptr(),
        gradient: core::ptr::null_mut(),
        note: scratch_n.as_mut_ptr(),
    };
    let (code, d) = match compute(&names, &args, f) {
        Err((fault, index)) => {
            let mut d = fault.detail();
            if let Some(i) = index {
                d.set |= RM_CONJUNCTION_DETAIL_INDEX;
                d.index = i;
                let position = d.code >> 8;
                if d.code & 255 == RM_CONJUNCTION_INVALID_INPUT && (position == 1 || position == 2)
                {
                    let at = usize::try_from(i).unwrap_or(0);
                    let arg = if at < head {
                        0
                    } else {
                        at - head + usize::from(head > 0)
                    };
                    d.code =
                        RM_CONJUNCTION_INVALID_INPUT + 256 * i32::try_from(arg + 1).unwrap_or(0);
                }
            }
            (d.code, d)
        }
        Ok(fields) => {
            for (k, field) in fields.iter().enumerate() {
                let (value, std_dev, note) = field_out(&names, field);
                // SAFETY: out is non-null and holds M aligned writable entries by contract.
                unsafe {
                    out.wrapping_add(k).write(MeasuredOut {
                        value,
                        std_dev,
                        note,
                    });
                }
            }
            (
                0,
                Fault {
                    code: 0,
                    field: "",
                    reason: "",
                }
                .detail(),
            )
        }
    };
    if !detail.is_null() {
        // SAFETY: detail is null or writable, aligned and disjoint, by contract.
        unsafe { detail.write(d) };
    }
    code
}

macro_rules! export_measured {
    ($doc:literal, $wide:ident, $narrow:ident, $core:path, $adapt:path, $m:literal, $n:literal, $names:expr, $shape:ident [$($x:ident),*], $kind:ident) => {
        export_measured!(@one $doc, $wide, f64, $core, $adapt, $m, $n, $names, $shape [$($x),*]);
        export_measured!(@one $doc, $narrow, f32, $core, $adapt, $m, $n, $names, $shape [$($x),*]);
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path, $adapt:path, $m:literal, $n:literal, $names:expr, enc [$($x:ident),*]) => {
        #[doc = $doc]
        /// Returns a status; writes the outputs only when it is zero. NULL detail is allowed.
        /// # Safety
        /// Pointers must be readable or writable aligned objects of the layouts in the header and
        /// must not overlap; objects stay live and unwritten by others during the call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            e: *const MeasuredIn<$t>,
            $($x: MeasuredIn<$t>,)*
            out: *mut MeasuredOut<$t>,
            detail: *mut RmConjunctionErrorDetail,
        ) -> i32 {
            if e.is_null() {
                // SAFETY: the detail contract is the caller's.
                return unsafe { null_fault(detail, "e", 1) };
            }
            let none = MeasuredIn { value: <$t>::NAN, std_dev: <$t>::NAN };
            let head: [MeasuredIn<$t>; 5] = core::array::from_fn(|i| {
                // SAFETY: e is non-null and holds the five measured fields of the encounter.
                unsafe { e.wrapping_add(i).read() }
            });
            let mut it = head.into_iter().chain([$($x),*]);
            let inputs: [MeasuredIn<$t>; $n] = core::array::from_fn(|_| it.next().unwrap_or(none));
            let names: [&'static str; $n] = $names;
            // SAFETY: the caller upholds the pointer contract stated above.
            unsafe { run_measured::<$t, $n, $m>(names, 5, &inputs, out, detail, |v, s, c| $adapt($core(v, s, c))) }
        }
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path, $adapt:path, $m:literal, $n:literal, $names:expr, plain [$($x:ident),*]) => {
        #[doc = $doc]
        /// Returns a status; writes the outputs only when it is zero. NULL detail is allowed.
        /// # Safety
        /// Pointers must be writable aligned objects of the layouts in the header and must not
        /// overlap; objects stay live and unwritten by others during the call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($x: MeasuredIn<$t>,)*
            out: *mut MeasuredOut<$t>,
            detail: *mut RmConjunctionErrorDetail,
        ) -> i32 {
            let inputs: [MeasuredIn<$t>; $n] = [$($x),*];
            let names: [&'static str; $n] = $names;
            // SAFETY: the caller upholds the pointer contract stated above.
            unsafe { run_measured::<$t, $n, $m>(names, 0, &inputs, out, detail, |v, s, c| $adapt($core(v, s, c))) }
        }
    };
}

// Measured forms: the same inputs as the plain function, each real as value and std_dev.
export_measured! { "Pc of Foster, inputs xm zm sxx sxz szz r. Measured form: encounter e, r.", rm_conjunction_pc_foster_u, rm_conjunction_pc_foster_f32_u, foster::pc_foster_propagate, single, 1, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"], enc [r], single }
export_measured! { "Pc of Chan, inputs xm zm sxx sxz szz r. Measured form: encounter e, r.", rm_conjunction_pc_chan_u, rm_conjunction_pc_chan_f32_u, chan::pc_chan_propagate, single, 1, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"], enc [r], single }
export_measured! { "Small-radius Pc, inputs xm zm sxx sxz szz r. Measured form: encounter e, r.", rm_conjunction_pc_small_radius_u, rm_conjunction_pc_small_radius_f32_u, gauss2::pc_small_radius_propagate, single, 1, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"], enc [r], single }
export_measured! { "Principal form (major variance, minor variance, angle), inputs sxx sxy syy. Measured form: sxx, sxy, syy.", rm_conjunction_principal_2d_u, rm_conjunction_principal_2d_f32_u, gauss2::principal_2d_propagate, principal, 3, 3, ["sxx", "sxy", "syy"], plain [sxx, sxy, syy], principal }
export_measured! { "Normal interval probability, inputs lo hi. Measured form: lo, hi.", rm_conjunction_normal_interval_u, rm_conjunction_normal_interval_f32_u, normal::normal_interval_propagate, single, 1, 2, ["lo", "hi"], plain [lo, hi], single }
export_measured! { "Normal centred interval probability, inputs centre half. Measured form: centre, half.", rm_conjunction_normal_centred_u, rm_conjunction_normal_centred_f32_u, normal::normal_centred_propagate, single, 1, 2, ["centre", "half"], plain [centre, half], single }
export_measured! { "Normal upper tail, input x. Measured form: x.", rm_conjunction_normal_upper_tail_u, rm_conjunction_normal_upper_tail_f32_u, normal::normal_upper_tail_propagate, single, 1, 1, ["x"], plain [x], single }
export_measured! { "Normal upper quantile, input q. Measured form: q.", rm_conjunction_normal_upper_quantile_u, rm_conjunction_normal_upper_quantile_f32_u, normal::normal_upper_quantile_propagate, single, 1, 1, ["q"], plain [q], single }
export_measured! { "Normal quantile, input p. Measured form: p.", rm_conjunction_normal_quantile_u, rm_conjunction_normal_quantile_f32_u, normal::normal_quantile_propagate, single, 1, 1, ["p"], plain [p], single }
export_measured! { "Apsis gap, inputs a1 e1 a2 e2. Measured form: a1, e1, a2, e2.", rm_conjunction_apsis_gap_u, rm_conjunction_apsis_gap_f32_u, screen::apsis_gap_propagate, single, 1, 4, ["a1", "e1", "a2", "e2"], plain [a1, e1, a2, e2], single }
export_measured! { "Encounter duration, inputs miss speed d. Measured form: miss, speed, d.", rm_conjunction_encounter_duration_u, rm_conjunction_encounter_duration_f32_u, screen::encounter_duration_propagate, single, 1, 3, ["miss", "speed", "d"], plain [miss, speed, d], single }
export_measured! { "Maximum Pc and scale (pc, k), inputs xm zm sxx sxz szz r. Measured form: encounter e, r.", rm_conjunction_pc_max_small_radius_u, rm_conjunction_pc_max_small_radius_f32_u, alfano::pc_max_small_radius_propagate, pc_max, 2, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"], enc [r], pc_max }
export_measured! { "Maximum Pc and scale with the major axis (pc, k), inputs xm zm sxx sxz szz r. Measured form: encounter e, r.", rm_conjunction_pc_max_major_axis_u, rm_conjunction_pc_max_major_axis_f32_u, alfano::pc_max_major_axis_propagate, pc_max, 2, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"], enc [r], pc_max }
export_measured! { "Maximum Pc and scale over orientation (pc, k), inputs xm zm sxx sxz szz r. Measured form: encounter e, r.", rm_conjunction_pc_max_orientation_scale_u, rm_conjunction_pc_max_orientation_scale_f32_u, alfano::pc_max_orientation_scale_propagate, pc_max, 2, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"], enc [r], pc_max }
export_measured! { "Pc bounds over orientation (lo, hi), inputs xm zm sxx sxz szz r. Measured form: encounter e, r.", rm_conjunction_pc_orientation_bounds_u, rm_conjunction_pc_orientation_bounds_f32_u, alfano::pc_orientation_bounds_propagate, pair, 2, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"], enc [r], pair }
export_measured! { "Scaled small-radius Pc, inputs xm zm sxx sxz szz r k. Measured form: encounter e, r, k.", rm_conjunction_pc_small_radius_scaled_u, rm_conjunction_pc_small_radius_scaled_f32_u, alfano::pc_small_radius_scaled_propagate, single, 1, 7, ["xm", "zm", "sxx", "sxz", "szz", "r", "k"], enc [r, k], single }
export_measured! { "Dilution scales (lo, hi), inputs xm zm sxx sxz szz r threshold. Measured form: encounter e, r, threshold.", rm_conjunction_pc_dilution_scales_u, rm_conjunction_pc_dilution_scales_f32_u, alfano::pc_dilution_scales_propagate, pair, 2, 7, ["xm", "zm", "sxx", "sxz", "szz", "r", "threshold"], enc [r, threshold], pair }
export_measured! { "Equal-area square Pc. Measured form: encounter e, r.", rm_conjunction_pc_equal_area_square_u, rm_conjunction_pc_equal_area_square_f32_u, square::pc_equal_area_square_propagate, single, 1, 6, ["xm", "zm", "sxx", "sxz", "szz", "r"], enc [r], single }
